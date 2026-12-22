//! Ventana principal:
//! - menú arriba; pestañas verticales y editor a la izquierda; Caja /
//!   Equipo / SAV a la derecha, separados por una línea que se puede arrastrar;
//! - el editor trabaja sobre una COPIA: clic (o "Ver") carga un Pokémon en el
//!   editor, y "Colocar" escribe esa copia en el hueco que se elija.

use boundless::huevos::OpcionesHuevos;
use std::sync::atomic::{AtomicBool, Ordering};
use boundless::{i18n::tx, tf};
use crate::editor;
use crate::mochila::{self, EstadoMochila};
use crate::plataforma::{self, compacto, movil, texto as texto_plataforma};
#[cfg(target_os = "android")]
use crate::plataforma::Uso;
use crate::widgets::*;
use boundless::datos::{Datos, Idioma};
use boundless::movs_nuevos;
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
    Cosmetica,
    EoVarios,
}

/// Secciones de la barra superior
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seccion {
    Editor,
    Randomizer,
    Ayuda,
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
}

/// Paso del historial: solo guarda lo que cambió (las cajas tocadas, el equipo
/// y la mochila si cambiaron), para no gastar memoria.
struct Paso {
    cajas: Vec<(usize, Vec<Hueco>)>,
    equipo: Option<Vec<Hueco>>,
    mochila: Option<Vec<Vec<Ranura>>>,
}

impl Paso {
    /// Valores de `antes` en lo que difiere de la partida actual.
    fn diferencia(antes: Instantanea, s: &Sav) -> Paso {
        let cajas = antes
            .cajas
            .into_iter()
            .enumerate()
            .filter(|(c, v)| v.iter().zip(&s.cajas[*c]).any(|(a, b)| a.pk != b.pk))
            .collect();
        let eq_igual = antes.equipo.len() == s.equipo.len() && antes.equipo.iter().zip(&s.equipo).all(|(a, b)| a.pk == b.pk);
        Paso {
            cajas,
            equipo: if eq_igual { None } else { Some(antes.equipo) },
            mochila: if antes.mochila == s.mochila { None } else { Some(antes.mochila) },
        }
    }

    /// Aplica el paso y devuelve el contrario (para rehacer/deshacer).
    fn aplicar(self, s: &mut Sav) -> Paso {
        let mut inv = Paso { cajas: Vec::new(), equipo: None, mochila: None };
        for (c, v) in self.cajas {
            inv.cajas.push((c, std::mem::replace(&mut s.cajas[c], v)));
        }
        if let Some(e) = self.equipo {
            inv.equipo = Some(std::mem::replace(&mut s.equipo, e));
        }
        if let Some(m) = self.mochila {
            inv.mochila = Some(std::mem::replace(&mut s.mochila, m));
        }
        inv
    }
}

/// Pasos que se guardan como máximo en el historial.
const MAX_HISTORIAL: usize = 300;
const ESP_HUECO: f32 = 4.0;

/// Preferencias que se recuerdan entre sesiones (tema e idioma).
#[cfg(target_os = "android")]
fn ruta_config() -> Option<PathBuf> {
    Some(plataforma::android::carpeta()?.join("config.txt"))
}

#[cfg(not(target_os = "android"))]
fn ruta_config() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    let nueva = PathBuf::from(&base).join("OryzaLab").join("config.txt");
    // Si solo existe la configuración de antes del cambio de nombre, se usa esa
    let vieja = PathBuf::from(&base).join("EditorSavBoundless").join("config.txt");
    Some(if !nueva.exists() && vieja.exists() { vieja } else { nueva })
}

const ZOOM_MIN: f32 = 0.4;
const ZOOM_MAX: f32 = 1.6;

/// ¿Se eligió el motor OpenGL (GPU) en Opciones? Por defecto se dibuja con la CPU.
pub fn motor_gpu_guardado() -> bool {
    let txt = ruta_config().and_then(|r| std::fs::read_to_string(r).ok()).unwrap_or_default();
    txt.lines().any(|l| l.trim() == "motor=gpu")
}

/// ¿Se esconde lo que hay dentro de los huevos en las cajas y el equipo?
static OCULTAR_HUEVOS: AtomicBool = AtomicBool::new(true);
/// Icono de huevo: el juego lo guarda en el número 683.
const ICONO_HUEVO: u16 = 683;

fn huevos_ocultos() -> bool {
    OCULTAR_HUEVOS.load(Ordering::Relaxed)
}

fn leer_config() -> (bool, Idioma, f32) {
    let txt = ruta_config().and_then(|r| std::fs::read_to_string(r).ok()).unwrap_or_default();
    let claro = txt.lines().any(|l| l.trim() == "tema=claro");
    let en = txt.lines().any(|l| l.trim() == "idioma=en");
    OCULTAR_HUEVOS.store(!txt.lines().any(|l| l.trim() == "huevos=ver"), Ordering::Relaxed);
    let zoom = txt.lines().find_map(|l| l.trim().strip_prefix("zoom=")?.parse::<f32>().ok()).unwrap_or(1.0).clamp(ZOOM_MIN, ZOOM_MAX);
    (claro, if en { Idioma::En } else { Idioma::Es }, zoom)
}

fn guardar_config(claro: bool, idioma: Idioma, zoom: f32, gpu: bool) {
    if let Some(r) = ruta_config() {
        if let Some(d) = r.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(
            r,
            format!(
                "tema={}\nidioma={}\nzoom={zoom:.1}\nmotor={}\nhuevos={}\n",
                if claro { "claro" } else { "oscuro" },
                if idioma == Idioma::En { "en" } else { "es" },
                if gpu { "gpu" } else { "cpu" },
                if huevos_ocultos() { "ocultar" } else { "ver" }
            ),
        );
    }
}

/// Qué se ve en el teléfono, donde no caben a la vez las cajas y el editor
#[derive(Clone, Copy, PartialEq, Eq)]
enum Vista {
    Cajas,
    Editor,
}

pub struct App {
    vista: Vista,
    /// Deshacer (`false`) o rehacer (`true`) pedido desde el menú
    pedir_historial: Option<bool>,
    /// Cerrar en cuanto se guarde (el selector de Android responde más tarde)
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    salir_al_guardar: bool,
    /// Android: última copia de seguridad (antes de sobrescribir)
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    copia: Option<PathBuf>,
    datos: &'static Datos,
    idioma: Idioma,
    claro: bool,
    /// Tamaño de las casillas de la caja (lupa + / -)
    zoom: f32,
    seccion: Seccion,
    /// Motor elegido para el próximo arranque y motor con el que se dibuja ahora
    motor_gpu: bool,
    #[cfg_attr(target_os = "android", allow(dead_code))]
    motor_actual_gpu: bool,
    /// Ventana "Nuevo Pokémon" y hueco donde crearlo
    ver_nuevo: bool,
    nuevo_destino: Option<Sel>,
    /// Ventana "Huevos aleatorios"
    ver_huevos: bool,
    op_huevos: OpcionesHuevos,
    cuantos_huevos: usize,
    sav: Option<Sav>,
    ruta: Option<PathBuf>,
    /// Hueco marcado en la cuadrícula
    sel: Option<Sel>,
    /// Copia que se está editando
    editor: Option<Pk5>,
    /// Cómo estaba la copia al cargarla o colocarla (para saber si hay
    /// cambios sin colocar)
    editor_base: Option<Pk5>,
    /// Hueco del que se cargó la copia
    editor_origen: Option<Sel>,
    caja: usize,
    pestana: Pestana,
    derecha: PestanaDer,
    mochila: EstadoMochila,
    ver_mochila: bool,
    nueva_especie: u16,
    nuevo_nivel: u8,
    mensaje: Option<Mensaje>,
    iconos: Iconos,
    ver_avisos: bool,
    pedir_salir: bool,
    salir_ya: bool,
    /// Búsqueda de versión nueva en GitHub (en segundo plano)
    busqueda: Option<std::sync::mpsc::Receiver<Result<Option<crate::actualizar::Novedad>, String>>>,
    busqueda_manual: bool,
    novedad: Option<crate::actualizar::Novedad>,
    /// Historial para Ctrl+Z / Ctrl+Y
    deshacer: Vec<Paso>,
    rehacer: Vec<Paso>,
    pendiente: Option<Instantanea>,
    ultimo_cambio: f64,
    /// Página del randomizer
    random: crate::aleatorio::EstadoRandom,
    /// Opción para elegir los movimientos experimentales en el editor
    /// (desactivada por defecto: en una ROM normal no existen)
    movs_nuevos_activo: bool,
}

impl App {
    pub fn new(ctx: &egui::Context, ruta: Option<String>, motor_actual_gpu: bool) -> App {
        #[cfg(not(target_os = "android"))]
        crate::actualizar::limpiar_restos();
        let (claro, idioma, zoom) = leer_config();
        aplicar_tema(ctx, claro);
        set_iconos_en(idioma == Idioma::En);
        #[cfg(target_os = "android")]
        plataforma::android::tema(claro);
        let mut app = App {
            vista: Vista::Cajas,
            pedir_historial: None,
            salir_al_guardar: false,
            copia: None,
            datos: Box::leak(Box::new(Datos::cargar())),
            idioma,
            claro,
            zoom,
            seccion: Seccion::Editor,
            motor_gpu: motor_gpu_guardado(),
            motor_actual_gpu,
            ver_nuevo: false,
            nuevo_destino: None,
            ver_huevos: false,
            op_huevos: OpcionesHuevos::default(),
            cuantos_huevos: HUECOS_CAJA,
            sav: None,
            ruta: None,
            sel: None,
            editor: None,
            editor_base: None,
            editor_origen: None,
            caja: 0,
            pestana: Pestana::Inicio,
            derecha: PestanaDer::Caja,
            mochila: EstadoMochila::default(),
            ver_mochila: false,
            nueva_especie: 25,
            nuevo_nivel: 5,
            mensaje: None,
            iconos: Iconos::default(),
            ver_avisos: false,
            pedir_salir: false,
            salir_ya: false,
            busqueda: Some(crate::actualizar::buscar_en_segundo_plano()),
            busqueda_manual: false,
            novedad: None,
            deshacer: Vec::new(),
            rehacer: Vec::new(),
            pendiente: None,
            ultimo_cambio: 0.0,
            random: Default::default(),
            movs_nuevos_activo: false,
        };
        if let Some(r) = ruta {
            app.abrir_ruta(PathBuf::from(r), 0.0);
        }
        app
    }

    fn avisar(&mut self, texto: impl Into<String>, error: bool, ahora: f64) {
        self.mensaje = Some(Mensaje { texto: texto_plataforma(&texto.into()).into_owned(), error, hasta: ahora + if error { 10.0 } else { 6.0 } });
    }

    fn cambiar_tema(&mut self, ctx: &egui::Context, claro: bool) {
        self.claro = claro;
        #[cfg(target_os = "android")]
        plataforma::android::tema(claro);
        aplicar_tema(ctx, claro);
        self.iconos = Iconos::default();
        guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
    }

    fn cambiar_idioma(&mut self, idioma: Idioma) {
        self.idioma = idioma;
        set_iconos_en(idioma == Idioma::En);
        guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
    }

    // ------------------------------------------------------------------
    // Archivo
    // ------------------------------------------------------------------
    fn abrir_ruta(&mut self, ruta: PathBuf, ahora: f64) {
        match plataforma::leer(&ruta).map_err(|e| e.to_string()).and_then(Sav::abrir) {
            Ok(s) => {
                let n = s.avisos.len();
                let txt = tf!("Abierta la partida de {} ({} en el equipo, {} en cajas).{}", "Opened {}'s save ({} in the party, {} in boxes).{}",
                    s.entrenador.nombre,
                    s.equipo.len(),
                    s.n_pokemon_cajas(),
                    if n > 0 { tf!(" {n} aviso(s).", " {n} warning(s).") } else { String::new() }
                );
                self.sav = Some(s);
                self.deshacer.clear();
                self.rehacer.clear();
                self.pendiente = None;
                self.ruta = Some(ruta);
                self.caja = 0;
                self.derecha = PestanaDer::Equipo;
                self.ver(Sel::Equipo(0));
                self.vista = Vista::Cajas;
                self.copia = None;
                self.avisar(txt, false, ahora);
                self.ver_avisos = n > 0;
            }
            Err(e) => self.avisar(tf!("No se ha podido abrir: {e}", "Could not open: {e}"), true, ahora),
        }
    }

    /// Movimientos experimentales que se pueden elegir: los 30 si la opción
    /// está activada; si no, ninguno.
    fn movs_ofrecidos(&self) -> Vec<u16> {
        if self.movs_nuevos_activo {
            movs_nuevos::GRUPO_A.iter().map(|m| m.id).collect()
        } else {
            Vec::new()
        }
    }

    #[cfg(target_os = "android")]
    fn dialogo_abrir(&mut self, _ahora: f64) {
        plataforma::android::pedir_abrir(Uso::AbrirSav);
    }

