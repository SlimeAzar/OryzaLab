//! Puente con Java (`Principal.java`): selector de archivos, teclado,
//! portapapeles, barras del sistema y descargas.

use super::Uso;
use eframe::egui::{self, Event, Key, Modifiers};
use jni::objects::{GlobalRef, JByteArray, JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jint};
use jni::{JNIEnv, JavaVM};
use std::fs::File;
use std::io::{Error, Read, Write};
use std::os::fd::FromRawFd;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

struct Java {
    vm: JavaVM,
    act: GlobalRef,
}

static JAVA: Mutex<Option<Java>> = Mutex::new(None);
static CTX: OnceLock<egui::Context> = OnceLock::new();
/// Documentos elegidos: la ruta `/doc/<i>/<nombre>` lleva a su dirección
static DOCS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ARCHIVOS: Mutex<Vec<(Uso, PathBuf)>> = Mutex::new(Vec::new());
static ENTRADA: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// Barras del sistema y teclado, en píxeles: izquierda, arriba, derecha, abajo
static MARGENES: Mutex<[i32; 4]> = Mutex::new([0; 4]);

pub fn set_contexto(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
}

fn repintar() {
    if let Some(c) = CTX.get() {
        c.request_repaint();
    }
}

/// Llama a Java. Una excepción de Java se descarta y devuelve None.
fn con_java<R>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<R>) -> Option<R> {
    let (vm, act) = {
        let g = JAVA.lock().unwrap();
        let j = g.as_ref()?;
        // SAFETY: el puntero sale de una JavaVM viva; solo hay una por proceso
        (unsafe { JavaVM::from_raw(j.vm.get_java_vm_pointer()) }.ok()?, j.act.clone())
    };
    let mut env = vm.attach_current_thread().ok()?;
    let r = f(&mut env, act.as_obj());
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
        return None;
    }
    r.ok()
}

// ---------------------------------------------------------------------------
// Archivos
// ---------------------------------------------------------------------------

/// Abre el selector del sistema; el resultado llega por `archivos()`.
pub fn pedir_abrir(uso: Uso) {
    con_java(|e, a| e.call_method(a, "abrir", "(I)V", &[JValue::Int(uso as i32)]).map(|_| ()));
}

pub fn pedir_crear(uso: Uso, nombre: &str) {
    con_java(|e, a| {
        let n = e.new_string(nombre)?;
        e.call_method(a, "crear", "(ILjava/lang/String;)V", &[JValue::Int(uso as i32), JValue::Object(&n)]).map(|_| ())
    });
}

/// Archivos elegidos desde la última vez.
pub fn archivos() -> Vec<(Uso, PathBuf)> {
    std::mem::take(&mut *ARCHIVOS.lock().unwrap())
}

pub fn uri(ruta: &Path) -> Option<String> {
    let r = ruta.strip_prefix("/doc").ok()?;
    let i: usize = r.iter().next()?.to_str()?.parse().ok()?;
    DOCS.lock().unwrap().get(i).cloned()
}

fn abrir_uri(uri: &str, modo: &str) -> std::io::Result<File> {
    let fd = con_java(|e, a| {
        let (u, m) = (e.new_string(uri)?, e.new_string(modo)?);
        e.call_method(a, "descriptor", "(Ljava/lang/String;Ljava/lang/String;)I", &[JValue::Object(&u), JValue::Object(&m)])?.i()
    })
    .unwrap_or(-1);
    if fd < 0 {
        return Err(Error::other("Android no deja abrir el archivo"));
    }
    // SAFETY: Java ha soltado el descriptor (detachFd); ahora es nuestro
    Ok(unsafe { File::from_raw_fd(fd) })
}

pub fn leer(ruta: &Path) -> std::io::Result<Vec<u8>> {
    let mut f = match uri(ruta) {
        Some(u) => abrir_uri(&u, "r")?,
        None => File::open(ruta)?,
    };
    let tam = f.metadata().map(|m| m.len() as usize).unwrap_or(0);
    // Una ROM ocupa 512 MB: se deja sitio para que crezca sin copiarla
    let extra = if tam > 64 << 20 { 24 << 20 } else { 64 };
    let mut v = Vec::new();
    v.try_reserve_exact(tam + extra).map_err(|_| Error::other("no hay memoria suficiente / not enough memory"))?;
    f.read_to_end(&mut v)?;
    Ok(v)
}

pub fn escribir(ruta: &Path, datos: &[u8]) -> std::io::Result<()> {
    let Some(u) = uri(ruta) else { return std::fs::write(ruta, datos) };
    let mut f = abrir_uri(&u, "wt").or_else(|_| abrir_uri(&u, "rwt"))?;
    f.write_all(datos)?;
    f.flush()?;
    let _ = f.sync_all();
    Ok(())
}

/// Carpeta privada de la app (configuración y copias de seguridad).
pub fn carpeta() -> Option<PathBuf> {
    static C: OnceLock<Option<PathBuf>> = OnceLock::new();
    C.get_or_init(|| {
        con_java(|e, a| {
            let o = e.call_method(a, "carpeta", "()Ljava/lang/String;", &[])?.l()?;
            let s: String = e.get_string(&JString::from(o))?.into();
            Ok(PathBuf::from(s))
        })
    })
    .clone()
}

