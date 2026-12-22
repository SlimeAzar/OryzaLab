//! Arranque de OryzaLab en Android. El resto del código es el de ../src.
#![cfg(target_os = "android")]

#[path = "../../src/actualizar.rs"]
mod actualizar;
#[path = "../../src/aleatorio.rs"]
mod aleatorio;
#[path = "../../src/app.rs"]
mod app;
#[path = "../../src/editor.rs"]
mod editor;
#[path = "../../src/mochila.rs"]
mod mochila;
#[path = "../../src/plataforma/mod.rs"]
mod plataforma;
#[path = "../../src/showdown.rs"]
mod showdown;
#[path = "../../src/widgets.rs"]
mod widgets;

pub static ICONO_64: &[u8] = include_bytes!("../../assets/icono_64.rgba");

#[link(name = "log")]
extern "C" {
    fn __android_log_write(prioridad: i32, etiqueta: *const std::ffi::c_char, texto: *const std::ffi::c_char) -> i32;
}

/// Escribe en el registro de Android (adb logcat -s OryzaLab).
fn registrar(t: &str) {
    if let Ok(t) = std::ffi::CString::new(t.replace('\0', " ")) {
        // SAFETY: las dos cadenas acaban en cero y viven durante la llamada
        unsafe { __android_log_write(6, c"OryzaLab".as_ptr(), t.as_ptr()) };
    }
}

#[no_mangle]
fn android_main(android: winit::platform::android::activity::AndroidApp) {
    std::panic::set_hook(Box::new(|p| registrar(&p.to_string())));
    let op = eframe::NativeOptions { android_app: Some(android), ..Default::default() };
    let r = eframe::run_native(
        "OryzaLab",
        op,
        Box::new(|cc| {
            plataforma::android::set_contexto(&cc.egui_ctx);
            Ok(Box::new(app::App::new(&cc.egui_ctx, None, true)))
        }),
    );
    if let Err(e) = r {
        registrar(&format!("No se pudo iniciar: {e}"));
    }
    plataforma::android::cerrar();
}