    #[cfg(not(target_os = "android"))]
    fn dialogo_abrir(&mut self, ahora: f64) {
        let mut d = rfd::FileDialog::new().add_filter(tx("Partida (.sav)", "Save file (.sav)"), &["sav"]).add_filter(tx("Todos", "All"), &["*"]);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.pick_file() {
            self.abrir_ruta(r, ahora);
        }
    }

    /// Guarda la partida. Devuelve true si se ha guardado bien.
    fn guardar_en(&mut self, ruta: PathBuf, ahora: f64) -> bool {
        let Some(s) = self.sav.as_mut() else { return false };
        // Android no deja crear archivos junto al abierto: la copia va a la
        // carpeta de la app y se puede sacar desde el menú Archivo
        #[cfg(target_os = "android")]
        if self.copia.is_none() && self.ruta.as_ref().is_some_and(|r| plataforma::misma_ruta(r, &ruta)) {
            let copia = || -> std::io::Result<PathBuf> {
                let dir = plataforma::android::carpeta().ok_or_else(|| std::io::Error::other("?"))?;
                let bak = dir.join("copia.sav");
                std::fs::write(&bak, plataforma::leer(&ruta)?)?;
                Ok(bak)
            };
            match copia() {
                Ok(b) => self.copia = Some(b),
                Err(e) => {
                    self.avisar(tf!("No se ha podido crear la copia de seguridad: {e}", "Could not create the backup: {e}"), true, ahora);
                    return false;
                }
            }
        }
        // Si se sobrescribe el archivo abierto, se guarda antes una copia .bak
        #[cfg(not(target_os = "android"))]
        if Some(&ruta) == self.ruta.as_ref() && ruta.exists() {
            let bak = PathBuf::from(format!("{}.bak", ruta.display()));
            if !bak.exists() {
                if let Err(e) = std::fs::copy(&ruta, &bak) {
                    self.avisar(tf!("No se ha podido crear la copia {}: {e}", "Could not create the backup {}: {e}", bak.display()), true, ahora);
                    return false;
                }
            }
        }
        let (bytes, cambios) = match s.exportar() {
            Ok(x) => x,
            Err(e) => {
                self.avisar(tf!("No se ha guardado: {e}", "Not saved: {e}"), true, ahora);
                return false;
            }
        };
        match plataforma::escribir(&ruta, &bytes) {
            Ok(()) => {
                let comprobado = plataforma::leer(&ruta).ok().and_then(|b| Sav::abrir(b).ok());
                let ok = comprobado.map(|c| c.avisos.is_empty()).unwrap_or(false);
                let nombre = ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.ruta = Some(ruta);
                if ok {
                    self.avisar(tf!("Guardado «{nombre}» ({cambios} bloque(s) actualizados). Comprobado al releerlo.", "Saved “{nombre}” ({cambios} block(s) updated). Verified by reading it back."), false, ahora);
                } else {
                    self.avisar(tf!("Guardado «{nombre}», pero al releerlo hay avisos. Revísalo antes de usarlo.", "Saved “{nombre}”, but reading it back shows warnings. Check it before using it."), true, ahora);
                }
                true
            }
            Err(e) => {
                self.avisar(tf!("No se ha podido guardar: {e}", "Could not save: {e}"), true, ahora);
                false
            }
        }
    }

    fn nombre_editado(&self) -> String {
        self
            .ruta
            .as_ref()
            .and_then(|r| r.file_stem())
            .map(|s| tf!("{} - editado.sav", "{} - edited.sav", s.to_string_lossy()))
            .unwrap_or_else(|| tx("partida editada.sav", "edited save.sav").into())
    }

    /// Pide dónde guardar; el archivo elegido llega después (`archivos_elegidos`).
    #[cfg(target_os = "android")]
    fn dialogo_guardar_como(&mut self, _ahora: f64) -> bool {
        plataforma::android::pedir_crear(Uso::GuardarSav, &self.nombre_editado());
        false
    }

