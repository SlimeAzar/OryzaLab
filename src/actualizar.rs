//! Avisos de versión nueva y actualización automática desde las releases de
//! GitHub (https://github.com/SlimeAzar/OryzaLab/releases).
//!
//! En Android solo se avisa y se abre la descarga en el navegador. En Windows
//! se usa `curl.exe`, que viene con Windows 10/11, para no añadir librerías de
//! red al programa. Solo se consulta la API pública de GitHub; no se envía
//! ningún dato del usuario.

use boundless::i18n::tx;
#[cfg(not(target_os = "android"))]
use boundless::tf;
#[cfg(not(target_os = "android"))]
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "android"))]
use std::process::Command;
use std::sync::mpsc::{channel, Receiver};

pub const REPO: &str = "SlimeAzar/OryzaLab";
pub const VERSION: &str = boundless::VERSION;

#[derive(Clone, Debug)]
pub struct Novedad {
    pub version: String,
    pub notas: String,
    pub pagina: String,
    pub descarga: Option<String>,
}

#[cfg(not(target_os = "android"))]
fn curl() -> Command {
    let mut c = Command::new("curl.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // sin ventana de consola
    }
    c
}

/// "v1.2.3" -> (1, 2, 3)
fn numeros(v: &str) -> (u32, u32, u32) {
    let mut it = v.trim().trim_start_matches(['v', 'V']).split(['.', '-']).map(|x| x.parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

pub fn es_mas_nueva(remota: &str, local: &str) -> bool {
    numeros(remota) > numeros(local)
}

/// Archivo de la release que se descarga en este sistema.
fn es_descarga(nombre: &str) -> bool {
    if cfg!(target_os = "android") {
        nombre.to_ascii_lowercase().ends_with(".apk")
    } else {
        nombre.eq_ignore_ascii_case("OryzaLab.exe")
    }
}

#[cfg(target_os = "android")]
fn consultar(url: &str) -> Result<Vec<u8>, String> {
    crate::plataforma::android::descargar(url).ok_or_else(|| tx("sin conexión con GitHub", "no connection to GitHub").into())
}

#[cfg(not(target_os = "android"))]
fn consultar(url: &str) -> Result<Vec<u8>, String> {
    let out = curl()
        .args(["-sSL", "--max-time", "15", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: OryzaLab", url])
        .output()
        .map_err(|e| tf!("no se ha podido ejecutar curl: {e}", "could not run curl: {e}"))?;
    if !out.status.success() {
        return Err(tx("sin conexión con GitHub", "no connection to GitHub").into());
    }
    Ok(out.stdout)
}

/// Consulta la última release. `Ok(None)` si ya se tiene la última versión.
pub fn buscar() -> Result<Option<Novedad>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let v: serde_json::Value = serde_json::from_slice(&consultar(&url)?).map_err(|_| tx("respuesta de GitHub no válida", "invalid response from GitHub").to_string())?;
    let Some(tag) = v.get("tag_name").and_then(|t| t.as_str()) else {
        return Err(tx("todavía no hay ninguna versión publicada", "no version has been published yet").into());
    };
    if !es_mas_nueva(tag, VERSION) {
        return Ok(None);
    }
    let descarga = v.get("assets").and_then(|a| a.as_array()).and_then(|a| {
        a.iter()
            .find(|x| x.get("name").and_then(|n| n.as_str()).map(es_descarga).unwrap_or(false))
            .and_then(|x| x.get("browser_download_url")?.as_str().map(String::from))
    });
    Ok(Some(Novedad {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        notas: v.get("body").and_then(|b| b.as_str()).unwrap_or("").to_string(),
        pagina: v.get("html_url").and_then(|b| b.as_str()).unwrap_or("").to_string(),
        descarga,
    }))
}

/// Busca en segundo plano para no bloquear la ventana.
pub fn buscar_en_segundo_plano() -> Receiver<Result<Option<Novedad>, String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(buscar());
    });
    rx
}

#[cfg(not(target_os = "android"))]
fn ruta_vieja(exe: &Path) -> PathBuf {
    exe.with_extension("exe.viejo")
}

/// Borra el .exe anterior que queda tras actualizar.
#[cfg(not(target_os = "android"))]
pub fn limpiar_restos() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(ruta_vieja(&exe));
    }
}

/// Descarga la versión nueva, sustituye al .exe actual y lo vuelve a abrir.
/// Si va bien, hay que cerrar el programa justo después.
#[cfg(not(target_os = "android"))]
pub fn instalar(url: &str, ruta_sav: Option<&Path>) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let nuevo = exe.with_extension("exe.nuevo");
    let st = curl()
        .args(["-sSL", "--max-time", "300", "-H", "User-Agent: OryzaLab", "-o"])
        .arg(&nuevo)
        .arg(url)
        .status()
        .map_err(|e| tf!("no se ha podido ejecutar curl: {e}", "could not run curl: {e}"))?;
    let bytes = std::fs::read(&nuevo).unwrap_or_default();
    // Comprobación mínima: un ejecutable de Windows de tamaño razonable
    if !st.success() || bytes.len() < 1_000_000 || !bytes.starts_with(b"MZ") {
        let _ = std::fs::remove_file(&nuevo);
        return Err(tx("la descarga no es válida", "the download is not valid").into());
    }
    let viejo = ruta_vieja(&exe);
    let _ = std::fs::remove_file(&viejo);
    // En Windows se puede renombrar el .exe que está en marcha
    std::fs::rename(&exe, &viejo).map_err(|e| tf!("no se puede sustituir el programa: {e}", "can't replace the program: {e}"))?;
    if let Err(e) = std::fs::rename(&nuevo, &exe) {
        let _ = std::fs::rename(&viejo, &exe);
        return Err(tf!("no se puede sustituir el programa: {e}", "can't replace the program: {e}"));
    }
    let mut c = Command::new(&exe);
    if let Some(r) = ruta_sav {
        c.arg(r);
    }
    c.spawn().map_err(|e| tf!("actualizado, pero no se ha podido volver a abrir: {e}", "updated, but it couldn't be reopened: {e}"))?;
    Ok(())
}