// ---------------------------------------------------------------------------
// Portapapeles, enlaces, descargas y ventana
// ---------------------------------------------------------------------------

pub fn pegar() -> Option<String> {
    con_java(|e, a| {
        let o = e.call_method(a, "pegar", "()Ljava/lang/String;", &[])?.l()?;
        if o.is_null() {
            return Ok(None);
        }
        let s: String = e.get_string(&JString::from(o))?.into();
        Ok(Some(s))
    })
    .flatten()
}

fn con_texto(metodo: &str, t: &str) {
    con_java(|e, a| {
        let s = e.new_string(t)?;
        e.call_method(a, metodo, "(Ljava/lang/String;)V", &[JValue::Object(&s)]).map(|_| ())
    });
}

/// Descarga una página pequeña (la API de GitHub).
pub fn descargar(url: &str) -> Option<Vec<u8>> {
    con_java(|e, a| {
        let u = e.new_string(url)?;
        let o = e.call_method(a, "descargar", "(Ljava/lang/String;)[B", &[JValue::Object(&u)])?.l()?;
        if o.is_null() {
            return Ok(None);
        }
        e.convert_byte_array(JByteArray::from(o)).map(Some)
    })
    .flatten()
}

pub fn cerrar() {
    con_java(|e, a| e.call_method(a, "cerrar", "()V", &[]).map(|_| ()));
}

/// Iconos de la barra de estado oscuros con el tema claro.
pub fn tema(claro: bool) {
    con_java(|e, a| e.call_method(a, "tema", "(Z)V", &[JValue::Bool(claro as jboolean)]).map(|_| ()));
}

/// Antes de cada fotograma: teclado y márgenes de las barras del sistema.
pub fn entrada(ctx: &egui::Context, raw: &mut egui::RawInput) {
    raw.events.append(&mut ENTRADA.lock().unwrap());
    let m = MARGENES.lock().unwrap().map(|v| v as f32 / ctx.pixels_per_point());
    raw.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 { left: m[0], top: m[1], right: m[2], bottom: m[3] }));
}

/// Después de cada fotograma: muestra u oculta el teclado, copia y abre enlaces.
pub fn salida(ctx: &egui::Context) {
    static TECLADO: Mutex<bool> = Mutex::new(false);
    let quiere = ctx.output(|o| o.ime.is_some());
    let mut t = TECLADO.lock().unwrap();
    if *t != quiere {
        *t = quiere;
        con_java(|e, a| e.call_method(a, "teclado", "(Z)V", &[JValue::Bool(quiere as jboolean)]).map(|_| ()));
    }
    for c in ctx.output_mut(|o| std::mem::take(&mut o.commands)) {
        match c {
            egui::OutputCommand::CopyText(t) => con_texto("copiar", &t),
            egui::OutputCommand::OpenUrl(u) => con_texto("enlace", &u.url),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Llamadas de Java
// ---------------------------------------------------------------------------

#[no_mangle]
extern "system" fn Java_io_github_slimeazar_oryzalab_Principal_nIniciar(env: JNIEnv, act: JObject) {
    if let (Ok(vm), Ok(act)) = (env.get_java_vm(), env.new_global_ref(act)) {
        *JAVA.lock().unwrap() = Some(Java { vm, act });
    }
}

#[no_mangle]
extern "system" fn Java_io_github_slimeazar_oryzalab_Principal_nArchivo(mut env: JNIEnv, _c: JClass, uso: jint, uri: JString, nombre: JString) {
    let usos = [Uso::AbrirSav, Uso::GuardarSav, Uso::AbrirRom, Uso::GuardarRom, Uso::GuardarRegistro, Uso::GuardarCopia];
    let Some(uso) = usos.into_iter().find(|u| *u as i32 == uso) else { return };
    let (Ok(uri), Ok(nombre)) = (env.get_string(&uri).map(String::from), env.get_string(&nombre).map(String::from)) else { return };
    let i = {
        let mut d = DOCS.lock().unwrap();
        d.push(uri);
        d.len() - 1
    };
    ARCHIVOS.lock().unwrap().push((uso, PathBuf::from(format!("/doc/{i}/{}", nombre.replace('/', "_")))));
    repintar();
}

fn tecla(k: Key) {
    let mut e = ENTRADA.lock().unwrap();
    for pressed in [true, false] {
        e.push(Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
}

#[no_mangle]
extern "system" fn Java_io_github_slimeazar_oryzalab_Principal_nTexto(mut env: JNIEnv, _c: JClass, t: JString) {
    if let Ok(t) = env.get_string(&t).map(String::from) {
        ENTRADA.lock().unwrap().push(Event::Text(t));
        repintar();
    }
}

/// 1 borrar, 2 Intro
#[no_mangle]
extern "system" fn Java_io_github_slimeazar_oryzalab_Principal_nTecla(_env: JNIEnv, _c: JClass, cual: jint, veces: jint) {
    for _ in 0..veces.clamp(0, 200) {
        tecla(if cual == 1 { Key::Backspace } else { Key::Enter });
    }
    repintar();
}

#[no_mangle]
extern "system" fn Java_io_github_slimeazar_oryzalab_Principal_nMargenes(_env: JNIEnv, _c: JClass, i: jint, a: jint, d: jint, b: jint) {
    *MARGENES.lock().unwrap() = [i, a, d, b];
    repintar();
}