    /// Archivos elegidos en el selector de Android.
    #[cfg(target_os = "android")]
    fn archivos_elegidos(&mut self, ctx: &egui::Context, ahora: f64) {
        for (uso, ruta) in plataforma::android::archivos() {
            match uso {
                Uso::AbrirSav => self.abrir_ruta(ruta, ahora),
                Uso::GuardarSav => {
                    if self.guardar_en(ruta, ahora) && self.salir_al_guardar {
                        self.salir_ya = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    self.salir_al_guardar = false;
                }
                Uso::AbrirRom => self.random.cargar(ruta),
                Uso::GuardarRom => self.random.guardar(ruta),
                Uso::GuardarRegistro => self.random.guardar_registro(ruta),
                Uso::GuardarCopia => {
                    let r = self.copia.as_ref().map(|c| std::fs::read(c).and_then(|b| plataforma::escribir(&ruta, &b)));
                    match r {
                        Some(Ok(())) => self.avisar(tx("Copia de seguridad guardada.", "Backup saved."), false, ahora),
                        Some(Err(e)) => self.avisar(tf!("No se ha podido guardar: {e}", "Could not save: {e}"), true, ahora),
                        None => {}
                    }
                }
            }
        }
    }

    /// Botón Atrás de Android: cierra lo último que se abrió.
    #[cfg(target_os = "android")]
    fn atras(&mut self, ctx: &egui::Context, pendiente: bool) {
        if egui::Popup::is_any_open(ctx) {
            egui::Popup::close_all(ctx);
        } else if self.pedir_salir {
            self.pedir_salir = false;
        } else if self.novedad.is_some() {
            self.novedad = None;
        } else if self.ver_nuevo || self.ver_huevos || self.ver_mochila || self.ver_avisos {
            self.ver_nuevo = false;
            self.ver_huevos = false;
            self.ver_mochila = false;
            self.ver_avisos = false;
        } else if self.seccion != Seccion::Editor {
            self.seccion = Seccion::Editor;
        } else if compacto() && self.sav.is_some() && self.vista == Vista::Editor {
            self.vista = Vista::Cajas;
        } else if pendiente {
            self.pedir_salir = true;
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    #[cfg(not(target_os = "android"))]
    fn dialogo_guardar_como(&mut self, ahora: f64) -> bool {
        let nombre = self.nombre_editado();
        let mut d = rfd::FileDialog::new().add_filter(tx("Partida (.sav)", "Save file (.sav)"), &["sav"]).set_file_name(nombre);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        match d.save_file() {
            Some(r) => self.guardar_en(r, ahora),
            None => false,
        }
    }

    // ------------------------------------------------------------------
    // Huecos y editor
    // ------------------------------------------------------------------
    fn pk_en(&self, s: Sel) -> Option<&Pk5> {
        let sav = self.sav.as_ref()?;
        match s {
            Sel::Equipo(i) => sav.equipo.get(i)?.pk.as_ref(),
            Sel::Caja(c, h) => sav.cajas[c][h].pk.as_ref(),
        }
    }

    fn nombre_hueco(&self, s: Sel) -> String {
        match s {
            Sel::Equipo(i) => tf!("Equipo {}", "Party {}", i + 1),
            Sel::Caja(c, h) => tf!("{}, hueco {}", "{}, slot {}", self.sav.as_ref().map(|x| x.nombres_cajas[c].clone()).unwrap_or_default(), h + 1),
        }
    }

    fn editor_con_cambios(&self) -> bool {
        self.editor.is_some() && self.editor != self.editor_base
    }

    /// "Ver": carga una copia del Pokémon del hueco en el editor.
    fn ver(&mut self, s: Sel) {
        self.sel = Some(s);
        if let Sel::Caja(c, _) = s {
            self.caja = c;
        }
        if let Some(p) = self.pk_en(s).cloned() {
            self.editor = Some(p.clone());
            self.editor_base = Some(p);
            self.editor_origen = Some(s);
            self.vista = Vista::Editor;
        }
    }

    /// Pone (o quita, con None) un Pokémon en un hueco. Devuelve dónde ha quedado.
    fn poner(&mut self, s: Sel, pk: Option<Pk5>) -> Result<Option<Sel>, String> {
        let datos = self.datos;
        let sav = self.sav.as_mut().ok_or(tx("No hay partida abierta", "No save file open"))?;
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
                        return Err(tx("El equipo no puede quedarse vacío: el juego necesita al menos un Pokémon.", "The party can't be empty: the game needs at least one Pokémon.").into());
                    }
                    sav.equipo.remove(i);
                    Ok(None)
                }
            },
        }
    }

    /// "Colocar": escribe la copia del editor en el hueco.
    fn colocar(&mut self, s: Sel, ahora: f64) {
        let Some(p) = self.editor.clone() else {
            self.avisar(tx("El editor está vacío: primero carga (Ver) o crea un Pokémon.", "The editor is empty: first load (View) or create a Pokémon."), true, ahora);
            return;
        };
        match self.poner(s, Some(p.clone())) {
            Ok(dest) => {
                let d = dest.unwrap_or(s);
                self.sel = Some(d);
                self.editor_base = Some(p);
                self.editor_origen = Some(d);
                self.vista = Vista::Cajas;
                let n = self.nombre_hueco(d);
                self.avisar(tf!("Colocado en {n}. Recuerda guardar la partida.", "Placed in {n}. Remember to save the file."), false, ahora);
            }
            Err(e) => self.avisar(e, true, ahora),
        }
    }

    fn borrar(&mut self, s: Sel, ahora: f64) {
        match self.poner(s, None) {
            Ok(_) => {
                if self.editor_origen == Some(s) {
                    self.editor_origen = None;
                }
                let n = self.nombre_hueco(s);
                self.avisar(tf!("Borrado el Pokémon de {n}. (Ctrl+Z lo recupera)", "Deleted the Pokémon in {n}. (Ctrl+Z brings it back)"), false, ahora);
            }
            Err(e) => self.avisar(e, true, ahora),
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
                        return Err(tx("El equipo no puede quedarse vacío.", "The party can't be empty.").into());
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
            Ok(dest) => {
                let d = dest.unwrap_or(b);
                self.sel = Some(d);
                if self.editor_origen == Some(a) {
                    self.editor_origen = Some(d);
                }
            }
            Err(e) => self.avisar(e, true, ahora),
        }
    }

    fn nuevo_en_editor(&mut self, ahora: f64) {
        let Some(sav) = self.sav.as_ref() else { return };
        let plantilla = sav.equipo.first().and_then(|h| h.pk.clone());
        let p = boundless::nuevo_pokemon(self.datos, self.idioma, &sav.entrenador, self.nueva_especie, self.nuevo_nivel, plantilla.as_ref());
        let nombre = Datos::nombre(&self.datos.n(self.idioma).especies, self.nueva_especie as usize);
        self.editor = Some(p);
        self.editor_base = None;
        self.editor_origen = None;
        self.vista = Vista::Editor;
        self.avisar(tf!("{nombre} Nv. {} está en el editor. Clic derecho en un hueco › Colocar.", "{nombre} Lv. {} is in the editor. Right-click a slot › Place.", self.nuevo_nivel), false, ahora);
    }

    fn importar_showdown(&mut self, ahora: f64) {
        let texto = match plataforma::pegar() {
            Some(t) => t,
            None => {
                self.avisar(tx("No hay texto en el portapapeles.", "There is no text in the clipboard."), true, ahora);
                return;
            }
        };
        let Some(sav) = self.sav.as_ref() else { return };
        let plantilla = sav.equipo.first().and_then(|h| h.pk.clone());
        match crate::showdown::importar(self.datos, self.idioma, &sav.entrenador, plantilla.as_ref(), &texto, &self.movs_ofrecidos()) {
            Ok((p, avisos)) => {
                let n = Datos::nombre(&self.datos.n(self.idioma).especies, p.especie() as usize);
                self.editor = Some(p);
                self.editor_base = None;
                self.editor_origen = None;
                self.vista = Vista::Editor;
                let extra = if avisos.is_empty() { String::new() } else { tf!(" Avisos: {}", " Warnings: {}", avisos.join("; ")) };
                self.avisar(tf!("Importado {n} al editor. Clic derecho en un hueco › Colocar.{extra}", "Imported {n} into the editor. Right-click a slot › Place.{extra}"), !avisos.is_empty(), ahora);
            }
            Err(e) => self.avisar(tf!("No se ha podido importar: {e}", "Could not import: {e}"), true, ahora),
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
    // Deshacer / rehacer (cambios en la partida)
    // ------------------------------------------------------------------
    fn cerrar_pendiente(&mut self) {
        if let (Some(a), Some(sav)) = (self.pendiente.take(), self.sav.as_ref()) {
            self.deshacer.push(Paso::diferencia(a, sav));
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
                let inv = prev.aplicar(sav);
                self.rehacer.push(inv);
                self.avisar(tf!("Deshecho (quedan {} paso(s) para deshacer).", "Undone ({} step(s) left to undo).", self.deshacer.len()), false, ahora);
            }
            None => self.avisar(tx("No hay nada que deshacer.", "Nothing to undo."), false, ahora),
        }
    }

    fn rehacer_paso(&mut self, ahora: f64) {
        self.cerrar_pendiente();
        let Some(sav) = self.sav.as_mut() else { return };
        match self.rehacer.pop() {
            Some(sig) => {
                let inv = sig.aplicar(sav);
                self.deshacer.push(inv);
                self.avisar(tf!("Rehecho (quedan {} paso(s) para rehacer).", "Redone ({} step(s) left to redo).", self.rehacer.len()), false, ahora);
            }
            None => self.avisar(tx("No hay nada que rehacer.", "Nothing to redo."), false, ahora),
        }
    }

    // ------------------------------------------------------------------
    // Menú y barra de estado
    // ------------------------------------------------------------------
    fn menu(&mut self, ui: &mut egui::Ui, ahora: f64) {
        egui::Panel::top("menu")
            .frame(egui::Frame::new().fill(FONDO()).inner_margin(egui::Margin::symmetric(10, 4)))
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    let hay = self.sav.is_some();
                    ui.menu_button(tx("Archivo", "File"), |ui| {
                        if ui.add(egui::Button::new(tx("Abrir...", "Open...")).shortcut_text(atajo("Ctrl+O"))).clicked() {
                            ui.close();
                            self.dialogo_abrir(ahora);
                        }
                        if ui.add_enabled(hay, egui::Button::new(tx("Guardar como...", "Save as...")).shortcut_text(atajo("Ctrl+S"))).clicked() {
                            ui.close();
                            self.dialogo_guardar_como(ahora);
                        }
                        if ui
                            .add_enabled(hay, egui::Button::new(tx("Guardar (sobrescribir)", "Save (overwrite)")))
                            .on_hover_text(tx("Sobrescribe el archivo abierto; antes crea una copia .bak", "Overwrites the open file; makes a .bak copy first"))
                            .clicked()
                        {
                            ui.close();
                            if let Some(r) = self.ruta.clone() {
                                self.guardar_en(r, ahora);
                            }
                        }
                        #[cfg(target_os = "android")]
                        if self.copia.is_some() && ui.button(tx("Guardar la copia de seguridad...", "Save the backup...")).clicked() {
                            ui.close();
                            plataforma::android::pedir_crear(Uso::GuardarCopia, tx("copia de la partida.sav", "save backup.sav"));
                        }
                        ui.separator();
                        if ui.button(tx("Salir", "Exit")).clicked() {
                            ui.close();
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button(tx("Editar", "Edit"), |ui| {
                        let t = tf!("Deshacer ({})", "Undo ({})", self.deshacer.len() + self.pendiente.is_some() as usize);
                        if ui.add_enabled(hay, egui::Button::new(t).shortcut_text(atajo("Ctrl+Z"))).clicked() {
                            ui.close();
                            self.pedir_historial = Some(false);
                            ui.ctx().request_repaint();
                        }
                        let t = tf!("Rehacer ({})", "Redo ({})", self.rehacer.len());
                        if ui.add_enabled(hay, egui::Button::new(t).shortcut_text(atajo("Ctrl+Y"))).clicked() {
                            ui.close();
                            self.pedir_historial = Some(true);
                            ui.ctx().request_repaint();
                        }
                    });
                    ui.menu_button(tx("Herramientas", "Tools"), |ui| {
                        if ui.add_enabled(hay, egui::Button::new(tx("Nuevo Pokémon...", "New Pokémon..."))).clicked() {
                            ui.close();
                            self.nuevo_destino = None;
                            self.ver_nuevo = true;
                        }
                        if ui.add_enabled(hay, egui::Button::new(tx("Huevos aleatorios...", "Random eggs..."))).clicked() {
                            ui.close();
                            self.abrir_huevos();
                        }
                        ui.menu_button("Showdown", |ui| {
                            if ui.add_enabled(hay, egui::Button::new(tx("Importar set desde el portapapeles", "Import set from clipboard"))).clicked() {
                                ui.close();
                                self.importar_showdown(ahora);
                            }
                            ui.separator();
                            if ui.add_enabled(self.editor.is_some(), egui::Button::new(tx("Exportar al portapapeles", "Export to clipboard"))).clicked() {
                                ui.close();
                                if let Some(p) = &self.editor {
                                    let t = crate::showdown::exportar(self.datos, p);
                                    ui.ctx().copy_text(t);
                                    self.avisar(tx("Copiado al portapapeles en formato Showdown.", "Copied to the clipboard in Showdown format."), false, ahora);
                                }
                            }
                            if ui.add_enabled(hay, egui::Button::new(tx("Exportar equipo al portapapeles", "Export party to clipboard"))).clicked() {
                                ui.close();
                                if let Some(s) = &self.sav {
                                    let t: Vec<String> = s.equipo.iter().filter_map(|h| h.pk.as_ref()).map(|p| crate::showdown::exportar(self.datos, p)).collect();
                                    ui.ctx().copy_text(t.join("\n"));
                                    self.avisar(tf!("Equipo copiado ({} Pokémon) en formato Showdown.", "Party copied ({} Pokémon) in Showdown format.", t.len()), false, ahora);
                                }
                            }
                            if ui.add_enabled(hay, egui::Button::new(tx("Exportar caja actual al portapapeles", "Export current box to clipboard"))).clicked() {
                                ui.close();
                                if let Some(s) = &self.sav {
                                    let t: Vec<String> = s.cajas[self.caja].iter().filter_map(|h| h.pk.as_ref()).map(|p| crate::showdown::exportar(self.datos, p)).collect();
                                    ui.ctx().copy_text(t.join("\n"));
                                    self.avisar(tf!("Caja copiada ({} Pokémon) en formato Showdown.", "Box copied ({} Pokémon) in Showdown format.", t.len()), false, ahora);
                                }
                            }
                        });
                        ui.separator();
                        if ui.add_enabled(hay, egui::Button::new(tx("Mochila...", "Bag..."))).clicked() {
                            ui.close();
                            self.ver_mochila = true;
                        }
                        if ui.add_enabled(hay, egui::Button::new(tx("Avisos de la partida...", "Save file warnings..."))).clicked() {
                            ui.close();
                            self.ver_avisos = true;
                        }
                    });
                    ui.menu_button(tx("Opciones", "Options"), |ui| {
                        #[cfg(not(target_os = "android"))]
                        ui.menu_button(tx("Motor de dibujo", "Renderer"), |ui| {
                            let actual = if self.motor_actual_gpu { "OpenGL (GPU)" } else { "CPU" };
                            ui.label(RichText::new(tf!("Ahora: {actual}. El cambio se aplica al reiniciar.", "Now: {actual}. The change applies after restarting.")).small().color(TEXTO_SUAVE()));
                            if ui.radio(!self.motor_gpu, tx("CPU (gasta menos memoria)", "CPU (uses less memory)")).clicked() {
                                self.motor_gpu = false;
                                guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
                                ui.close();
                            }
                            if ui.radio(self.motor_gpu, tx("OpenGL (usa la tarjeta gráfica)", "OpenGL (uses the graphics card)")).clicked() {
                                self.motor_gpu = true;
                                guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
                                ui.close();
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.movs_nuevos_activo, tx("Movimientos nuevos (experimental)", "New moves (experimental)"));
                            info(ui, tx(
                                "Permite poner a tus Pokémon los 70 movimientos que añade el randomizer con «Añadir más movimientos (experimental)», como Pikaturbo.

Solo existen en ROMs aleatorizadas con esa opción: en una ROM normal de Boundless Black 2 el juego se puede colgar al usarlos. Actívala solo si juegas con una de esas ROMs.",
                                "Lets you give your Pokémon the 70 moves the randomizer adds with \"Add more moves (experimental)\", such as Zippy Zap.

They only exist in ROMs randomized with that option: in a normal Boundless Black 2 ROM the game may freeze when using them. Turn it on only if you play with one of those ROMs.",
                            ));
                        });
                        if ui.button(tx("Buscar actualizaciones", "Check for updates")).clicked() {
                            ui.close();
                            self.busqueda = Some(crate::actualizar::buscar_en_segundo_plano());
                            self.busqueda_manual = true;
                            self.avisar(tx("Buscando actualizaciones...", "Checking for updates..."), false, ahora);
                        }
                        ui.label(RichText::new(format!("OryzaLab {}", crate::actualizar::VERSION)).small().color(TEXTO_SUAVE()));
                        ui.separator();
                        ui.menu_button(tx("Tema", "Theme"), |ui| {
                            let ctx = ui.ctx().clone();
                            if ui.radio(!self.claro, tx("Oscuro", "Dark")).clicked() {
                                self.cambiar_tema(&ctx, false);
                                ui.close();
                            }
                            if ui.radio(self.claro, tx("Claro", "Light")).clicked() {
                                self.cambiar_tema(&ctx, true);
                                ui.close();
                            }
                        });
                    });
                    if compacto() {
                        return;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(s) = &self.sav {
                            let e = &s.entrenador;
                            let nombre = self.ruta.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                            ui.label(RichText::new(format!("{}  ·  ID {:05}  ·  {}", e.nombre, e.tid, nombre)).color(TEXTO_SUAVE()));
                            if s.hay_cambios() {
                                ui.label(RichText::new(tx("Cambios sin guardar", "Unsaved changes")).color(AVISO()));
                            }
                        }
                    });
                });
            });
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui, ahora: f64) {
        egui::Panel::bottom("estado")
            .frame(egui::Frame::new().fill(FONDO()).inner_margin(egui::Margin::symmetric(12, 5)))
            .show(ui, |ui| match &self.mensaje {
                Some(m) if m.hasta > ahora => {
                    ui.label(RichText::new(&m.texto).color(if m.error { ERROR() } else { OK() }));
                }
                _ if movil() => {
                    let cambios = self.sav.as_ref().is_some_and(|s| s.hay_cambios());
                    let (t, c) = if cambios {
                        (tx("Cambios sin guardar", "Unsaved changes"), AVISO())
                    } else if self.sav.is_some() {
                        (tx("Toca un hueco para ver, colocar o borrar. Arrastra para mover.", "Tap a slot to view, place or delete. Drag to move."), TEXTO_SUAVE())
                    } else {
                        ("", TEXTO_SUAVE())
                    };
                    ui.label(RichText::new(t).small().color(c));
                }
                _ => {
                    ui.label(
                        RichText::new(
                            tx("Clic: seleccionar   ·   Clic derecho: Ver, Colocar, Borrar   ·   Arrastrar: mover o intercambiar   ·   Ctrl+Z / Ctrl+Y: deshacer / rehacer", "Click: select   ·   Right-click: View, Place, Delete   ·   Drag: move or swap   ·   Ctrl+Z / Ctrl+Y: undo / redo"),
                        )
                        .small()
                        .color(TEXTO_SUAVE()),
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
        ui.set_max_width(330.0);
        if pk.es_huevo() {
            let t = match pk.amistad() {
                0 | 1 => tx("Huevo: está a punto de abrirse", "Egg: about to hatch").to_string(),
                c => tf!("Huevo: le faltan unos {} pasos", "Egg: about {} steps to go", c as u32 * 256),
            };
            ui.label(RichText::new(t).strong());
            if huevos_ocultos() {
                ui.label(RichText::new(texto_plataforma(tx("Clic derecho › Ver enseña lo que hay dentro", "Right-click › View shows what's inside"))).small().color(TEXTO_SUAVE()));
                return;
            }
        }
        ui.horizontal(|ui| {
            if let Some(t) = textura_ball(ui.ctx(), pk.ball()) {
                ui.image((t.id(), vec2(20.0, 20.0)));
            }
            ui.label(RichText::new(format!("{} ({})", pk.mote(), Datos::nombre(&n.especies, pk.especie() as usize))).strong());
            match pk.sexo() {
                0 => {
                    glifo(ui, Glifo::Macho, 13.0, AZUL_MACHO());
                }
                1 => {
                    glifo(ui, Glifo::Hembra, 13.0, ROSA_HEMBRA());
                }
                _ => {}
            }
            if pk.es_shiny() {
                glifo(ui, Glifo::Estrella, 13.0, ORO());
            }
        });
        ui.label(tf!("Habilidad: {}", "Ability: {}", Datos::nombre(&n.habilidades, pk.habilidad() as usize)));
        ui.label(tf!("Nivel: {}", "Level: {}", pk.nivel(d)));
        if pk.objeto() != 0 {
            ui.horizontal(|ui| {
                icono_objeto(ui, pk.objeto(), 20.0);
                ui.label(tf!("Objeto: {}", "Item: {}", Datos::nombre(&n.objetos, pk.objeto() as usize)));
            });
        }
        let et = [tx("PS", "HP"), tx("Atq", "Atk"), "Def", tx("Vel", "Spe"), tx("AtE", "SpA"), tx("DfE", "SpD")];
        let ev: Vec<String> = ORDEN_VISUAL.iter().map(|&i| format!("{} {}", pk.ev(i), et[i])).collect();
        let iv: Vec<String> = ORDEN_VISUAL.iter().map(|&i| format!("{} {}", pk.iv(i), et[i])).collect();
        ui.label(RichText::new(format!("EVs: {}", ev.join(" / "))).small());
        ui.label(RichText::new(format!("IVs: {}", iv.join(" / "))).small());
        ui.label(tf!("Naturaleza {}", "{} nature", Datos::nombre(&n.naturalezas, pk.naturaleza() as usize)));
        ui.separator();
        for i in 0..4 {
            let m = pk.movimiento(i);
            if m == 0 {
                continue;
            }
            ui.horizontal(|ui| {
                if let Some(mv) = d.movimiento(m) {
                    insignia_tipo_tam(ui, &Datos::nombre(&n.tipos, mv.tipo as usize), mv.tipo, 1.0);
                }
                ui.label(Datos::nombre(&n.movimientos, m as usize));
            });
        }
        ui.separator();
        ui.label(RichText::new(tf!("Lugar: {}", "Location: {}", n.lugar(pk.lugar_encuentro()))).small().color(TEXTO_SUAVE()));
    }

    fn hueco(&mut self, ui: &mut egui::Ui, s: Sel, tam: f32, sobre_fondo: bool, ahora: f64) {
        let pk = self.pk_en(s).cloned();
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(tam), Sense::hover());
        let resp = ui.interact(rect, egui::Id::unique(("hueco", s)), Sense::click_and_drag());
        let seleccionado = self.sel == Some(s);
        let es_origen = self.editor_origen == Some(s);
        let dnd_encima = resp.dnd_hover_payload::<Sel>().is_some();
        let fondo = if seleccionado {
            ACENTO_SUAVE().gamma_multiply(if sobre_fondo { 0.85 } else { 1.0 })
        } else if resp.hovered() || dnd_encima {
            TARJETA_HOVER().gamma_multiply(if sobre_fondo { 0.6 } else { 1.0 })
        } else if sobre_fondo {
            Color32::TRANSPARENT
        } else {
            TARJETA()
        };
        ui.painter().rect_filled(rect, CornerRadius::same(4), fondo);
        let borde = if seleccionado || dnd_encima {
            Stroke::new(2.0, ACENTO())
        } else if es_origen {
            Stroke::new(1.5, ACENTO().gamma_multiply(0.6))
        } else if sobre_fondo {
            Stroke::new(1.0, Color32::from_black_alpha(70))
        } else {
            Stroke::new(1.0, BORDE())
        };
        ui.painter().rect_stroke(rect, CornerRadius::same(4), borde, egui::StrokeKind::Inside);
        // ¿Se está arrastrando este Pokémon? Entonces el hueco se ve vacío y el
        // icono sigue al ratón
        let arrastrando_este = resp.dragged() && pk.is_some();
        let huevo = pk.as_ref().is_some_and(|p| p.es_huevo());
        let oculto = huevo && huevos_ocultos();
        if let Some(pk) = &pk {
            let (especie, forma) = if oculto { (ICONO_HUEVO, 0) } else { (pk.especie(), pk.forma()) };
            if let Some(tex) = self.iconos.textura(ui.ctx(), self.datos, especie, forma) {
                let lado = (tam - 4.0).min(110.0);
                let r = egui::Rect::from_center_size(rect.center() - vec2(0.0, 2.0), Vec2::splat(lado));
                let tinte = if arrastrando_este { Color32::from_white_alpha(60) } else { Color32::WHITE };
                ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tinte);
                if arrastrando_este {
                    if let Some(pos) = ui.ctx().pointer_latest_pos() {
                        let capa = egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("arrastre_pokemon"));
                        let r = egui::Rect::from_center_size(pos, Vec2::splat(lado * 1.1));
                        ui.ctx().layer_painter(capa).image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                }
            } else {
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, format!("#{}", pk.especie()), egui::FontId::proportional(13.0), TEXTO_SUAVE());
            }
            let nivel_col = if sobre_fondo { Color32::WHITE } else { TEXTO_SUAVE() };
            let pos = rect.left_bottom() + vec2(4.0, -2.0);
            if sobre_fondo {
                ui.painter().text(pos + vec2(1.0, 1.0), egui::Align2::LEFT_BOTTOM, format!("{}", pk.nivel(self.datos)), egui::FontId::proportional(10.5), Color32::from_black_alpha(200));
            }
            ui.painter().text(pos, egui::Align2::LEFT_BOTTOM, format!("{}", pk.nivel(self.datos)), egui::FontId::proportional(10.5), nivel_col);
            if pk.es_shiny() && !oculto {
                estrella(ui.painter(), rect.right_top() + vec2(-8.0, 8.0), 5.0, ORO());
            }
            // A la vista, un huevo se distingue por el icono pequeño de la esquina
            if huevo && !oculto {
                if let Some(t) = self.iconos.textura(ui.ctx(), self.datos, ICONO_HUEVO, 0) {
                    let r = egui::Rect::from_center_size(rect.left_top() + Vec2::splat(tam * 0.2), Vec2::splat(tam * 0.5));
                    ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
            }
            if pk.objeto() != 0 {
                ui.painter().circle_filled(rect.right_bottom() + vec2(-7.0, -7.0), 3.0, GLIFO());
            }
        }
        if pk.is_some() && resp.drag_started() {
            resp.dnd_set_drag_payload(s);
        }
        if let Some(origen) = resp.dnd_release_payload::<Sel>() {
            self.mover(*origen, s, ahora);
        }
        // Clic: solo marca el hueco. Para cargarlo en el editor: clic derecho › Ver
        if resp.clicked() {
            self.sel = Some(s);
            if let Sel::Caja(c, _) = s {
                self.caja = c;
            }
        }
        let arrastrando = egui::DragAndDrop::has_any_payload(ui.ctx());
        let resp = match &pk {
            Some(p) if !arrastrando && !movil() => {
                let p = p.clone();
                resp.on_hover_ui(|ui| self.info_hueco(ui, &p))
            }
            _ => resp,
        };
        let hay_editor = self.editor.is_some();
        // Con ratón, clic derecho; en pantallas táctiles, un toque
        let menu = if movil() { egui::Popup::menu(&resp) } else { egui::Popup::context_menu(&resp) };
        menu.show(|ui| {
            if ui.add_enabled(pk.is_some(), egui::Button::new(tx("Ver", "View"))).clicked() {
                self.ver(s);
                ui.close();
            }
            if ui
                .add_enabled(hay_editor, egui::Button::new(tx("Colocar", "Place")))
                .on_hover_text(tx("Escribe aquí el Pokémon del editor", "Writes the editor's Pokémon here"))
                .clicked()
            {
                self.colocar(s, ahora);
                ui.close();
            }
            if ui.add_enabled(pk.is_some(), egui::Button::new(RichText::new(tx("Borrar", "Delete")).color(ERROR()))).clicked() {
                self.borrar(s, ahora);
                ui.close();
            }
            if pk.is_none() {
                ui.separator();
                if ui.button(tx("Nuevo Pokémon aquí...", "New Pokémon here...")).clicked() {
                    self.sel = Some(s);
                    self.nuevo_destino = Some(s);
                    self.ver_nuevo = true;
                    ui.close();
                }
            }
            if let (true, Some(p)) = (movil(), &pk) {
                ui.separator();
                self.info_hueco(ui, p);
            }
        });
    }

    // ------------------------------------------------------------------
    // Panel derecho: Caja / Equipo / SAV
    // ------------------------------------------------------------------
    fn panel_derecho(&mut self, ui: &mut egui::Ui, ahora: f64, ancho: f32) {
        ui.horizontal(|ui| {
            // Con el panel estrecho los botones se encogen para no pisar la lupa
            // (la lupa ocupa unos 140 px: icono, −, porcentaje y +)
            let esp = ui.spacing().item_spacing.x;
            let ancho_boton = ((ancho - 140.0 - 3.0 * esp) / 3.0).clamp(44.0, 64.0);
            for (p, t) in [(PestanaDer::Caja, tx("Caja", "Box")), (PestanaDer::Equipo, tx("Equipo", "Party")), (PestanaDer::Sav, "SAV")] {
                if ui.add(egui::Button::new(t).selected(self.derecha == p).min_size(vec2(ancho_boton, 26.0))).clicked() {
                    self.derecha = p;
                }
            }
            // Lupa: tamaño de las casillas
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut cambiar = 0.0;
                if ui.add_enabled(self.zoom < ZOOM_MAX - 0.01, egui::Button::new(RichText::new("+").strong()).min_size(vec2(26.0, 26.0))).on_hover_text(tx("Casillas más grandes", "Bigger slots")).clicked() {
                    cambiar = 0.1;
                }
                ui.label(RichText::new(format!("{:.0}%", self.zoom * 100.0)).small().color(TEXTO_SUAVE()));
                if ui.add_enabled(self.zoom > ZOOM_MIN + 0.01, egui::Button::new(RichText::new("−").strong()).min_size(vec2(26.0, 26.0))).on_hover_text(tx("Casillas más pequeñas (para ver la caja entera)", "Smaller slots (to see the whole box)")).clicked() {
                    cambiar = -0.1;
                }
                glifo(ui, Glifo::Buscar, 16.0, GLIFO()).on_hover_text(tx("Tamaño de las casillas", "Slot size"));
                if cambiar != 0.0 {
                    self.zoom = ((self.zoom + cambiar) * 10.0).round() / 10.0;
                    self.zoom = self.zoom.clamp(ZOOM_MIN, ZOOM_MAX);
                    guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
                }
            });
        });
        ui.add_space(6.0);
        // El tamaño sale del ancho del panel (que no cambia al cambiar de caja
        // o de pestaña) y de la lupa; lo que no quepa se desplaza con scroll
        let mut base = ((ancho - 16.0 - 5.0 * ESP_HUECO) / 6.0).floor().clamp(32.0, 140.0);
        if compacto() {
            // Que la caja quepa también con el teléfono en horizontal
            base = base.min(((ui.ctx().content_rect().height() - 330.0) / 5.0).floor().max(44.0));
        }
        let tam = (base * self.zoom).floor().clamp(24.0, 200.0);
        let ancho_rejilla = 6.0 * tam + 5.0 * ESP_HUECO;
        match self.derecha {
            PestanaDer::Caja => {
                let nombres = self.sav.as_ref().map(|s| s.nombres_cajas.clone()).unwrap_or_default();
                ui.horizontal(|ui| {
                    if boton(ui, Glifo::Izquierda, "").on_hover_text(tx("Caja anterior", "Previous box")).clicked() {
                        self.caja = (self.caja + N_CAJAS - 1) % N_CAJAS;
                    }
                    egui::ComboBox::from_id_salt("caja")
                        .width((ancho.min(ancho_rejilla + 12.0) - 2.0 * 44.0 - 16.0).max(100.0))
                        .height(420.0)
                        .selected_text(nombres.get(self.caja).cloned().unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for (i, n) in nombres.iter().enumerate() {
                                let cuenta = self.sav.as_ref().map(|s| s.cajas[i].iter().filter(|h| h.pk.is_some()).count()).unwrap_or(0);
                                ui.selectable_value(&mut self.caja, i, format!("{n}   ({cuenta}/30)"));
                            }
                        });
                    if boton(ui, Glifo::Derecha, "").on_hover_text(tx("Caja siguiente", "Next box")).clicked() {
                        self.caja = (self.caja + 1) % N_CAJAS;
                    }
                });
                ui.add_space(4.0);
                let c = self.caja;
                let alto = 5.0 * tam + 4.0 * ESP_HUECO;
                let marco_px = 6.0;
                let (rect, _) = ui.allocate_exact_size(vec2(ancho_rejilla + 2.0 * marco_px, alto + 2.0 * marco_px), Sense::hover());
                // Fondo de la caja como en el juego
                let fondo = self.sav.as_ref().map(|s| s.fondo_caja(c)).unwrap_or(0);
                ui.painter().rect_filled(rect, CornerRadius::same(6), Color32::from_gray(60));
                if let Some(t) = textura_fondo(ui.ctx(), fondo as usize) {
                    ui.painter().image(t.id(), rect.shrink(2.0), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
                let interior = rect.shrink(marco_px);
                ui.scope_builder(egui::UiBuilder::new().max_rect(interior), |ui| {
                    // min_col_width: por defecto egui no deja columnas de menos de
                    // 40 px y con casillas pequeñas la rejilla se salía del fondo
                    egui::Grid::new(("caja", c)).spacing([ESP_HUECO, ESP_HUECO]).min_col_width(tam).min_row_height(tam).show(ui, |ui| {
                        for h in 0..HUECOS_CAJA {
                            self.hueco(ui, Sel::Caja(c, h), tam, true, ahora);
                            if h % 6 == 5 {
                                ui.end_row();
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tx("Huevos aleatorios...", "Random eggs...")).on_hover_text(tx("Llena los huecos vacíos de esta caja con huevos a punto de abrirse", "Fills this box's empty slots with eggs about to hatch")).clicked() {
                        self.abrir_huevos();
                    }
                    self.casilla_ocultar(ui);
                });
            }
            PestanaDer::Equipo => {
                self.casilla_ocultar(ui);
                ui.add_space(4.0);
                let t = (tam * if compacto() { 1.9 } else { 1.2 }).clamp(40.0, 160.0);
                ui.horizontal(|ui| {
                    ui.add_space(((ancho_rejilla - (2.0 * t + ESP_HUECO)) / 2.0).max(0.0));
                    egui::Grid::new("equipo").spacing([ESP_HUECO, ESP_HUECO]).min_col_width(t).min_row_height(t).show(ui, |ui| {
                        for i in 0..6 {
                            self.hueco(ui, Sel::Equipo(i), t, false, ahora);
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                });
            }
            PestanaDer::Sav => {
                self.pestana_sav(ui, (ancho - 16.0).max(200.0));
                return;
            }
        }
    }

    /// Ventana "Nuevo Pokémon": especie y nivel; se carga en el editor o se
    /// crea directamente en un hueco.
    fn ventana_nuevo(&mut self, ctx: &egui::Context, ahora: f64) {
        let mut abierto = self.ver_nuevo;
        let mut cerrar = false;
        egui::Window::new(tx("Nuevo Pokémon", "New Pokémon")).open(&mut abierto).collapsible(false).resizable(false).default_pos([420.0, 160.0]).max_width(ancho_max(ctx)).show(ctx, |ui| {
            let n = self.datos.n(self.idioma);
            let total = self.datos.num_especies();
            fila(ui, |ui| {
                ui.label(RichText::new(tx("Especie", "Species")).color(TEXTO_SUAVE()));
                combo_busqueda(ui, "nueva_especie", &mut self.nueva_especie, &n.especies, 200.0, &|i| i > 0 && i < total && !n.especies[i].is_empty());
                ui.label(RichText::new(tx("Nivel", "Level")).color(TEXTO_SUAVE()));
                ui.add(egui::DragValue::new(&mut self.nuevo_nivel).clamp_existing_to_range(false).range(1..=100));
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(s) = self.nuevo_destino {
                    let t = tf!("Crear en {}", "Create in {}", self.nombre_hueco(s));
                    if ui.add(egui::Button::new(RichText::new(t).strong()).fill(ACENTO_SUAVE())).clicked() {
                        self.nuevo_en_editor(ahora);
                        self.colocar(s, ahora);
                        cerrar = true;
                    }
                }
                if ui.button(tx("Cargar en el editor", "Load into the editor")).on_hover_text(tx("Luego: clic derecho en un hueco › Colocar", "Then: right-click a slot › Place")).clicked() {
                    self.nuevo_en_editor(ahora);
                    cerrar = true;
                }
                if ui.button(tx("Crear en el primer hueco libre", "Create in the first free slot")).clicked() {
                    match self.primer_hueco_libre() {
                        Some(s) => {
                            self.nuevo_en_editor(ahora);
                            self.colocar(s, ahora);
                            cerrar = true;
                        }
                        None => self.avisar(tx("No queda ningún hueco libre.", "There are no free slots left."), true, ahora),
                    }
                }
            });
        });
        self.ver_nuevo = abierto && !cerrar;
    }

    fn casilla_ocultar(&mut self, ui: &mut egui::Ui) {
        // Solo si hay algún huevo a la vista
        let Some(sav) = &self.sav else { return };
        let huecos = if self.derecha == PestanaDer::Equipo { &sav.equipo } else { &sav.cajas[self.caja] };
        if !huecos.iter().any(|h| h.pk.as_ref().is_some_and(|p| p.es_huevo())) {
            return;
        }
        let mut v = huevos_ocultos();
        if ui.checkbox(&mut v, tx("Ocultar qué hay en los huevos", "Hide what's in the eggs")).changed() {
            OCULTAR_HUEVOS.store(v, Ordering::Relaxed);
            guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
        }
    }

    fn abrir_huevos(&mut self) {
        self.derecha = PestanaDer::Caja;
        self.cuantos_huevos = HUECOS_CAJA;
        self.ver_huevos = true;
    }

    /// Ventana "Huevos aleatorios": llena huecos vacíos de la caja que se ve.
    fn ventana_huevos(&mut self, ctx: &egui::Context, ahora: f64) {
        let Some(sav) = &self.sav else {
            self.ver_huevos = false;
            return;
        };
        let c = self.caja;
        let nombre = sav.nombres_cajas[c].clone();
        let libres: Vec<usize> = (0..HUECOS_CAJA).filter(|&h| sav.cajas[c][h].pk.is_none()).collect();
        let abiertas = sav.cajas_abiertas();
        let mut abierto = true;
        let mut crear = false;
        egui::Window::new(tx("Huevos aleatorios", "Random eggs")).open(&mut abierto).collapsible(false).resizable(false).default_pos([420.0, 160.0]).max_width(ancho_max(ctx)).show(ctx, |ui| {
            ui.set_max_width(400.0);
            let op = &mut self.op_huevos;
            ui.label(tf!("{nombre}: {} huecos vacíos. Los Pokémon que ya hay no se tocan.", "{nombre}: {} empty slots. The Pokémon already there are left alone.", libres.len()));
            if c >= abiertas {
                ui.label(RichText::new(tf!("Tu partida solo tiene abiertas {abiertas} cajas: en el juego no verás esta hasta que se abra.", "Your save only has {abiertas} boxes open: you won't see this one in the game until it opens.")).color(ERROR()));
            }
            ui.add_space(6.0);
            egui::Grid::new("op_huevos").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(tx("Cuántos", "How many"));
                let mut n = self.cuantos_huevos.min(libres.len());
                if ui.add_enabled(!libres.is_empty(), egui::Slider::new(&mut n, 1..=libres.len().max(1))).changed() {
                    self.cuantos_huevos = n;
                }
                ui.end_row();
                ui.label(tx("Probabilidad de shiny", "Shiny chance"));
                ui.add(egui::Slider::new(&mut op.shiny, 0..=100).suffix(" %"));
                ui.end_row();
                ui.label(tx("IV perfectos (mínimo)", "Perfect IVs (minimum)"));
                ui.add(egui::Slider::new(&mut op.iv_perfectos, 0..=6));
                ui.end_row();
            });
            ui.add_space(4.0);
            ui.checkbox(&mut op.movs_huevo, tx("Con movimientos huevo", "With egg moves"));
            ui.checkbox(&mut op.habilidad_oculta, tx("Pueden tener su habilidad oculta (1 de cada 5)", "May have their hidden ability (1 in 5)"));
            ui.checkbox(&mut op.legendarios, tx("Pueden salir legendarios, ultraentes y paradojas", "Legendaries, Ultra Beasts and Paradox Pokémon can appear"));
            let mut oc = huevos_ocultos();
            if ui.checkbox(&mut oc, tx("Ocultar qué hay en los huevos", "Hide what's in the eggs")).changed() {
                OCULTAR_HUEVOS.store(oc, Ordering::Relaxed);
                guardar_config(self.claro, self.idioma, self.zoom, self.motor_gpu);
            }
            ui.add_space(4.0);
            ui.label(RichText::new(tx("Salen primeras etapas, a nivel 1. Para abrirlos, pásalos al equipo en el juego y camina un poco.", "You get first stages at level 1. To hatch them, move them to your party in the game and walk a little.")).small().color(TEXTO_SUAVE()));
            ui.add_space(6.0);
            let t = tf!("Crear {} huevos", "Create {} eggs", self.cuantos_huevos.min(libres.len()));
            crear = ui.add_enabled(!libres.is_empty(), egui::Button::new(RichText::new(t).strong()).fill(ACENTO_SUAVE())).clicked();
        });
        if crear {
            let n = self.cuantos_huevos.min(libres.len());
            if let Some(sav) = self.sav.as_mut() {
                let huevos = boundless::huevos::crear(self.datos, self.idioma, &sav.entrenador, &self.op_huevos, n);
                for (&h, p) in libres.iter().zip(huevos) {
                    sav.cajas[c][h].pk = Some(p);
                }
            }
            self.avisar(tf!("{n} huevos en {nombre}. Recuerda guardar la partida. (Ctrl+Z los quita)", "{n} eggs in {nombre}. Remember to save the file. (Ctrl+Z removes them)"), false, ahora);
        }
        self.ver_huevos = abierto && !crear;
    }

    fn pestana_sav(&mut self, ui: &mut egui::Ui, ancho: f32) {
        let Some(s) = &self.sav else { return };
        let e = s.entrenador.clone();
        let base = s.base;
        let contador = s.contador;
        let avisos = s.avisos.len();
        let total_cajas = s.n_pokemon_cajas();
        marco(ui, |ui| {
            ui.set_width(ancho - 10.0);
            titulo_seccion(ui, tx("Partida", "Save file"));
            egui::Grid::new("sav_info").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                for (k, v) in [
                    (tx("Entrenador:", "Trainer:"), e.nombre.clone()),
                    (tx("ID / ID secreto:", "ID / Secret ID:"), format!("{:05} / {:05}", e.tid, e.sid)),
                    (tx("Pokémon en cajas:", "Pokémon in boxes:"), total_cajas.to_string()),
                    (tx("Copia leída:", "Copy read:"), if base == 0 { tx("principal", "main").into() } else { tx("de seguridad (0xC5000)", "backup (0xC5000)").to_string() }),
                    (tx("Veces guardada:", "Times saved:"), contador.to_string()),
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
            if ui.add(egui::Button::new(tx("Mochila", "Bag")).min_size(vec2(bw, 40.0))).clicked() {
                self.ver_mochila = true;
            }
            let t = if avisos == 0 { tx("Sumas de comprobación: OK", "Checksums: OK").to_string() } else { tf!("Avisos ({avisos})", "Warnings ({avisos})") };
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
        let pk = self.editor.clone();
        let tipos: Vec<u8> = pk
            .as_ref()
            .and_then(|p| self.datos.personal(p.especie(), p.forma()))
            .map(|p| if p.t[0] == p.t[1] { vec![p.t[0]] } else { vec![p.t[0], p.t[1]] })
            .unwrap_or_default();
        let alto_tipos = if tipos.is_empty() { 0.0 } else { 30.0 };
        let (rect, _) = ui.allocate_exact_size(vec2(110.0, 84.0 + alto_tipos), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(8), PANEL());
        ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, BORDE()), egui::StrokeKind::Inside);
        if let Some(pk) = &pk {
            let zona_icono = egui::Rect::from_min_size(rect.min, vec2(110.0, 84.0));
            if let Some(tex) = self.iconos.textura(ui.ctx(), self.datos, pk.especie(), pk.forma()) {
                let r = egui::Rect::from_center_size(zona_icono.center() + vec2(0.0, 2.0), Vec2::splat(80.0));
                ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
            if pk.es_shiny() {
                estrella(ui.painter(), rect.left_top() + vec2(12.0, 12.0), 6.0, ORO());
            }
            // Tipos debajo del icono, centrados
            if !tipos.is_empty() {
                let n = self.datos.n(self.idioma);
                let ancho_t = tipos.len() as f32 * 48.0 + (tipos.len() as f32 - 1.0) * 4.0;
                let zona = egui::Rect::from_min_size(egui::pos2(rect.center().x - ancho_t / 2.0, rect.min.y + 84.0), vec2(ancho_t, 24.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(zona), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.horizontal(|ui| {
                        for &t in &tipos {
                            insignia_tipo_tam(ui, &Datos::nombre(&n.tipos, t as usize), t, 1.5);
                        }
                    });
                });
            }
        }
        ui.add_space(4.0);
        for (p, t) in pestanas_editor() {
            let activo = self.pestana == p;
            let (r, resp) = ui.allocate_exact_size(vec2(110.0, 42.0), Sense::click());
            let fondo = if activo { TARJETA_HOVER() } else if resp.hovered() { TARJETA() } else { PANEL() };
            ui.painter().rect_filled(r, CornerRadius::same(4), fondo);
            ui.painter().rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, BORDE()), egui::StrokeKind::Inside);
            if activo {
                ui.painter().rect_filled(egui::Rect::from_min_size(r.min, vec2(4.0, r.height())), CornerRadius::same(2), ACENTO());
            }
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, t, egui::FontId::proportional(14.0), if activo { TEXTO() } else { TEXTO_SUAVE() });
            if resp.clicked() {
                self.pestana = p;
            }
        }
    }

    /// Las pestañas del editor en el teléfono: dos filas de tres.
    fn pestanas_compactas(&mut self, ui: &mut egui::Ui) {
        let esp = 6.0;
        let ancho = ((ui.available_width() - 2.0 * esp) / 3.0).floor();
        egui::Grid::new("pestanas_movil").spacing([esp, esp]).min_col_width(ancho).show(ui, |ui| {
            for (k, (p, t)) in pestanas_editor().into_iter().enumerate() {
                if ui.add_sized([ancho, 34.0], egui::Button::new(t).selected(self.pestana == p)).clicked() {
                    self.pestana = p;
                }
                if k == 2 {
                    ui.end_row();
                }
            }
        });
    }

    fn cabecera(&mut self, ui: &mut egui::Ui, pk: &Pk5, ahora: f64) {
        let d = self.datos;
        let n = d.n(self.idioma);
        ui.horizontal(|ui| {
            if compacto() {
                if let Some(tex) = self.iconos.textura(ui.ctx(), d, pk.especie(), pk.forma()) {
                    ui.image((tex.id(), vec2(48.0, 48.0)));
                }
            }
            ui.label(RichText::new(pk.mote()).size(24.0).strong());
            match pk.sexo() {
                0 => {
                    glifo(ui, Glifo::Macho, 18.0, AZUL_MACHO());
                }
                1 => {
                    glifo(ui, Glifo::Hembra, 18.0, ROSA_HEMBRA());
                }
                _ => {}
            }
            if pk.es_shiny() {
                glifo(ui, Glifo::Estrella, 16.0, ORO());
            }
        });
        let nac = d.nacional.get(pk.especie() as usize).copied().unwrap_or(0);
        let num = if nac > 0 { tf!("Nº {nac:03}", "No. {nac:03}") } else { format!("#{}", pk.especie()) };
        ui.label(RichText::new(tf!("{}   ·   {}   ·   Nivel {}", "{}   ·   {}   ·   Level {}", Datos::nombre(&n.especies, pk.especie() as usize), num, pk.nivel(d))).size(15.0).color(TEXTO_SUAVE()));
        ui.add_space(2.0);
        let origen = match self.editor_origen {
            Some(s) => tf!("Copia de {}", "Copy of {}", self.nombre_hueco(s)),
            None => tx("Pokémon nuevo (aún no está en ningún hueco)", "New Pokémon (not in any slot yet)").into(),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(origen).small().color(TEXTO_SUAVE()));
            if self.editor_con_cambios() {
                ui.label(RichText::new(tx("· Cambios sin colocar", "· Changes not placed")).small().strong().color(AVISO()));
            }
        });
        ui.horizontal_wrapped(|ui| {
            if let Some(s) = self.editor_origen {
                let t = tf!("Colocar en {}", "Place in {}", self.nombre_hueco(s));
                if boton(ui, Glifo::Guardar, &t).on_hover_text(tx("Escribe la copia del editor en su hueco", "Writes the editor's copy to its slot")).clicked() {
                    self.colocar(s, ahora);
                }
            }
            let hay_base = self.editor_base.is_some();
            ui.add_enabled_ui(self.editor_con_cambios() && hay_base, |ui| {
                if boton(ui, Glifo::Deshacer, tx("Descartar cambios", "Discard changes")).on_hover_text(tx("Vuelve a la copia tal como se cargó", "Goes back to the copy as it was loaded")).clicked() {
                    self.editor = self.editor_base.clone();
                }
            });
        });
    }

    fn panel_editor(&mut self, ui: &mut egui::Ui, ahora: f64) {
        let Some(orig) = self.editor.clone() else {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(tx("El editor está vacío", "The editor is empty")).heading());
                ui.label(
                    RichText::new(texto_plataforma(tx("Haz clic derecho en un Pokémon de la derecha › Ver para editar una copia, o crea uno nuevo en Herramientas › Nuevo Pokémon.", "Right-click a Pokémon on the right › View to edit a copy, or create a new one in Tools › New Pokémon.")))
                        .color(TEXTO_SUAVE()),
                );
            });
            return;
        };
        // Con poca altura (teléfono en horizontal) se desplaza todo junto
        if compacto() && baja(ui.ctx()) {
            egui::ScrollArea::vertical().id_salt("editor_bajo").auto_shrink([false, false]).show(ui, |ui| self.ficha_editor(ui, orig, ahora));
        } else {
            self.ficha_editor(ui, orig, ahora);
        }
    }

    fn ficha_editor(&mut self, ui: &mut egui::Ui, orig: Pk5, ahora: f64) {
        self.cabecera(ui, &orig, ahora);
        if compacto() {
            ui.add_space(4.0);
            self.pestanas_compactas(ui);
        }
        ui.separator();
        let mut pk = orig.clone();
        let datos = self.datos;
        let idioma = self.idioma;
        let movs_nuevos_ok = self.movs_ofrecidos();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(4.0);
            match self.pestana {
                Pestana::Inicio => editor::inicio(ui, datos, idioma, &mut pk),
                Pestana::Encuentro => editor::encuentro(ui, datos, idioma, &mut pk),
                Pestana::Estadisticas => editor::estadisticas(ui, datos, idioma, &mut pk),
                Pestana::Movimientos => editor::movimientos(ui, datos, idioma, &mut pk, &movs_nuevos_ok),
                Pestana::Cosmetica => editor::cosmetica(ui, datos, idioma, &mut pk),
                Pestana::EoVarios => editor::eo_varios(ui, datos, idioma, &mut pk),
            }
        });
        if pk != orig {
            self.editor = Some(pk);
        }
    }

    fn bienvenida(&mut self, ui: &mut egui::Ui, ahora: f64) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.15);
            // Logo de OryzaLab
            let id = egui::Id::unique("logo_oryzalab");
            let tex = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
                let img = egui::ColorImage::from_rgba_unmultiplied([128, 128], include_bytes!("../assets/icono_128.rgba"));
                let t = ui.ctx().load_texture("logo", img, egui::TextureOptions::LINEAR);
                ui.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
                t
            });
            ui.image((tex.id(), vec2(128.0, 128.0)));
            ui.add_space(8.0);
            ui.label(RichText::new("OryzaLab").size(30.0).strong());
            ui.label(RichText::new(tx("Editor de partidas de Pokémon Boundless Black 2", "Save editor for Pokémon Boundless Black 2")).heading());
            ui.label(RichText::new(tf!("Versión {}", "Version {}", crate::actualizar::VERSION)).small().color(TEXTO_SUAVE()));
            ui.add_space(6.0);
            ui.label(RichText::new(texto_plataforma(tx("Abre tu .sav o arrástralo a esta ventana. El archivo no se toca hasta que guardes.", "Open your .sav or drag it onto this window. The file isn't touched until you save."))).color(TEXTO_SUAVE()));
            ui.add_space(16.0);
            if boton(ui, Glifo::Abrir, tx("Abrir partida...", "Open save file...")).clicked() {
                self.dialogo_abrir(ahora);
            }
        });
    }

    // ------------------------------------------------------------------
    // Barra superior propia (sin el marco de Windows)
    // ------------------------------------------------------------------
    fn barra_titulo(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let maximizada = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        egui::Panel::top("titulo")
            .exact_size(42.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(BARRA()).inner_margin(egui::Margin { left: 10, right: 0, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                let barra = ui.max_rect();
                // El fondo de la barra sirve para mover la ventana (y doble clic: maximizar)
                // (los botones solo reciben clics, así que egui le da el arrastre al
                // fondo aunque se pulse un botón: se comprueba al final si el ratón
                // estaba sobre alguno)
                let ancho_pestana = if compacto() { ((barra.width() - 104.0) / 3.0).clamp(70.0, 118.0) } else { 118.0 };
                let fondo = ui.interact(barra, egui::Id::unique("arrastrar_ventana"), Sense::click_and_drag());
                let mut sobre_boton = false;
                ui.horizontal_centered(|ui| {
                    // Logo
                    let id = egui::Id::unique("logo_barra");
                    let tex = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
                        let img = egui::ColorImage::from_rgba_unmultiplied([64, 64], crate::ICONO_64);
                        let t = ctx.load_texture("logo_barra", img, egui::TextureOptions::LINEAR);
                        ctx.data_mut(|d| d.insert_temp(id, t.clone()));
                        t
                    });
                    if !compacto() {
                        ui.add_space(4.0);
                        ui.image((tex.id(), vec2(24.0, 24.0))).on_hover_text("OryzaLab");
                        ui.add_space(10.0);
                    }
                    // Pestañas como las de un navegador: la abierta tiene el color del
                    // contenido y baja hasta el borde, así queda unida a él
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (s, t) in [(Seccion::Editor, "Editor"), (Seccion::Randomizer, "Randomizer"), (Seccion::Ayuda, tx("Ayuda", "Help"))] {
                        let activa = self.seccion == s;
                        let (r, resp) = ui.allocate_exact_size(vec2(ancho_pestana, barra.height()), Sense::click());
                        sobre_boton |= resp.hovered();
                        let forma = egui::Rect::from_min_max(egui::pos2(r.left(), barra.top() + 7.0), egui::pos2(r.right(), barra.bottom()));
                        let p = ui.painter();
                        if activa {
                            p.rect_filled(forma, CornerRadius { nw: 9, ne: 9, sw: 0, se: 0 }, FONDO());
                            // Esquinas curvas hacia fuera en la base (como en los navegadores)
                            let rad = 8.0;
                            for (x, signo) in [(forma.left(), -1.0f32), (forma.right(), 1.0)] {
                                let esquina = egui::Rect::from_min_size(egui::pos2(if signo < 0.0 { x - rad } else { x }, forma.bottom() - rad), vec2(rad, rad));
                                p.rect_filled(esquina, CornerRadius::ZERO, FONDO());
                                let centro = egui::pos2(x + signo * rad, forma.bottom() - rad);
                                p.circle_filled(centro, rad, BARRA());
                            }
                        } else if resp.hovered() {
                            p.rect_filled(forma.shrink2(vec2(2.0, 0.0)).with_max_y(forma.bottom() - 5.0), CornerRadius::same(7), TARJETA_HOVER().gamma_multiply(0.6));
                        }
                        p.text(
                            forma.center() - vec2(0.0, if activa { 0.0 } else { 2.0 }),
                            egui::Align2::CENTER_CENTER,
                            t,
                            egui::FontId::proportional(14.0),
                            if activa { TEXTO() } else { TEXTO_SUAVE() },
                        );
                        if resp.clicked() {
                            self.seccion = s;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let mut boton_ventana = |ui: &mut egui::Ui, g: Glifo, rojo: bool, ayuda: &str| -> bool {
                            let (r, resp) = ui.allocate_exact_size(vec2(46.0, 42.0), Sense::click());
                            sobre_boton |= resp.hovered();
                            let resp = resp.on_hover_text(ayuda);
                            if resp.hovered() {
                                let c = if rojo { Color32::from_rgb(196, 43, 28) } else { TARJETA_HOVER() };
                                ui.painter().rect_filled(r, CornerRadius::ZERO, c);
                            }
                            let col = if rojo && resp.hovered() { Color32::WHITE } else { GLIFO() };
                            pintar_glifo(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(14.0, 14.0)), g, col);
                            resp.clicked()
                        };
                        let ventana = !movil();
                        if ventana && boton_ventana(ui, Glifo::Cerrar, true, tx("Cerrar", "Close")) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if ventana && boton_ventana(ui, if maximizada { Glifo::Restaurar } else { Glifo::Maximizar }, false, if maximizada { tx("Restaurar", "Restore") } else { tx("Maximizar", "Maximize") }) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximizada));
                        }
                        if ventana && boton_ventana(ui, Glifo::Minimizar, false, tx("Minimizar", "Minimize")) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        if ventana {
                            ui.add_space(8.0);
                            let (r, _) = ui.allocate_exact_size(vec2(1.0, 22.0), Sense::hover());
                            ui.painter().rect_filled(r, CornerRadius::ZERO, BORDE());
                            ui.add_space(6.0);
                        }
                        let g = if self.claro { Glifo::Luna } else { Glifo::Sol };
                        let ayuda = if self.claro { tx("Cambiar a modo oscuro", "Switch to dark mode") } else { tx("Cambiar a modo claro", "Switch to light mode") };
                        if boton_ventana(ui, g, false, ayuda) {
                            let claro = !self.claro;
                            self.cambiar_tema(&ctx, claro);
                        }
                        // Idioma de toda la app (globo terráqueo)
                        let (r, resp) = ui.allocate_exact_size(vec2(46.0, 42.0), Sense::click());
                        sobre_boton |= resp.hovered();
                        if resp.hovered() {
                            ui.painter().rect_filled(r, CornerRadius::ZERO, TARJETA_HOVER());
                        }
                        pintar_glifo(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(14.0, 14.0)), Glifo::Planeta, GLIFO());
                        let resp = resp.on_hover_text(tx("Idioma / Language", "Language / Idioma"));
                        egui::Popup::menu(&resp).show(|ui| {
                            if ui.radio(self.idioma == Idioma::Es, "Español").clicked() {
                                self.cambiar_idioma(Idioma::Es);
                                ui.close();
                            }
                            if ui.radio(self.idioma == Idioma::En, "English").clicked() {
                                self.cambiar_idioma(Idioma::En);
                                ui.close();
                            }
                        });
                    });
                });
                if !sobre_boton && !movil() {
                    if fondo.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if fondo.double_clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximizada));
                    }
                }
            });
    }

    /// Sin marco de Windows, los bordes de la ventana se redimensionan a mano.
    fn bordes_redimension(&mut self, ctx: &egui::Context) {
        if movil() || ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            return;
        }
        let r = ctx.content_rect();
        let Some(p) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        let m = 5.0;
        let (izq, der, arr, aba) = (p.x - r.left() < m, r.right() - p.x < m, p.y - r.top() < m, r.bottom() - p.y < m);
        use egui::viewport::ResizeDirection as D;
        let dir = match (izq, der, arr, aba) {
            (true, _, true, _) => Some(D::NorthWest),
            (_, true, true, _) => Some(D::NorthEast),
            (true, _, _, true) => Some(D::SouthWest),
            (_, true, _, true) => Some(D::SouthEast),
            (true, ..) => Some(D::West),
            (_, true, ..) => Some(D::East),
            (_, _, true, _) => Some(D::North),
            (_, _, _, true) => Some(D::South),
            _ => None,
        };
        if let Some(d) = dir {
            let icono = match d {
                D::North | D::South => egui::CursorIcon::ResizeVertical,
                D::East | D::West => egui::CursorIcon::ResizeHorizontal,
                D::NorthWest | D::SouthEast => egui::CursorIcon::ResizeNwSe,
                D::NorthEast | D::SouthWest => egui::CursorIcon::ResizeNeSw,
            };
            ctx.set_cursor_icon(icono);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
            }
        }
    }

    fn pagina_randomizer(&mut self, ui: &mut egui::Ui) {
        if movil() {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.random.ui(ui, self.datos, &mut self.iconos));
        } else {
            self.random.ui(ui, self.datos, &mut self.iconos);
        }
    }

    fn pagina_ayuda(&mut self, ui: &mut egui::Ui) {
        let seccion = |ui: &mut egui::Ui, titulo: &str, archivo: &str, lineas: &[&str]| {
            marco(ui, |ui| {
                ui.set_width(ui.available_width());
                fila(ui, |ui| {
                    ui.label(RichText::new(titulo).size(18.0).strong());
                    egui::Frame::new().fill(ACENTO_SUAVE()).corner_radius(CornerRadius::same(6)).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                        ui.label(RichText::new(archivo).monospace().color(TEXTO()));
                    });
                });
                ui.add_space(4.0);
                for l in lineas {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("•").color(ACENTO()));
                        ui.label(texto_plataforma(l));
                    });
                }
            });
            ui.add_space(12.0);
        };
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(RichText::new(tx("Ayuda", "Help")).size(26.0).strong());
            ui.label(RichText::new(tf!("OryzaLab {} · cómo funciona", "OryzaLab {} · how it works", crate::actualizar::VERSION)).color(TEXTO_SUAVE()));
            ui.add_space(14.0);
            seccion(ui, "Editor", tx("partida .sav", ".sav save file"), &[
                tx("Abre tu partida en Archivo › Abrir, o arrastra el archivo .sav a la ventana. El archivo no se toca hasta que guardes.", "Open your save in File › Open, or drag the .sav file onto the window. The file isn't touched until you save."),
                tx("A la derecha están el Equipo, las 40 cajas y la pestaña SAV (con la Mochila).", "On the right are the Party, the 40 boxes and the SAV tab (with the Bag)."),
                tx("Clic en un hueco: lo selecciona. Clic derecho › Ver: carga una copia del Pokémon en el editor de la izquierda.", "Click a slot: selects it. Right-click › View: loads a copy of the Pokémon into the editor on the left."),
                tx("Lo que cambies en el editor no se aplica hasta que hagas clic derecho en un hueco › Colocar (o pulses «Colocar en …»).", "What you change in the editor isn't applied until you right-click a slot › Place (or press “Place in …”)."),
                tx("Arrastra un Pokémon para moverlo o intercambiarlo. Clic derecho › Borrar lo quita.", "Drag a Pokémon to move or swap it. Right-click › Delete removes it."),
                tx("Herramientas › Nuevo Pokémon crea uno; Herramientas › Showdown importa y exporta sets.", "Tools › New Pokémon creates one; Tools › Showdown imports and exports sets."),
                tx("Herramientas › Huevos aleatorios (o el botón bajo la caja) llena los huecos vacíos de la caja con huevos a punto de abrirse.", "Tools › Random eggs (or the button under the box) fills the box's empty slots with eggs about to hatch."),
                tx("Guarda con Archivo › Guardar como (un .sav nuevo) o Guardar (sobrescribe y deja una copia .bak).", "Save with File › Save as (a new .sav) or Save (overwrites and keeps a .bak copy)."),
                tx("Pon el .sav guardado junto a la ROM con el mismo nombre que ella, con el juego cerrado.", "Put the saved .sav next to the ROM with the same name as the ROM, with the game closed."),
            ]);
            seccion(ui, "Randomizer", "ROM .nds", &[
                tx("Abre (o arrastra) una ROM de Pokémon Negro 2 o Boundless Black 2, en español o en inglés. Los datos se leen del propio juego.", "Open (or drag in) a Pokémon Black 2 or Boundless Black 2 ROM, in Spanish or English. Data is read from the game itself."),
                tx("Elige las opciones por pestañas (Pokémon, Iniciales y estáticos, Movimientos, MT/MO y tutores, Entrenadores, Salvajes, Objetos y Dificultad) y pulsa Aleatorizar y guardar.", "Pick options in the tabs (Pokémon, Starters & statics, Moves, TMs/HMs & tutors, Trainers, Wild Pokémon, Items and Difficulty) and press Randomize and save."),
                tx("Dificultad Normal o Difícil (preajustadas) o Personalizada: suma de estadísticas base y potencia máxima de los ataques en cada tramo de medallas.", "Normal or Hard difficulty (presets) or Custom: base stat total and max move power for each badge stage."),
                tx("«Añadir más movimientos (experimental)», en la pestaña Movimientos, mete en Boundless movimientos de generaciones posteriores; puede dar errores en el juego.", "\"Add more moves (experimental)\", in the Moves tab, adds moves from later generations to Boundless; it may cause errors in the game."),
                tx("Si desmarcas «Ocultos» en los iniciales, verás antes qué tres Pokémon te tocarán con esa semilla.", "If you untick \"Hidden\" for the starters, you'll see beforehand which three Pokémon you'll get with that seed."),
                tx("Se crea una ROM nueva y un .txt con los cambios; la ROM original nunca se modifica. Usa una partida nueva.", "A new ROM and a .txt with the changes are created; the original ROM is never modified. Start a new game."),
            ]);
            if !movil() {
            seccion(ui, tx("Atajos", "Shortcuts"), tx("teclado", "keyboard"), &[
                tx("Ctrl+O: abrir · Ctrl+S: guardar como", "Ctrl+O: open · Ctrl+S: save as"),
                tx("Ctrl+Z: deshacer · Ctrl+Y (o Ctrl+Mayús+Z): rehacer", "Ctrl+Z: undo · Ctrl+Y (or Ctrl+Shift+Z): redo"),
                tx("Lupa (− / +) en la parte derecha: tamaño de las casillas. La línea entre el editor y las cajas se puede arrastrar.", "Magnifier (− / +) on the right: slot size. The line between the editor and the boxes can be dragged."),
            ]);
            }
            seccion(ui, tx("Consejos", "Tips"), tx("seguridad", "safety"), &[
                tx("Haz una copia de tu partida antes de editarla.", "Make a backup of your save before editing it."),
                tx("OryzaLab recalcula las sumas de comprobación y el resumen SHA-256 que exige Boundless; otros editores no lo hacen y el juego da la partida por borrada.", "OryzaLab recalculates the checksums and the SHA-256 digest Boundless requires; other editors don't, and the game then treats the save as deleted."),
                tx("No hay comprobaciones de legalidad: es una herramienta para probar.", "There are no legality checks: it's a testing tool."),
                tx("El globo terráqueo de la barra superior cambia el idioma de toda la aplicación (español o inglés).", "The globe in the top bar switches the whole app's language (Spanish or English)."),
                tx("Al abrirse, OryzaLab mira si hay una versión nueva y te pregunta si quieres actualizar (Opciones › Buscar actualizaciones).", "When it opens, OryzaLab checks for a new version and asks if you want to update (Options › Check for updates)."),
            ]);
        });
    }

    /// Aviso al cerrar con cambios sin guardar (como el de tu ejemplo).
    fn modal_salir(&mut self, ctx: &egui::Context, ahora: f64) {
        let sin_colocar = self.editor_con_cambios();
        let sin_guardar = self.sav.as_ref().map(|s| s.hay_cambios()).unwrap_or(false);
        let frame = egui::Frame::new()
            .fill(PANEL())
            .stroke(Stroke::new(1.0, BORDE()))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(22));
        let mut accion = 0; // 1 guardar, 2 no guardar, 3 cancelar
        egui::Modal::new(egui::Id::unique("modal_salir")).frame(frame).show(ctx, |ui| {
            ui.set_width(470.0_f32.min(ancho_max(ctx) - if movil() { 64.0 } else { 24.0 }));
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                // Triángulo de aviso dibujado
                let c = r.center();
                let pts = vec![c + vec2(0.0, -18.0), c + vec2(20.0, 16.0), c + vec2(-20.0, 16.0)];
                ui.painter().add(egui::Shape::closed_line(pts, Stroke::new(2.5, TEXTO())));
                ui.painter().line_segment([c + vec2(0.0, -6.0), c + vec2(0.0, 5.0)], Stroke::new(2.5, TEXTO()));
                ui.painter().circle_filled(c + vec2(0.0, 10.5), 1.8, TEXTO());
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(tx("¿Quieres guardar los cambios de la partida antes de cerrar?", "Do you want to save the changes to the save file before closing?")).strong().size(16.0));
                    ui.add_space(4.0);
                    let mut t = String::from(tx("Los cambios se perderán si no se guardan.", "The changes will be lost if they aren't saved."));
                    if sin_colocar {
                        t.push_str(tx(" Además, el Pokémon del editor tiene cambios que no se han colocado en ningún hueco.", " Also, the editor's Pokémon has changes that haven't been placed in any slot."));
                    }
                    if !sin_guardar && sin_colocar {
                        t = tx("El Pokémon del editor tiene cambios que no se han colocado en ningún hueco; si sales, se perderán.", "The editor's Pokémon has changes that haven't been placed in any slot; if you exit, they'll be lost.").into();
                    }
                    ui.label(RichText::new(t).color(TEXTO_SUAVE()));
                });
            });
            ui.add_space(18.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(tx("Cancelar", "Cancel")).min_size(vec2(110.0, 34.0))).clicked() {
                    accion = 3;
                }
                if ui.add(egui::Button::new(tx("No guardar", "Don't save")).min_size(vec2(110.0, 34.0))).clicked() {
                    accion = 2;
                }
                if sin_guardar {
                    let b = egui::Button::new(RichText::new(tx("Guardar", "Save")).strong().color(Color32::WHITE)).fill(ACENTO()).min_size(vec2(110.0, 34.0));
                    if ui.add(b).on_hover_text(tx("Guarda en el archivo abierto (antes crea una copia .bak)", "Saves to the open file (makes a .bak copy first)")).clicked() {
                        accion = 1;
                    }
                }
            });
        });
        match accion {
            1 => {
                self.pedir_salir = false;
                self.salir_al_guardar = self.ruta.is_none();
                let ok = match self.ruta.clone() {
                    Some(r) => self.guardar_en(r, ahora),
                    None => self.dialogo_guardar_como(ahora),
                };
                if ok {
                    self.salir_ya = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            2 => {
                self.salir_ya = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            3 => self.pedir_salir = false,
            _ => {}
        }
    }

    /// Resultado de la búsqueda de versión nueva y ventana de aviso.
    fn ventana_actualizacion(&mut self, ctx: &egui::Context, ahora: f64) {
        if let Some(rx) = &self.busqueda {
            match rx.try_recv() {
                Ok(r) => {
                    self.busqueda = None;
                    match r {
                        Ok(Some(n)) => self.novedad = Some(n),
                        Ok(None) if self.busqueda_manual => {
                            self.avisar(tf!("Tienes la última versión (OryzaLab {}).", "You have the latest version (OryzaLab {}).", crate::actualizar::VERSION), false, ahora)
                        }
                        Err(e) if self.busqueda_manual => self.avisar(tf!("No se han podido buscar actualizaciones: {e}", "Could not check for updates: {e}"), true, ahora),
                        _ => {}
                    }
                    self.busqueda_manual = false;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(500)),
                Err(_) => self.busqueda = None,
            }
        }
        let Some(n) = self.novedad.clone() else { return };
        let mut accion = 0; // 1 actualizar, 2 ver novedades, 3 más tarde
        let frame = egui::Frame::new()
            .fill(PANEL())
            .stroke(Stroke::new(1.0, BORDE()))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(20));
        egui::Window::new(tx("Nueva versión", "New version"))
            .title_bar(false)
            .frame(frame)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.set_width(440.0_f32.min(ancho_max(ctx) - 24.0));
                ui.label(RichText::new(tf!("Hay una versión nueva de OryzaLab: {}", "There's a new version of OryzaLab: {}", n.version)).strong().size(17.0));
                ui.label(RichText::new(tf!("Tienes la {}. ¿Quieres actualizar?", "You have {}. Do you want to update?", crate::actualizar::VERSION)).color(TEXTO_SUAVE()));
                if !n.notas.trim().is_empty() {
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                        notas_markdown(ui, n.notas.trim());
                    });
                }
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(tx("Más tarde", "Later")).min_size(vec2(100.0, 32.0))).clicked() {
                        accion = 3;
                    }
                    if !n.pagina.is_empty() && ui.add(egui::Button::new(tx("Ver novedades", "What's new")).min_size(vec2(120.0, 32.0))).clicked() {
                        accion = 2;
                    }
                    if n.descarga.is_some() {
                        let b = egui::Button::new(RichText::new(if movil() { tx("Descargar", "Download") } else { tx("Actualizar ahora", "Update now") }).strong().color(Color32::WHITE)).fill(ACENTO()).min_size(vec2(140.0, 32.0));
                        if ui.add(b).clicked() {
                            accion = 1;
                        }
                    }
                });
            });
        match accion {
            // Android descarga e instala el APK por su cuenta
            #[cfg(target_os = "android")]
            1 => {
                ctx.open_url(egui::OpenUrl::new_tab(n.descarga.clone().unwrap_or(n.pagina)));
                self.novedad = None;
            }
            #[cfg(not(target_os = "android"))]
            1 => {
                if self.sav.as_ref().map(|s| s.hay_cambios()).unwrap_or(false) || self.editor_con_cambios() {
                    self.avisar(tx("Guarda la partida (y coloca el Pokémon del editor) antes de actualizar.", "Save the file (and place the editor's Pokémon) before updating."), true, ahora);
                    return;
                }
                let url = n.descarga.clone().unwrap_or_default();
                self.avisar(tx("Descargando la versión nueva...", "Downloading the new version..."), false, ahora);
                match crate::actualizar::instalar(&url, self.ruta.as_deref()) {
                    Ok(()) => {
                        self.salir_ya = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => self.avisar(tf!("No se ha podido actualizar: {e}", "Could not update: {e}"), true, ahora),
                }
            }
            2 => ctx.open_url(egui::OpenUrl::new_tab(n.pagina.clone())),
            3 => self.novedad = None,
            _ => {}
        }
    }

    fn ventanas(&mut self, ctx: &egui::Context, ahora: f64) {
        if self.ver_mochila {
            let mut abierto = true;
            let mut msg = None;
            egui::Window::new(tx("Mochila", "Bag"))
                .open(&mut abierto)
                .default_pos([150.0, 80.0])
                .default_size([640.0_f32.min(ancho_max(ctx)), if movil() { ctx.content_rect().height() - 70.0 } else { 560.0 }])
                .max_width(if compacto() { ancho_max(ctx) } else { f32::INFINITY })
                .collapsible(false)
                .show(ctx, |ui| {
                    let bajo = baja(ui.ctx());
                    let Some(sav) = self.sav.as_mut() else { return };
                    let mut dentro = |ui: &mut egui::Ui| mochila::mostrar(ui, sav, self.datos, self.idioma, &mut self.mochila, &mut msg);
                    if bajo {
                        egui::ScrollArea::vertical().id_salt("mochila_baja").show(ui, dentro);
                    } else {
                        dentro(ui);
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
            egui::Window::new(tx("Avisos de la partida", "Save file warnings")).open(&mut abierto).collapsible(false).default_width(480.0_f32.min(ancho_max(ctx))).show(ctx, |ui| {
                if avisos.is_empty() {
                    ui.label(tx("Todas las sumas de comprobación están bien y no hay Pokémon corruptos.", "All checksums are fine and there are no corrupt Pokémon."));
                }
                for a in &avisos {
                    ui.label(format!("- {a}"));
                }
            });
            self.ver_avisos = abierto;
        }
        if self.ver_nuevo {
            self.ventana_nuevo(ctx, ahora);
        }
        if self.ver_huevos {
            self.ventana_huevos(ctx, ahora);
        }
        self.ventana_actualizacion(ctx, ahora);
        if self.pedir_salir {
            self.modal_salir(ctx, ahora);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // En Android la ventana llega por debajo de las barras del sistema y del
        // teclado: se dibuja solo en la zona libre
        #[cfg(target_os = "android")]
        {
            let zona = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(zona), |ui| self.dibujar(ui));
            plataforma::android::salida(ui.ctx());
        }
        #[cfg(not(target_os = "android"))]
        self.dibujar(ui);
    }

    #[cfg(target_os = "android")]
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        plataforma::android::entrada(ctx, raw);
    }

    /// Color detrás de las barras de Android
    #[cfg(target_os = "android")]
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        BARRA().to_normalized_gamma_f32()
    }
}

