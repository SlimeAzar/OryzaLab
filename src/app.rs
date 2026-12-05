//! Ventana principal con la distribución de PKHeX: menú arriba, pestañas
//! verticales y editor a la izquierda, y Caja / Equipo / SAV a la derecha.

use crate::editor;
use crate::mochila::{self, EstadoMochila};
use crate::widgets::*;
use boundless::datos::{Datos, Idioma};
use boundless::pk5::{Pk5, ORDEN_VISUAL};
use boundless::sav::{Hueco, Ranura, Sav, HUECOS_CAJA, N_CAJAS};
use eframe::egui::{self, vec2, Color32, CornerRadius, RichText, Sense, Stroke, Vec2};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Sel {
    Equipo(usize),
    Caja(usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pestana {
    Inicio,
    Encuentro,
    Estadisticas,
    Movimientos,
    EoVarios,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PestanaDer {
    Caja,
    Equipo,
    Sav,
}

struct Mensaje {
    texto: String,
    error: bool,
    hasta: f64,
}

/// Estado editable de la partida, para deshacer y rehacer.
#[derive(Clone)]
struct Instantanea {
    cajas: Vec<Vec<Hueco>>,
    equipo: Vec<Hueco>,
    mochila: Vec<Vec<Ranura>>,
}

impl Instantanea {
    fn de(s: &Sav) -> Instantanea {
        Instantanea { cajas: s.cajas.clone(), equipo: s.equipo.clone(), mochila: s.mochila.clone() }
    }
    fn igual(&self, s: &Sav) -> bool {
        self.mochila == s.mochila
            && self.equipo.len() == s.equipo.len()
            && self.equipo.iter().zip(&s.equipo).all(|(a, b)| a.pk == b.pk)
            && self.cajas.iter().flatten().zip(s.cajas.iter().flatten()).all(|(a, b)| a.pk == b.pk)
    }
    fn aplicar(self, s: &mut Sav) {
        s.cajas = self.cajas;
        s.equipo = self.equipo;
        s.mochila = self.mochila;
    }
}

/// Pasos que se guardan como máximo en el historial.
const MAX_HISTORIAL: usize = 300;

const TAM_HUECO: f32 = 60.0;
const ESP_HUECO: f32 = 4.0;

pub struct App {
    datos: &'static Datos,
    idioma: Idioma,
    sav: Option<Sav>,
    ruta: Option<PathBuf>,
    sel: Option<Sel>,
    /// Copia del Pokémon al seleccionarlo, para "Deshacer cambios"
    al_seleccionar: Option<Option<Pk5>>,
    caja: usize,
    pestana: Pestana,
    derecha: PestanaDer,
    mochila: EstadoMochila,
    ver_mochila: bool,
    portapapeles: Option<Pk5>,
    nueva_especie: u16,
    nuevo_nivel: u8,
    mensaje: Option<Mensaje>,
    iconos: Iconos,
    ver_avisos: bool,
    pedir_salir: bool,
    salir_ya: bool,
    /// Historial para Ctrl+Z / Ctrl+Y
    deshacer: Vec<Instantanea>,
    rehacer: Vec<Instantanea>,
    /// Estado antes del cambio en curso (un arrastre o una escritura se
    /// agrupan en un solo paso)
    pendiente: Option<Instantanea>,
    ultimo_cambio: f64,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, ruta: Option<String>) -> App {
        aplicar_tema(&cc.egui_ctx);
        let mut app = App {
            datos: Box::leak(Box::new(Datos::cargar())),
            idioma: Idioma::Es,
            sav: None,
            ruta: None,
            sel: None,
            al_seleccionar: None,
            caja: 0,
            pestana: Pestana::Inicio,
            derecha: PestanaDer::Caja,
            mochila: EstadoMochila::default(),
            ver_mochila: false,
            portapapeles: None,
            nueva_especie: 25,
            nuevo_nivel: 5,
            mensaje: None,
            iconos: Iconos::default(),
            ver_avisos: false,
            pedir_salir: false,
            salir_ya: false,
            deshacer: Vec::new(),
            rehacer: Vec::new(),
            pendiente: None,
            ultimo_cambio: 0.0,
        };
        if let Some(r) = ruta {
            app.abrir_ruta(PathBuf::from(r), 0.0);
        }
        app
    }

    fn avisar(&mut self, texto: impl Into<String>, error: bool, ahora: f64) {
        self.mensaje = Some(Mensaje { texto: texto.into(), error, hasta: ahora + if error { 10.0 } else { 6.0 } });
    }

    // ------------------------------------------------------------------
    // Archivo
    // ------------------------------------------------------------------
    fn abrir_ruta(&mut self, ruta: PathBuf, ahora: f64) {
        match std::fs::read(&ruta).map_err(|e| e.to_string()).and_then(Sav::abrir) {
            Ok(s) => {
                let n = s.avisos.len();
                let txt = format!(
                    "Abierta la partida de {} ({} en el equipo, {} en cajas).{}",
                    s.entrenador.nombre,
                    s.equipo.len(),
                    s.n_pokemon_cajas(),
                    if n > 0 { format!(" {n} aviso(s).") } else { String::new() }
                );
                self.sav = Some(s);
                self.deshacer.clear();
                self.rehacer.clear();
                self.pendiente = None;
                self.ruta = Some(ruta);
                self.caja = 0;
                self.derecha = PestanaDer::Equipo;
                self.seleccionar(Some(Sel::Equipo(0)));
                self.avisar(txt, false, ahora);
                self.ver_avisos = n > 0;
            }
            Err(e) => self.avisar(format!("No se ha podido abrir: {e}"), true, ahora),
        }
    }

    fn dialogo_abrir(&mut self, ahora: f64) {
        let mut d = rfd::FileDialog::new().add_filter("Partida de melonDS", &["sav"]).add_filter("Todos", &["*"]);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.pick_file() {
            self.abrir_ruta(r, ahora);
        }
    }

    fn guardar_en(&mut self, ruta: PathBuf, ahora: f64) {
        let Some(s) = self.sav.as_mut() else { return };
        // Si se sobrescribe el archivo abierto, se guarda antes una copia .bak
        if Some(&ruta) == self.ruta.as_ref() && ruta.exists() {
            let bak = PathBuf::from(format!("{}.bak", ruta.display()));
            if !bak.exists() {
                if let Err(e) = std::fs::copy(&ruta, &bak) {
                    self.avisar(format!("No se ha podido crear la copia {}: {e}", bak.display()), true, ahora);
                    return;
                }
            }
        }
        let (bytes, cambios) = match s.exportar() {
            Ok(x) => x,
            Err(e) => {
                self.avisar(format!("No se ha guardado: {e}"), true, ahora);
                return;
            }
        };
        match std::fs::write(&ruta, &bytes) {
            Ok(()) => {
                let comprobado = std::fs::read(&ruta).ok().and_then(|b| Sav::abrir(b).ok());
                let ok = comprobado.map(|c| c.avisos.is_empty()).unwrap_or(false);
                let nombre = ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.ruta = Some(ruta);
                if ok {
                    self.avisar(format!("Guardado «{nombre}» ({cambios} bloque(s) actualizados). Comprobado al releerlo."), false, ahora);
                } else {
                    self.avisar(format!("Guardado «{nombre}», pero al releerlo hay avisos. Revísalo antes de usarlo."), true, ahora);
                }
            }
            Err(e) => self.avisar(format!("No se ha podido guardar: {e}"), true, ahora),
        }
    }

    fn dialogo_guardar_como(&mut self, ahora: f64) {
        let nombre = self
            .ruta
            .as_ref()
            .and_then(|r| r.file_stem())
            .map(|s| format!("{} - editado.sav", s.to_string_lossy()))
            .unwrap_or_else(|| "partida editada.sav".into());
        let mut d = rfd::FileDialog::new().add_filter("Partida de melonDS", &["sav"]).set_file_name(nombre);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.save_file() {
            self.guardar_en(r, ahora);
        }
    }

    // ------------------------------------------------------------------
    // Huecos
    // ------------------------------------------------------------------
    fn pk_en(&self, s: Sel) -> Option<&Pk5> {
        let sav = self.sav.as_ref()?;
        match s {
            Sel::Equipo(i) => sav.equipo.get(i)?.pk.as_ref(),
            Sel::Caja(c, h) => sav.cajas[c][h].pk.as_ref(),
        }
    }

    fn seleccionar(&mut self, s: Option<Sel>) {
        self.sel = s;
        self.al_seleccionar = s.map(|s| self.pk_en(s).cloned());
        if let Some(Sel::Caja(c, _)) = s {
            self.caja = c;
        }
    }

    /// Pone (o quita, con None) un Pokémon en un hueco. Devuelve dónde ha quedado.
    fn poner(&mut self, s: Sel, pk: Option<Pk5>) -> Result<Option<Sel>, String> {
        let datos = self.datos;
        let sav = self.sav.as_mut().ok_or("No hay partida abierta")?;
        match s {
            Sel::Caja(c, h) => {
                sav.cajas[c][h].pk = pk;
                Ok(Some(s))
            }
            Sel::Equipo(i) => match pk {
                Some(mut p) => {
                    p.actualizar_equipo(datos);
                    if i < sav.equipo.len() {
                        sav.equipo[i].pk = Some(p);
                        Ok(Some(Sel::Equipo(i)))
                    } else {
                        sav.equipo.push(Hueco::nuevo(Some(p)));
                        Ok(Some(Sel::Equipo(sav.equipo.len() - 1)))
                    }
                }
                None => {
                    if i >= sav.equipo.len() {
                        return Ok(None);
                    }
                    if sav.equipo.len() == 1 {
                        return Err("El equipo no puede quedarse vacío: el juego necesita al menos un Pokémon.".into());
                    }
                    sav.equipo.remove(i);
                    Ok(None)
                }
            },
        }
    }

    /// Mueve o intercambia dos huecos (arrastrar y soltar).
    fn mover(&mut self, a: Sel, b: Sel, ahora: f64) {
        if a == b {
            return;
        }
        let pa = self.pk_en(a).cloned();
        let pb = self.pk_en(b).cloned();
        if pa.is_none() {
            return;
        }
        let r = (|| -> Result<Option<Sel>, String> {
            match (a, b) {
                (Sel::Equipo(i), Sel::Equipo(j)) => {
                    let sav = self.sav.as_mut().unwrap();
                    if j >= sav.equipo.len() {
                        let h = sav.equipo.remove(i);
                        sav.equipo.push(h);
                        Ok(Some(Sel::Equipo(sav.equipo.len() - 1)))
                    } else {
                        sav.equipo.swap(i, j);
                        Ok(Some(b))
                    }
                }
                (Sel::Equipo(_), Sel::Caja(..)) => {
                    if self.sav.as_ref().map(|s| s.equipo.len()).unwrap_or(0) == 1 && pb.is_none() {
                        return Err("El equipo no puede quedarse vacío.".into());
                    }
                    self.poner(a, pb)?;
                    self.poner(b, pa)
                }
                (Sel::Caja(..), Sel::Equipo(_)) => {
                    let dest = self.poner(b, pa)?;
                    self.poner(a, pb)?;
                    Ok(dest)
                }
                (Sel::Caja(..), Sel::Caja(..)) => {
                    self.poner(a, pb)?;
                    self.poner(b, pa)
                }
            }
        })();
        match r {
            Ok(dest) => self.seleccionar(dest.or(Some(b))),
            Err(e) => self.avisar(e, true, ahora),
        }
    }

    fn crear_en(&mut self, s: Sel, ahora: f64) {
        let Some(sav) = self.sav.as_ref() else { return };
        let plantilla = sav.equipo.first().and_then(|h| h.pk.clone());
        let p = boundless::nuevo_pokemon(self.datos, self.idioma, &sav.entrenador, self.nueva_especie, self.nuevo_nivel, plantilla.as_ref());
        let nombre = Datos::nombre(&self.datos.n(self.idioma).especies, self.nueva_especie as usize);
        match self.poner(s, Some(p)) {
            Ok(dest) => {
                self.seleccionar(dest);
                self.avisar(format!("Creado {nombre} Nv. {}. Edítalo a la izquierda y guarda la partida.", self.nuevo_nivel), false, ahora);
            }
            Err(e) => self.avisar(e, true, ahora),
        }
    }

    fn primer_hueco_libre(&self) -> Option<Sel> {
        let sav = self.sav.as_ref()?;
        if self.derecha == PestanaDer::Equipo && sav.equipo.len() < 6 {
            return Some(Sel::Equipo(sav.equipo.len()));
        }
        for c in (self.caja..N_CAJAS).chain(0..self.caja) {
            if let Some(h) = sav.cajas[c].iter().position(|h| h.pk.is_none()) {
                return Some(Sel::Caja(c, h));
            }
        }
        if sav.equipo.len() < 6 {
            return Some(Sel::Equipo(sav.equipo.len()));
        }
        None
    }

    // ------------------------------------------------------------------
    // Barra de menú y estado
    // ------------------------------------------------------------------
    // ------------------------------------------------------------------
    // Deshacer / rehacer
    // ------------------------------------------------------------------
    fn cerrar_pendiente(&mut self) {
        if let Some(p) = self.pendiente.take() {
            self.deshacer.push(p);
            if self.deshacer.len() > MAX_HISTORIAL {
                self.deshacer.remove(0);
            }
            self.rehacer.clear();
        }
    }

    fn deshacer_paso(&mut self, ahora: f64) {
        self.cerrar_pendiente();
        let Some(sav) = self.sav.as_mut() else { return };
        match self.deshacer.pop() {
            Some(prev) => {
                self.rehacer.push(Instantanea::de(sav));
                prev.aplicar(sav);
                self.avisar(format!("Deshecho (quedan {} paso(s) para deshacer).", self.deshacer.len()), false, ahora);
            }
            None => self.avisar("No hay nada que deshacer.", false, ahora),
        }
    }

    fn rehacer_paso(&mut self, ahora: f64) {
        self.cerrar_pendiente();
        let Some(sav) = self.sav.as_mut() else { return };
        match self.rehacer.pop() {
            Some(sig) => {
                self.deshacer.push(Instantanea::de(sav));
                sig.aplicar(sav);
                self.avisar(format!("Rehecho (quedan {} paso(s) para rehacer).", self.rehacer.len()), false, ahora);
            }
            None => self.avisar("No hay nada que rehacer.", false, ahora),
        }
    }

    fn menu(&mut self, ui: &mut egui::Ui, ahora: f64) {
        egui::Panel::top("menu")
            .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::symmetric(10, 4)))
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    let hay = self.sav.is_some();
                    ui.menu_button("Archivo", |ui| {
                        if ui.add(egui::Button::new("Abrir...").shortcut_text("Ctrl+O")).clicked() {
                            ui.close();
                            self.dialogo_abrir(ahora);
                        }
                        if ui.add_enabled(hay, egui::Button::new("Guardar como...").shortcut_text("Ctrl+S")).clicked() {
                            ui.close();
                            self.dialogo_guardar_como(ahora);
                        }
                        if ui
                            .add_enabled(hay, egui::Button::new("Guardar (sobrescribir)"))
                            .on_hover_text("Sobrescribe el archivo abierto; antes crea una copia .bak")
                            .clicked()
                        {
                            ui.close();
                            if let Some(r) = self.ruta.clone() {
                                self.guardar_en(r, ahora);
                            }
                        }
                        ui.separator();
                        if ui.button("Salir").clicked() {
                            ui.close();
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button("Editar", |ui| {
                        let t = format!("Deshacer ({})", self.deshacer.len() + self.pendiente.is_some() as usize);
                        if ui.add_enabled(hay, egui::Button::new(t).shortcut_text("Ctrl+Z")).clicked() {
                            ui.close();
                            self.deshacer_paso(ahora);
                        }
                        let t = format!("Rehacer ({})", self.rehacer.len());
                        if ui.add_enabled(hay, egui::Button::new(t).shortcut_text("Ctrl+Y")).clicked() {
                            ui.close();
                            self.rehacer_paso(ahora);
                        }
                    });
                    ui.menu_button("Herramientas", |ui| {
                        if ui.add_enabled(hay, egui::Button::new("Mochila...")).clicked() {
                            ui.close();
                            self.ver_mochila = true;
                        }
                        if ui.add_enabled(hay, egui::Button::new("Avisos de la partida...")).clicked() {
                            ui.close();
                            self.ver_avisos = true;
                        }
                    });
                    ui.menu_button("Opciones", |ui| {
                        ui.label(RichText::new("Nombres").small().color(TEXTO_SUAVE));
                        if ui.radio(self.idioma == Idioma::Es, "Español").clicked() {
                            self.idioma = Idioma::Es;
                            ui.close();
                        }
                        if ui.radio(self.idioma == Idioma::En, "English").clicked() {
                            self.idioma = Idioma::En;
                            ui.close();
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(s) = &self.sav {
                            let e = &s.entrenador;
                            let nombre = self.ruta.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                            ui.label(RichText::new(format!("{}  ·  ID {:05}  ·  {}", e.nombre, e.tid, nombre)).color(TEXTO_SUAVE));
                            if s.hay_cambios() {
                                ui.label(RichText::new("Cambios sin guardar").color(AVISO));
                            }
                        }
                    });
                });
            });
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui, ahora: f64) {
        egui::Panel::bottom("estado")
            .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::symmetric(12, 5)))
            .show(ui, |ui| match &self.mensaje {
                Some(m) if m.hasta > ahora => {
                    ui.label(RichText::new(&m.texto).color(if m.error { ERROR } else { OK }));
                }
                _ => {
                    ui.label(
                        RichText::new("Clic: seleccionar   ·   Arrastrar: mover o intercambiar   ·   Clic derecho: crear, copiar, pegar, borrar   ·   Sin comprobaciones de legalidad")
                            .small()
                            .color(TEXTO_SUAVE),
                    );
                }
            });
    }

    // ------------------------------------------------------------------
    // Huecos de caja y equipo
    // ------------------------------------------------------------------
    fn info_hueco(&self, ui: &mut egui::Ui, pk: &Pk5) {
        let d = self.datos;
        let n = d.n(self.idioma);
        ui.set_max_width(320.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} ({})", pk.mote(), Datos::nombre(&n.especies, pk.especie() as usize))).strong());
            match pk.sexo() {
                0 => { glifo(ui, Glifo::Macho, 13.0, AZUL_MACHO); }
                1 => { glifo(ui, Glifo::Hembra, 13.0, ROSA_HEMBRA); }
                _ => {}
            }
            if pk.es_shiny() {
                glifo(ui, Glifo::Estrella, 13.0, ORO);
            }
        });
        ui.label(format!("Habilidad: {}", Datos::nombre(&n.habilidades, pk.habilidad() as usize)));
        ui.label(format!("Nivel: {}", pk.nivel(d)));
        if pk.objeto() != 0 {
            ui.label(format!("Objeto: {}", Datos::nombre(&n.objetos, pk.objeto() as usize)));
        }
        let et = ["PS", "Atq", "Def", "Vel", "AtE", "DfE"];
        let ev: Vec<String> = ORDEN_VISUAL.iter().map(|&i| format!("{} {}", pk.ev(i), et[i])).collect();
        let iv: Vec<String> = ORDEN_VISUAL.iter().map(|&i| format!("{} {}", pk.iv(i), et[i])).collect();
        ui.label(RichText::new(format!("EVs: {}", ev.join(" / "))).small());
        ui.label(RichText::new(format!("IVs: {}", iv.join(" / "))).small());
        ui.label(format!("Naturaleza {}", Datos::nombre(&n.naturalezas, pk.naturaleza() as usize)));
        ui.separator();
        for i in 0..4 {
            let m = pk.movimiento(i);
            if m == 0 {
                continue;
            }
            ui.horizontal(|ui| {
                if let Some(mv) = d.movimiento(m) {
                    let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(2), color_tipo(mv.tipo));
                }
                ui.label(Datos::nombre(&n.movimientos, m as usize));
            });
        }
    }

    fn hueco(&mut self, ui: &mut egui::Ui, s: Sel, ahora: f64) {
        let tam = TAM_HUECO;
        let pk = self.pk_en(s).cloned();
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(tam), Sense::hover());
        let resp = ui.interact(rect, egui::Id::unique(("hueco", s)), Sense::click_and_drag());
        let seleccionado = self.sel == Some(s);
        let dnd_encima = resp.dnd_hover_payload::<Sel>().is_some();
        let fondo = if seleccionado {
            ACENTO_SUAVE
        } else if resp.hovered() || dnd_encima {
            TARJETA_HOVER
        } else {
            TARJETA
        };
        ui.painter().rect_filled(rect, CornerRadius::same(4), fondo);
        let borde = if seleccionado || dnd_encima { Stroke::new(1.5, ACENTO) } else { Stroke::new(1.0, BORDE) };
        ui.painter().rect_stroke(rect, CornerRadius::same(4), borde, egui::StrokeKind::Inside);
        if let Some(pk) = &pk {
            if let Some(tex) = self.iconos.textura(ui.ctx(), self.datos, pk.especie(), pk.forma()) {
                let r = egui::Rect::from_center_size(rect.center() - vec2(0.0, 2.0), Vec2::splat(56.0));
                ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            } else {
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, format!("#{}", pk.especie()), egui::FontId::proportional(13.0), TEXTO_SUAVE);
            }
            ui.painter().text(
                rect.left_bottom() + vec2(4.0, -2.0),
                egui::Align2::LEFT_BOTTOM,
                format!("{}", pk.nivel(self.datos)),
                egui::FontId::proportional(10.5),
                TEXTO_SUAVE,
            );
            if pk.es_shiny() {
                estrella(ui.painter(), rect.right_top() + vec2(-8.0, 8.0), 5.0, ORO);
            }
            if pk.objeto() != 0 {
                ui.painter().circle_filled(rect.right_bottom() + vec2(-7.0, -7.0), 3.0, GLIFO);
            }
        }
        if pk.is_some() && resp.drag_started() {
            resp.dnd_set_drag_payload(s);
        }
        if let Some(origen) = resp.dnd_release_payload::<Sel>() {
            self.mover(*origen, s, ahora);
        }
        if resp.clicked() {
            self.seleccionar(Some(s));
        }
        let resp = match &pk {
            Some(p) => {
                let p = p.clone();
                resp.on_hover_ui(|ui| self.info_hueco(ui, &p))
            }
            None => resp,
        };
        resp.context_menu(|ui| {
            if pk.is_some() {
                if ui.button("Ver / editar").clicked() {
                    self.seleccionar(Some(s));
                    ui.close();
                }
                if ui.button("Copiar").clicked() {
                    self.portapapeles = pk.clone();
                    ui.close();
                }
            } else {
                let nombre = Datos::nombre(&self.datos.n(self.idioma).especies, self.nueva_especie as usize);
                if ui.button(format!("Crear {nombre} Nv. {} aquí", self.nuevo_nivel)).clicked() {
                    self.crear_en(s, ahora);
                    ui.close();
                }
            }
            if self.portapapeles.is_some() && ui.button("Pegar").clicked() {
                let p = self.portapapeles.clone();
                match self.poner(s, p) {
                    Ok(d) => self.seleccionar(d),
                    Err(e) => self.avisar(e, true, ahora),
                }
                ui.close();
            }
            if pk.is_some() && ui.button(RichText::new("Borrar").color(ERROR)).clicked() {
                match self.poner(s, None) {
                    Ok(_) => self.seleccionar(Some(s)),
                    Err(e) => self.avisar(e, true, ahora),
                }
                ui.close();
            }
        });
    }

    // ------------------------------------------------------------------
    // Panel derecho: Caja / Equipo / SAV
    // ------------------------------------------------------------------
    fn panel_derecho(&mut self, ui: &mut egui::Ui, ahora: f64) {
        ui.horizontal(|ui| {
            for (p, t) in [(PestanaDer::Caja, "Caja"), (PestanaDer::Equipo, "Equipo"), (PestanaDer::Sav, "SAV")] {
                if ui.add(egui::Button::new(t).selected(self.derecha == p).min_size(vec2(70.0, 26.0))).clicked() {
                    self.derecha = p;
                }
            }
        });
        ui.add_space(6.0);
        let ancho_rejilla = 6.0 * TAM_HUECO + 5.0 * ESP_HUECO;
        match self.derecha {
            PestanaDer::Caja => {
                let nombres = self.sav.as_ref().map(|s| s.nombres_cajas.clone()).unwrap_or_default();
                ui.horizontal(|ui| {
                    if boton(ui, Glifo::Izquierda, "").on_hover_text("Caja anterior").clicked() {
                        self.caja = (self.caja + N_CAJAS - 1) % N_CAJAS;
                    }
                    egui::ComboBox::from_id_salt("caja")
                        .width(ancho_rejilla - 2.0 * 44.0 - 16.0)
                        .height(420.0)
                        .selected_text(nombres.get(self.caja).cloned().unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for (i, n) in nombres.iter().enumerate() {
                                let cuenta = self.sav.as_ref().map(|s| s.cajas[i].iter().filter(|h| h.pk.is_some()).count()).unwrap_or(0);
                                ui.selectable_value(&mut self.caja, i, format!("{n}   ({cuenta}/30)"));
                            }
                        });
                    if boton(ui, Glifo::Derecha, "").on_hover_text("Caja siguiente").clicked() {
                        self.caja = (self.caja + 1) % N_CAJAS;
                    }
                });
                ui.add_space(4.0);
                let c = self.caja;
                egui::Grid::new(("caja", c)).spacing([ESP_HUECO, ESP_HUECO]).show(ui, |ui| {
                    for h in 0..HUECOS_CAJA {
                        self.hueco(ui, Sel::Caja(c, h), ahora);
                        if h % 6 == 5 {
                            ui.end_row();
                        }
                    }
                });
            }
            PestanaDer::Equipo => {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space((ancho_rejilla - (2.0 * TAM_HUECO + ESP_HUECO)) / 2.0);
                    egui::Grid::new("equipo").spacing([ESP_HUECO, ESP_HUECO]).show(ui, |ui| {
                        for i in 0..6 {
                            self.hueco(ui, Sel::Equipo(i), ahora);
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                });
            }
            PestanaDer::Sav => {
                self.pestana_sav(ui);
                return;
            }
        }
        ui.add_space(10.0);
        marco(ui, |ui| {
            ui.set_width(ancho_rejilla - 22.0);
            titulo_seccion(ui, "Nuevo Pokémon");
            let n = self.datos.n(self.idioma);
            let total = self.datos.num_especies();
            ui.horizontal(|ui| {
                combo_busqueda(ui, "nueva_especie", &mut self.nueva_especie, &n.especies, 190.0, &|i| i > 0 && i < total && !n.especies[i].is_empty());
                ui.label(RichText::new("Nv.").color(TEXTO_SUAVE));
                ui.add(egui::DragValue::new(&mut self.nuevo_nivel).range(1..=100));
            });
            ui.horizontal(|ui| {
                let vacio_sel = self.sel.filter(|&s| self.pk_en(s).is_none());
                if ui.add_enabled(vacio_sel.is_some(), egui::Button::new("Crear en el hueco elegido")).clicked() {
                    if let Some(s) = vacio_sel {
                        self.crear_en(s, ahora);
                    }
                }
                if ui.button("Crear en el primer libre").clicked() {
                    match self.primer_hueco_libre() {
                        Some(s) => self.crear_en(s, ahora),
                        None => self.avisar("No queda ningún hueco libre.", true, ahora),
                    }
                }
            });
        });
    }

    fn pestana_sav(&mut self, ui: &mut egui::Ui) {
        let Some(s) = &self.sav else { return };
        let e = s.entrenador.clone();
        let base = s.base;
        let contador = s.contador;
        let avisos = s.avisos.len();
        let total_cajas = s.n_pokemon_cajas();
        let ancho = 6.0 * TAM_HUECO + 5.0 * ESP_HUECO;
        marco(ui, |ui| {
            ui.set_width(ancho - 22.0);
            titulo_seccion(ui, "Partida");
            egui::Grid::new("sav_info").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                for (k, v) in [
                    ("Entrenador:", e.nombre.clone()),
                    ("ID / ID secreto:", format!("{:05} / {:05}", e.tid, e.sid)),
                    ("Pokémon en cajas:", total_cajas.to_string()),
                    ("Copia leída:", if base == 0 { "principal".into() } else { "de seguridad (0xC5000)".to_string() }),
                    ("Veces guardada:", contador.to_string()),
                ] {
                    etiqueta(ui, k);
                    ui.label(v);
                    ui.end_row();
                }
            });
        });
        ui.add_space(10.0);
        let bw = (ancho - 8.0) / 2.0;
        egui::Grid::new("sav_botones").spacing([8.0, 8.0]).show(ui, |ui| {
            if ui.add(egui::Button::new("Mochila").min_size(vec2(bw, 40.0))).clicked() {
                self.ver_mochila = true;
            }
            let t = if avisos == 0 { "Sumas de comprobación: OK".to_string() } else { format!("Avisos ({avisos})") };
            if ui.add(egui::Button::new(t).min_size(vec2(bw, 40.0))).clicked() {
                self.ver_avisos = true;
            }
            ui.end_row();
        });
    }

    // ------------------------------------------------------------------
    // Parte izquierda: pestañas verticales y editor
    // ------------------------------------------------------------------
    fn columna_pestanas(&mut self, ui: &mut egui::Ui) {
        let pk = self.sel.and_then(|s| self.pk_en(s)).cloned();
        let (rect, _) = ui.allocate_exact_size(vec2(110.0, 84.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(6), PANEL);
        if let Some(pk) = &pk {
            if let Some(tex) = self.iconos.textura(ui.ctx(), self.datos, pk.especie(), pk.forma()) {
                let r = egui::Rect::from_center_size(rect.center(), Vec2::splat(80.0));
                ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
            if pk.es_shiny() {
                estrella(ui.painter(), rect.left_top() + vec2(12.0, 12.0), 6.0, ORO);
            }
        }
        ui.add_space(4.0);
        for (p, t) in [
            (Pestana::Inicio, "Inicio"),
            (Pestana::Encuentro, "Encuentro"),
            (Pestana::Estadisticas, "Estadísticas"),
            (Pestana::Movimientos, "Movimientos"),
            (Pestana::EoVarios, "EO/Varios"),
        ] {
            let activo = self.pestana == p;
            let (r, resp) = ui.allocate_exact_size(vec2(110.0, 44.0), Sense::click());
            let fondo = if activo { TARJETA_HOVER } else if resp.hovered() { TARJETA } else { PANEL };
            ui.painter().rect_filled(r, CornerRadius::same(4), fondo);
            ui.painter().rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, BORDE), egui::StrokeKind::Inside);
            if activo {
                ui.painter().rect_filled(egui::Rect::from_min_size(r.min, vec2(4.0, r.height())), CornerRadius::same(2), ACENTO);
            }
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, t, egui::FontId::proportional(14.0), if activo { TEXTO } else { TEXTO_SUAVE });
            if resp.clicked() {
                self.pestana = p;
            }
        }
    }

    fn cabecera(&mut self, ui: &mut egui::Ui, pk: &Pk5, s: Sel, ahora: f64) {
        let d = self.datos;
        let n = d.n(self.idioma);
        ui.horizontal(|ui| {
            ui.label(RichText::new(pk.mote()).heading().strong());
            match pk.sexo() {
                0 => { glifo(ui, Glifo::Macho, 16.0, AZUL_MACHO); }
                1 => { glifo(ui, Glifo::Hembra, 16.0, ROSA_HEMBRA); }
                _ => {}
            }
            ui.label(RichText::new(format!("{}  ·  #{}  ·  Nv. {}", Datos::nombre(&n.especies, pk.especie() as usize), pk.especie(), pk.nivel(d))).color(TEXTO_SUAVE));
            if let Some(p) = d.personal(pk.especie(), pk.forma()) {
                insignia_tipo_tam(ui, &Datos::nombre(&n.tipos, p.t[0] as usize), p.t[0], 2.0);
                if p.t[1] != p.t[0] {
                    insignia_tipo_tam(ui, &Datos::nombre(&n.tipos, p.t[1] as usize), p.t[1], 2.0);
                }
            }
        });
        ui.horizontal(|ui| {
            let donde = match s {
                Sel::Equipo(i) => format!("Equipo, posición {}", i + 1),
                Sel::Caja(c, h) => format!("{}, hueco {}", self.sav.as_ref().map(|x| x.nombres_cajas[c].clone()).unwrap_or_default(), h + 1),
            };
            ui.label(RichText::new(donde).small().color(TEXTO_SUAVE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if boton_color(ui, Glifo::Papelera, "Borrar", ERROR).clicked() {
                    match self.poner(s, None) {
                        Ok(_) => self.seleccionar(Some(s)),
                        Err(e) => self.avisar(e, true, ahora),
                    }
                }
                if boton(ui, Glifo::Copiar, "Copiar").clicked() {
                    self.portapapeles = Some(pk.clone());
                    self.avisar("Copiado. Clic derecho en otro hueco y Pegar.", false, ahora);
                }
                let cambiado = self.al_seleccionar.as_ref().map(|o| o.as_ref() != Some(pk)).unwrap_or(false);
                ui.add_enabled_ui(cambiado, |ui| {
                    if boton(ui, Glifo::Deshacer, "Deshacer cambios").on_hover_text("Vuelve a como estaba al seleccionarlo").clicked() {
                        if let Some(orig) = self.al_seleccionar.clone() {
                            let _ = self.poner(s, orig);
                        }
                    }
                });
            });
        });
    }

    fn editor(&mut self, ui: &mut egui::Ui, ahora: f64) {
        let Some(s) = self.sel else {
            ui.label(RichText::new("Elige un hueco del equipo o de una caja (a la derecha).").color(TEXTO_SUAVE));
            return;
        };
        let Some(orig) = self.pk_en(s).cloned() else {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Hueco vacío").heading());
                ui.label(RichText::new("Elige especie y nivel y crea un Pokémon aquí.").color(TEXTO_SUAVE));
                ui.add_space(10.0);
                let n = self.datos.n(self.idioma);
                let total = self.datos.num_especies();
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 400.0).max(0.0) / 2.0);
                    combo_busqueda(ui, "especie_vacio", &mut self.nueva_especie, &n.especies, 200.0, &|i| i > 0 && i < total && !n.especies[i].is_empty());
                    ui.label("Nv.");
                    ui.add(egui::DragValue::new(&mut self.nuevo_nivel).range(1..=100));
                    if boton(ui, Glifo::Mas, "Crear").clicked() {
                        self.crear_en(s, ahora);
                    }
                });
                if let Some(p) = self.portapapeles.clone() {
                    ui.add_space(6.0);
                    if ui.button(format!("Pegar «{}»", p.mote())).clicked() {
                        match self.poner(s, Some(p)) {
                            Ok(d) => self.seleccionar(d),
                            Err(e) => self.avisar(e, true, ahora),
                        }
                    }
                }
            });
            return;
        };
        self.cabecera(ui, &orig, s, ahora);
        ui.separator();
        let Some(orig) = self.pk_en(s).cloned() else { return };
        let mut pk = orig.clone();
        let datos = self.datos;
        let idioma = self.idioma;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(4.0);
            match self.pestana {
                Pestana::Inicio => editor::inicio(ui, datos, idioma, &mut pk),
                Pestana::Encuentro => editor::encuentro(ui, datos, idioma, &mut pk),
                Pestana::Estadisticas => editor::estadisticas(ui, datos, idioma, &mut pk),
                Pestana::Movimientos => editor::movimientos(ui, datos, idioma, &mut pk),
                Pestana::EoVarios => editor::eo_varios(ui, datos, idioma, &mut pk),
            }
        });
        if pk != orig {
            if let Some(sav) = self.sav.as_mut() {
                match s {
                    Sel::Equipo(i) => {
                        pk.actualizar_equipo(datos);
                        if let Some(h) = sav.equipo.get_mut(i) {
                            h.pk = Some(pk);
                        }
                    }
                    Sel::Caja(c, h) => sav.cajas[c][h].pk = Some(pk),
                }
            }
        }
    }

    fn bienvenida(&mut self, ui: &mut egui::Ui, ahora: f64) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.25);
            ui.label(RichText::new("Editor de partidas de Boundless Black 2").heading().strong());
            ui.add_space(6.0);
            ui.label(RichText::new("Abre el .sav de melonDS (1 MB). El archivo no se toca hasta que guardes.").color(TEXTO_SUAVE));
            ui.add_space(16.0);
            if boton(ui, Glifo::Abrir, "Abrir partida...").clicked() {
                self.dialogo_abrir(ahora);
            }
            ui.add_space(10.0);
            ui.label(RichText::new("También puedes arrastrar el archivo .sav a esta ventana.").small().color(TEXTO_SUAVE));
        });
    }

    fn ventanas(&mut self, ctx: &egui::Context, ahora: f64) {
        if self.ver_mochila {
            let mut abierto = true;
            let mut msg = None;
            egui::Window::new("Mochila")
                .open(&mut abierto)
                .default_pos([150.0, 80.0])
                .default_size([640.0, 560.0])
                .collapsible(false)
                .show(ctx, |ui| {
                    if let Some(sav) = self.sav.as_mut() {
                        mochila::mostrar(ui, sav, self.datos, self.idioma, &mut self.mochila, &mut msg);
                    }
                });
            if let Some(m) = msg {
                self.avisar(m, false, ahora);
            }
            self.ver_mochila = abierto;
        }
        if self.ver_avisos {
            let avisos = self.sav.as_ref().map(|s| s.avisos.clone()).unwrap_or_default();
            let mut abierto = true;
            egui::Window::new("Avisos de la partida").open(&mut abierto).collapsible(false).default_width(480.0).show(ctx, |ui| {
                if avisos.is_empty() {
                    ui.label("Todas las sumas de comprobación están bien y no hay Pokémon corruptos.");
                }
                for a in &avisos {
                    ui.label(format!("- {a}"));
                }
            });
            self.ver_avisos = abierto;
        }
        if self.pedir_salir {
            egui::Modal::new(egui::Id::unique("modal_salir")).show(ctx, |ui| {
                ui.set_width(360.0);
                ui.heading("Hay cambios sin guardar");
                ui.label("¿Quieres salir igualmente? Se perderán los cambios.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Guardar como...").clicked() {
                        self.pedir_salir = false;
                        self.dialogo_guardar_como(ahora);
                    }
                    if ui.button(RichText::new("Salir sin guardar").color(ERROR)).clicked() {
                        self.salir_ya = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.button("Cancelar").clicked() {
                        self.pedir_salir = false;
                    }
                });
            });
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ahora = ctx.input(|i| i.time);

        let soltado = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(r) = soltado {
            self.abrir_ruta(r, ahora);
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.salir_ya && self.sav.as_ref().map(|s| s.hay_cambios()).unwrap_or(false) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pedir_salir = true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.dialogo_abrir(ahora);
        }
        if self.sav.is_some() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.dialogo_guardar_como(ahora);
        }
        // Ctrl+Z deshace y Ctrl+Y (o Ctrl+Mayús+Z) rehace, paso a paso. Se
        // atrapan antes que los campos de texto para que funcionen siempre.
        if self.sav.is_some() {
            let rehacer = ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)
                    || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z)
            });
            let deshacer = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z));
            if deshacer || rehacer {
                if let Some(id) = ctx.memory(|m| m.focused()) {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
                if rehacer {
                    self.rehacer_paso(ahora);
                } else {
                    self.deshacer_paso(ahora);
                }
            }
        }
        let antes = self.sav.as_ref().map(Instantanea::de);

        self.menu(ui, ahora);
        self.barra_estado(ui, ahora);
        if self.sav.is_none() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(FONDO)).show(ui, |ui| self.bienvenida(ui, ahora));
        } else {
            egui::Panel::left("pestanas")
                .resizable(false)
                .exact_size(126.0)
                .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::same(8)))
                .show(ui, |ui| self.columna_pestanas(ui));
            egui::Panel::right("derecha")
                .resizable(false)
                .exact_size(6.0 * TAM_HUECO + 5.0 * ESP_HUECO + 30.0)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(12)))
                .show(ui, |ui| self.panel_derecho(ui, ahora));
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::symmetric(16, 12)))
                .show(ui, |ui| self.editor(ui, ahora));
        }
        self.ventanas(&ctx, ahora);

        // Historial: los cambios seguidos (arrastrar un valor, escribir un
        // mote) se agrupan en un paso que se cierra al soltar el ratón y
        // dejar de escribir.
        if let (Some(a), Some(sav)) = (antes, self.sav.as_ref()) {
            if !a.igual(sav) {
                if self.pendiente.is_none() {
                    self.pendiente = Some(a);
                }
                self.ultimo_cambio = ahora;
            }
        }
        if self.pendiente.is_some() {
            let raton = ctx.input(|i| i.pointer.any_down());
            let escribiendo = ctx.memory(|m| m.focused()).is_some();
            if !raton && (!escribiendo || ahora - self.ultimo_cambio > 0.8) {
                self.cerrar_pendiente();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(300));
            }
        }
        if let Some(m) = &self.mensaje {
            if m.hasta > ahora {
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
    }
}
