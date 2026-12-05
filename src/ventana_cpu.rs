//! Ventana dibujada con la CPU, sin tarjeta gráfica: winit (ventana y
//! eventos), egui-winit (entrada), el rasterizador por CPU de
//! egui_software_backend (`hdrshot-egui-backend`, que solo repinta lo que
//! cambia) y softbuffer (entrega la imagen a Windows).
//!
//! Gasta mucha menos memoria que OpenGL/Direct3D porque no carga el driver de
//! la tarjeta gráfica.

use crate::app::App;
use eframe::egui::{self, ViewportCommand, ViewportId, ViewportInfo};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

pub struct Opciones {
    pub titulo: String,
    pub tam: [f32; 2],
    pub tam_min: [f32; 2],
    pub pos: Option<[f32; 2]>,
}

type Crear = Box<dyn FnOnce(&egui::Context) -> App>;

struct Ventana {
    win: Arc<Window>,
    estado: egui_winit::State,
    superficie: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    _contexto: softbuffer::Context<Arc<Window>>,
}

struct Ejecutor {
    op: Opciones,
    ctx: egui::Context,
    crear: Option<Crear>,
    app: Option<App>,
    ventana: Option<Ventana>,
    render: EguiSoftwareRender,
    info: ViewportInfo,
    primera: bool,
    /// Se ha pedido cerrar (botón X o ViewportCommand::Close): en el
    /// siguiente fotograma la app puede cancelarlo (cambios sin guardar)
    cierre_pendiente: bool,
    proximo: Option<Instant>,
    error: Option<String>,
}

