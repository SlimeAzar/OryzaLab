// En la versión final no se abre ventana de consola
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actualizar;
mod app;
mod editor;
mod mochila;
mod showdown;
mod ventana_cpu;
mod widgets;

const TITULO: &str = "OryzaLab · Editor de partidas de Pokémon Boundless Black 2";

/// Logo de OryzaLab (64x64 RGBA) para el icono de la ventana.
pub static ICONO_64: &[u8] = include_bytes!("../assets/icono_64.rgba");

fn posicion_pruebas() -> Option<[f32; 2]> {
    // Posición inicial opcional (útil para pruebas): EDITORSAV_POS=x,y
    std::env::var("EDITORSAV_POS").ok().and_then(|v| {
        let (a, b) = v.split_once(',')?;
        Some([a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?])
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let forzar_gpu = args.iter().any(|a| a == "--gpu");
    let forzar_cpu = args.iter().any(|a| a == "--cpu");
    let ruta_inicial = args.into_iter().find(|a| !a.starts_with("--"));
    let usar_gpu = forzar_gpu || (!forzar_cpu && app::motor_gpu_guardado());
    if !usar_gpu {
        let r = ruta_inicial.clone();
        let op = ventana_cpu::Opciones { titulo: TITULO.into(), tam: [1280.0, 820.0], tam_min: [980.0, 640.0], pos: posicion_pruebas() };
        match ventana_cpu::ejecutar(op, move |ctx| app::App::new(ctx, r, false)) {
            Ok(()) => return,
            // Si no se puede crear la ventana por CPU, se usa OpenGL
            Err(e) => eprintln!("Motor por CPU no disponible ({e}); se usa OpenGL"),
        }
    }
    let mut vista = eframe::egui::ViewportBuilder::default();
    if let Some(p) = posicion_pruebas() {
        vista = vista.with_position(p);
    }
    let opciones = eframe::NativeOptions {
        viewport: vista
            .with_icon(std::sync::Arc::new(eframe::egui::IconData { rgba: ICONO_64.to_vec(), width: 64, height: 64 }))
            .with_title(TITULO)
            .with_decorations(false).with_inner_size([1280.0, 820.0]).with_min_inner_size([980.0, 640.0]).with_drag_and_drop(true),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "OryzaLab",
        opciones,
        Box::new(move |cc| Ok(Box::new(app::App::new(&cc.egui_ctx, ruta_inicial, true)))),
    );
}
