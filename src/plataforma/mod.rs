//! Lo que cambia entre Windows y Android: elegir archivos, leerlos y
//! escribirlos, portapapeles y tamaño de la interfaz.
//!
//! En Android los archivos se eligen con el selector del sistema y no tienen
//! una ruta normal: `android.rs` inventa una ruta para cada documento
//! (`/doc/<número>/<nombre>`) y aquí se lee y se escribe con ella.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "android")]
pub mod android;

/// Para qué se ha pedido un archivo.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Uso {
    AbrirSav = 1,
    GuardarSav,
    AbrirRom,
    GuardarRom,
    GuardarRegistro,
    GuardarCopia,
}

/// ¿Interfaz para pantalla táctil?
pub const fn movil() -> bool {
    cfg!(target_os = "android")
}

/// Cambia las instrucciones de ratón y teclado por las de una pantalla táctil.
pub fn texto(t: &str) -> std::borrow::Cow<'_, str> {
    if !movil() {
        return t.into();
    }
    const CAMBIOS: [(&str, &str); 24] = [
        ("Abre una ROM o arrástrala a la ventana.", "Abre una ROM para empezar."),
        ("Open a ROM or drag it onto the window.", "Open a ROM to start."),
        ("Abre tu .sav o arrástralo a esta ventana.", "Abre tu .sav."),
        ("Open your .sav or drag it onto this window.", "Open your .sav."),
        (", o arrastra el archivo .sav a la ventana", ""),
        (", or drag the .sav file onto the window", ""),
        ("Abre (o arrastra) una", "Abre una"),
        ("Open (or drag in) a", "Open a"),
        ("A la derecha están", "En «Cajas y equipo» están"),
        ("On the right are", "In “Boxes & party” are"),
        ("Clic en un hueco: lo selecciona. Clic derecho › Ver: carga una copia del Pokémon en el editor de la izquierda.", "Toca un hueco › Ver: carga una copia del Pokémon en el editor."),
        ("Click a slot: selects it. Right-click › View: loads a copy of the Pokémon into the editor on the left.", "Tap a slot › View: loads a copy of the Pokémon into the editor."),
        ("Haz clic derecho en un Pokémon de la derecha", "Toca un Pokémon de tus cajas"),
        ("Right-click a Pokémon on the right", "Tap a Pokémon in your boxes"),
        ("hagas clic derecho en un hueco", "toques un hueco"),
        ("right-click a slot", "tap a slot"),
        ("Clic derecho en un hueco", "Toca un hueco"),
        ("Right-click a slot", "Tap a slot"),
        ("Clic derecho ›", "Tócalo ›"),
        ("Right-click ›", "Tap it ›"),
        ("Ctrl+Z", "Editar › Deshacer"),
        ("la ROM original nunca se modifica", "el .txt se guarda con su propio botón y la ROM original nunca se modifica"),
        ("(sobrescribe y deja una copia .bak)", "(sobrescribe; Archivo › Guardar la copia de seguridad recupera la anterior)"),
        ("(overwrites and keeps a .bak copy)", "(overwrites; File › Save the backup brings back the previous one)"),
    ];
    let en = boundless::i18n::tx("es", "en") == "en";
    let mut s = t.to_string();
    for (a, b) in CAMBIOS {
        let b = if a == "Ctrl+Z" && en { "Edit › Undo" } else { b };
        s = s.replace(a, b);
    }
    s.into()
}

static COMPACTO: AtomicBool = AtomicBool::new(false);

/// ¿Pantalla estrecha (teléfono)? Se calcula en cada fotograma.
pub fn compacto() -> bool {
    COMPACTO.load(Ordering::Relaxed)
}
pub fn set_compacto(v: bool) {
    COMPACTO.store(v, Ordering::Relaxed);
}

#[cfg(not(target_os = "android"))]
pub fn leer(ruta: &Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(ruta)
}
#[cfg(not(target_os = "android"))]
pub fn escribir(ruta: &Path, datos: &[u8]) -> std::io::Result<()> {
    std::fs::write(ruta, datos)
}
#[cfg(not(target_os = "android"))]
pub fn pegar() -> Option<String> {
    arboard::Clipboard::new().and_then(|mut c| c.get_text()).ok()
}
#[cfg(not(target_os = "android"))]
pub fn misma_ruta(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

#[cfg(target_os = "android")]
pub fn leer(ruta: &Path) -> std::io::Result<Vec<u8>> {
    android::leer(ruta)
}
#[cfg(target_os = "android")]
pub fn escribir(ruta: &Path, datos: &[u8]) -> std::io::Result<()> {
    android::escribir(ruta, datos)
}
#[cfg(target_os = "android")]
pub fn pegar() -> Option<String> {
    android::pegar()
}
#[cfg(target_os = "android")]
pub fn misma_ruta(a: &Path, b: &Path) -> bool {
    a == b || android::uri(a).is_some_and(|x| android::uri(b) == Some(x))
}