pub fn ejecutar(op: Opciones, crear: impl FnOnce(&egui::Context) -> App + 'static) -> Result<(), String> {
    let bucle = EventLoop::new().map_err(|e| e.to_string())?;
    bucle.set_control_flow(ControlFlow::Wait);
    let mut ej = Ejecutor {
        op,
        ctx: egui::Context::default(),
        crear: Some(Box::new(crear)),
        app: None,
        ventana: None,
        render: EguiSoftwareRender::new(ColorFieldOrder::Bgra),
        info: ViewportInfo::default(),
        primera: true,
        cierre_pendiente: false,
        proximo: None,
        error: None,
    };
    bucle.run_app(&mut ej).map_err(|e| e.to_string())?;
    match ej.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

impl Ejecutor {
    fn crear_ventana(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let mut attrs = Window::default_attributes()
            .with_title(self.op.titulo.clone())
            // Sin el marco de Windows: OryzaLab dibuja su propia barra superior
            .with_decorations(false)
            .with_inner_size(LogicalSize::new(self.op.tam[0] as f64, self.op.tam[1] as f64))
            .with_min_inner_size(LogicalSize::new(self.op.tam_min[0] as f64, self.op.tam_min[1] as f64));
        if let Ok(i) = winit::window::Icon::from_rgba(crate::ICONO_64.to_vec(), 64, 64) {
            attrs = attrs.with_window_icon(Some(i));
        }
        if let Some(p) = self.op.pos {
            attrs = attrs.with_position(LogicalPosition::new(p[0] as f64, p[1] as f64));
        }
        let win = Arc::new(el.create_window(attrs).map_err(|e| e.to_string())?);
        let estado = egui_winit::State::new(
            self.ctx.clone(),
            ViewportId::ROOT,
            el,
            Some(win.scale_factor() as f32),
            win.theme(),
            None,
        );
        let contexto = softbuffer::Context::new(win.clone()).map_err(|e| e.to_string())?;
        let superficie = softbuffer::Surface::new(&contexto, win.clone()).map_err(|e| e.to_string())?;
        if let Some(c) = self.crear.take() {
            self.app = Some(c(&self.ctx));
        }
        win.request_redraw();
        self.ventana = Some(Ventana { win, estado, superficie, _contexto: contexto });
        Ok(())
    }

    fn pintar(&mut self, el: &ActiveEventLoop) {
        let (Some(v), Some(app)) = (self.ventana.as_mut(), self.app.as_mut()) else { return };
        let mut entrada = v.estado.take_egui_input(&v.win);
        egui_winit::update_viewport_info(&mut self.info, &self.ctx, &v.win, self.primera);
        self.primera = false;
        entrada.viewports.insert(ViewportId::ROOT, self.info.clone());
        self.info.events.clear();

        let salida = self.ctx.run_ui(entrada, |ui| app.dibujar(ui));
        v.estado.handle_platform_output(&v.win, salida.platform_output);

        // Órdenes de la app a la ventana
        let mut cancelar = false;
        let mut cerrar = false;
        let mut otras = Vec::new();
        let mut espera = Duration::MAX;
        if let Some(vo) = salida.viewport_output.get(&ViewportId::ROOT) {
            espera = vo.repaint_delay;
            for c in vo.commands.iter().cloned() {
                match c {
                    ViewportCommand::Close => cerrar = true,
                    ViewportCommand::CancelClose => cancelar = true,
                    o => otras.push(o),
                }
            }
        }
        egui_winit::process_viewport_commands(&self.ctx, &mut self.info, otras, &v.win, &mut Vec::new());
        if self.cierre_pendiente {
            self.cierre_pendiente = false;
            if !cancelar {
                el.exit();
                return;
            }
        }
        if cerrar {
            // Como en eframe: se avisa a la app en el siguiente fotograma
            // (close_requested) y ella puede cancelar el cierre
            self.info.events.push(egui::ViewportEvent::Close);
            self.cierre_pendiente = true;
            v.win.request_redraw();
        }

        // Dibujo por CPU
        let tam = v.win.inner_size();
        if let (Some(w), Some(h)) = (NonZeroU32::new(tam.width), NonZeroU32::new(tam.height)) {
            if v.superficie.resize(w, h).is_ok() {
                let primitivas = self.ctx.tessellate(salida.shapes, salida.pixels_per_point);
                if let Ok(mut buf) = v.superficie.buffer_mut() {
                    buf.fill(0);
                    // SAFETY: [u32] y [[u8; 4]] tienen el mismo tamaño y una
                    // alineación compatible (4 >= 1); en memoria cada u32 es
                    // B, G, R, X (little endian), el orden que pide softbuffer.
                    let pixeles: &mut [[u8; 4]] = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut [u8; 4], buf.len()) };
                    let mut destino = BufferMutRef::new(pixeles, tam.width as usize, tam.height as usize);
                    self.render.render(&mut destino, &primitivas, &salida.textures_delta, salida.pixels_per_point);
                    // softbuffer quiere el byte alto a cero
                    for p in buf.iter_mut() {
                        *p &= 0x00FF_FFFF;
                    }
                    let _ = buf.present();
                }
            }
        }

        // Próximo repintado
        if espera.is_zero() {
            v.win.request_redraw();
        } else if espera < Duration::from_secs(3600) {
            self.proximo = Some(Instant::now() + espera);
        }
    }
}

impl ApplicationHandler for Ejecutor {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.ventana.is_none() {
            if let Err(e) = self.crear_ventana(el) {
                self.error = Some(e);
                el.exit();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, evento: WindowEvent) {
        match &evento {
            WindowEvent::RedrawRequested => {
                self.pintar(el);
                return;
            }
            WindowEvent::CloseRequested => {
                self.info.events.push(egui::ViewportEvent::Close);
                self.cierre_pendiente = true;
            }
            _ => {}
        }
        if let Some(v) = self.ventana.as_mut() {
            let r = v.estado.on_window_event(&v.win, &evento);
            if r.repaint || matches!(evento, WindowEvent::CloseRequested | WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
                v.win.request_redraw();
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        match self.proximo {
            Some(t) if Instant::now() >= t => {
                self.proximo = None;
                if let Some(v) = &self.ventana {
                    v.win.request_redraw();
                }
                el.set_control_flow(ControlFlow::Wait);
            }
            Some(t) => el.set_control_flow(ControlFlow::WaitUntil(t)),
            None => el.set_control_flow(ControlFlow::Wait),
        }
    }
}