impl App {
    /// Dibuja toda la ventana (lo usan los dos motores: CPU y OpenGL).
    pub fn dibujar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ahora = ctx.input(|i| i.time);
        plataforma::set_compacto(movil() && ctx.content_rect().width() < 1000.0);
        #[cfg(target_os = "android")]
        self.archivos_elegidos(&ctx, ahora);

        let soltado = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(r) = soltado {
            // Una ROM va al randomizer; lo demás, al editor de partidas
            if r.extension().is_some_and(|e| e.eq_ignore_ascii_case("nds")) {
                self.seccion = Seccion::Randomizer;
                self.random.cargar(r);
            } else {
                self.abrir_ruta(r, ahora);
            }
        }
        let pendiente_salir = self.sav.as_ref().map(|s| s.hay_cambios()).unwrap_or(false) || self.editor_con_cambios();
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.salir_ya && pendiente_salir {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pedir_salir = true;
            } else {
                // En Android el bucle se queda esperando otro toque si la
                // actividad no se cierra a la vez
                #[cfg(target_os = "android")]
                plataforma::android::cerrar();
            }
        }
        #[cfg(target_os = "android")]
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::BrowserBack)) {
            self.atras(&ctx, pendiente_salir);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.dialogo_abrir(ahora);
        }
        if self.sav.is_some() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.dialogo_guardar_como(ahora);
        }
        // Ctrl+Z deshace y Ctrl+Y (o Ctrl+Mayús+Z) rehace, paso a paso
        if self.sav.is_some() {
            let rehacer = ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y) || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z)
            });
            let deshacer = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z));
            // Lo pedido en el menú se hace aquí, antes de tomar la instantánea; si
            // no, contaría como un cambio nuevo en la partida
            let menu = self.pedir_historial.take();
            let rehacer = rehacer || menu == Some(true);
            if deshacer || rehacer || menu.is_some() {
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

        let margen = if compacto() { egui::Margin::symmetric(10, 10) } else { egui::Margin::symmetric(28, 18) };
        self.barra_titulo(ui);
        self.bordes_redimension(&ctx);
        if self.seccion == Seccion::Randomizer {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(FONDO()).inner_margin(margen)).show(ui, |ui| self.pagina_randomizer(ui));
        } else if self.seccion == Seccion::Ayuda {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(FONDO()).inner_margin(margen)).show(ui, |ui| self.pagina_ayuda(ui));
        } else {
            self.menu(ui, ahora);
            self.barra_estado(ui, ahora);
        }
        if self.seccion != Seccion::Editor {
            // nada más que dibujar
        } else if self.sav.is_none() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(FONDO())).show(ui, |ui| self.bienvenida(ui, ahora));
        } else if compacto() {
            // Teléfono: las cajas o el editor, con dos botones abajo
            egui::Panel::bottom("vista")
                .frame(egui::Frame::new().fill(BARRA()).inner_margin(egui::Margin::symmetric(10, 6)))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let ancho = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                        for (v, t) in [(Vista::Cajas, tx("Cajas y equipo", "Boxes & party")), (Vista::Editor, tx("Editar Pokémon", "Edit Pokémon"))] {
                            if ui.add_sized([ancho, 42.0], egui::Button::new(RichText::new(t).strong()).selected(self.vista == v)).clicked() {
                                self.vista = v;
                            }
                        }
                    });
                });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(PANEL()).inner_margin(egui::Margin::same(12))).show(ui, |ui| match self.vista {
                Vista::Cajas => {
                    let ancho = ui.available_width();
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| self.panel_derecho(ui, ahora, ancho));
                }
                Vista::Editor => self.panel_editor(ui, ahora),
            });
        } else {
            egui::Panel::left("pestanas")
                .resizable(false)
                .exact_size(126.0)
                .frame(egui::Frame::new().fill(FONDO()).inner_margin(egui::Margin::same(8)))
                .show(ui, |ui| {
                    if movil() {
                        egui::ScrollArea::vertical().show(ui, |ui| self.columna_pestanas(ui));
                    } else {
                        self.columna_pestanas(ui);
                    }
                });
            // Línea divisoria arrastrable: más sitio para las cajas o para el editor
            egui::Panel::right("derecha")
                .resizable(true)
                .default_size(440.0)
                .size_range(330.0..=900.0)
                .frame(egui::Frame::new().fill(PANEL()).inner_margin(egui::Margin::same(12)))
                .show(ui, |ui| {
                    let ancho = ui.available_width();
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| self.panel_derecho(ui, ahora, ancho));
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(FONDO()).inner_margin(egui::Margin::symmetric(16, 12)))
                .show(ui, |ui| self.panel_editor(ui, ahora));
        }
        self.ventanas(&ctx, ahora);

        // Historial: los cambios seguidos se agrupan en un paso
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

