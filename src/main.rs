// En la versión final no se abre ventana de consola
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod editor;
mod mochila;
mod showdown;
mod widgets;

fn main() -> eframe::Result<()> {
    let ruta_inicial = std::env::args().nth(1);
    let mut vista = eframe::egui::ViewportBuilder::default();
    // Posición inicial opcional (útil para pruebas): EDITORSAV_POS=x,y
    if let Some((x, y)) = std::env::var("EDITORSAV_POS").ok().and_then(|v| {
        let (a, b) = v.split_once(',')?;
        Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
    }) {
        vista = vista.with_position([x, y]);
    }
    let opciones = eframe::NativeOptions {
        viewport: vista
            .with_title("Editor de partidas · Pokémon Boundless Black 2")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([980.0, 640.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "EditorSavBoundless",
        opciones,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, ruta_inicial)))),
    )
}