fn pestanas_editor() -> [(Pestana, &'static str); 6] {
    [
        (Pestana::Inicio, tx("Inicio", "Main")),
        (Pestana::Encuentro, tx("Encuentro", "Met")),
        (Pestana::Estadisticas, tx("Estadísticas", "Stats")),
        (Pestana::Movimientos, tx("Movimientos", "Moves")),
        (Pestana::Cosmetica, tx("Cosmética", "Cosmetic")),
        (Pestana::EoVarios, tx("EO/Varios", "OT/Misc")),
    ]
}

/// Ancho máximo de una ventana sin salirse de la pantalla.
fn ancho_max(ctx: &egui::Context) -> f32 {
    ctx.content_rect().width() - 16.0
}

/// ¿Pantalla de poca altura? (teléfono en horizontal)
fn baja(ctx: &egui::Context) -> bool {
    movil() && ctx.content_rect().height() < 500.0
}

/// Texto del atajo de teclado (en el teléfono no hay).
fn atajo(t: &str) -> &str {
    if movil() { "" } else { t }
}

/// Muestra las notas de una release (markdown de GitHub) sin los símbolos:
/// títulos `##`, viñetas `-`, citas `>`, **negrita** y `código`.
fn notas_markdown(ui: &mut egui::Ui, texto: &str) {
    use egui::text::{LayoutJob, TextFormat};
    // La fuente no tiene «→»: se cambia por «›»
    let texto = texto.replace('→', "›");
    for linea in texto.lines() {
        let l = linea.trim_end();
        if l.trim().is_empty() {
            ui.add_space(4.0);
            continue;
        }
        let t = l.trim_start();
        if let Some(titulo) = t.strip_prefix('#').map(|x| x.trim_start_matches('#').trim()) {
            ui.add_space(2.0);
            ui.label(RichText::new(titulo.replace("**", "")).strong().size(14.0).color(TEXTO()));
            continue;
        }
        let (prefijo, resto, suave) = if let Some(r) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            ("•  ", r, false)
        } else if let Some(r) = t.strip_prefix('>') {
            ("", r.trim_start(), true)
        } else {
            ("", t, false)
        };
        let normal = TextFormat { font_id: egui::FontId::proportional(12.5), color: if suave { TEXTO_SUAVE() } else { TEXTO() }, ..Default::default() };
        let negrita = TextFormat { color: ACENTO(), ..normal.clone() };
        let codigo = TextFormat { font_id: egui::FontId::monospace(11.5), background: TARJETA(), ..normal.clone() };
        let mut job = LayoutJob::default();
        job.wrap.max_width = ui.available_width();
        job.append(prefijo, 0.0, normal.clone());
        let (mut en_negrita, mut en_codigo) = (false, false);
        let mut trozo = String::new();
        let mut chars = resto.chars().peekable();
        let volcar = |job: &mut LayoutJob, trozo: &mut String, n: bool, c: bool| {
            if !trozo.is_empty() {
                let f = if c { codigo.clone() } else if n { negrita.clone() } else { normal.clone() };
                job.append(trozo, 0.0, f);
                trozo.clear();
            }
        };
        while let Some(ch) = chars.next() {
            if ch == '`' {
                volcar(&mut job, &mut trozo, en_negrita, en_codigo);
                en_codigo = !en_codigo;
            } else if ch == '*' && !en_codigo && chars.peek() == Some(&'*') {
                chars.next();
                volcar(&mut job, &mut trozo, en_negrita, en_codigo);
                en_negrita = !en_negrita;
            } else if ch == '*' && !en_codigo {
                // *cursiva*: se quita el asterisco
                volcar(&mut job, &mut trozo, en_negrita, en_codigo);
            } else {
                trozo.push(ch);
            }
        }
        volcar(&mut job, &mut trozo, en_negrita, en_codigo);
        ui.label(job);
    }
}
