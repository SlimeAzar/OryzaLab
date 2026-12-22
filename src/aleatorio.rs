//! Página «Randomizer»: cargar una ROM (.nds), elegir opciones y guardar una
//! ROM nueva aleatorizada. La ROM no se guarda en memoria: se lee al cargarla
//! (para mostrar qué juego es) y otra vez al aleatorizar, en segundo plano.

use crate::plataforma::{self, compacto, misma_ruta, movil, texto};
use crate::widgets::*;
use boundless::datos::Datos;
use boundless::random::{
    aleatorizar, leer_info, tam_combates, Dificultad, COMBATES, Escalado, InfoRom, Juego, Modo3, ModoEstaticos, ModoIniciales, ModoIntercambios, ModoMovs, ModoMt, ModoSalvajes, Opciones, POTENCIA_LIBRE, TRAMOS,
};
use boundless::rom::Nds;
use boundless::{i18n::tx, tf};
use eframe::egui::{self, vec2, Color32, CornerRadius, RichText, Sense, Stroke};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sub {
    Pokemon,
    Iniciales,
    Movimientos,
    Mt,
    Entrenadores,
    Salvajes,
    Objetos,
    Dificultad,
}

/// Registro de cambios: en Windows se guarda junto a la ROM; en Android hay que
/// elegir dónde, así que se ofrece después (nombre y texto).
enum Registro {
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Guardado(PathBuf),
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Pendiente(String, String),
}

pub struct EstadoRandom {
    ruta: Option<PathBuf>,
    info: Option<InfoRom>,
    op: Opciones,
    semilla: String,
    sub: Sub,
    carga: Option<Receiver<Result<(PathBuf, InfoRom), String>>>,
    trabajo: Option<Receiver<Result<(PathBuf, Registro), String>>>,
    /// Último resultado: (correcto, texto)
    mensaje: Option<(bool, String)>,
    registro: Option<(String, String)>,
    /// Los iniciales que tocarán no se enseñan hasta jugar
    iniciales_ocultos: bool,
    nacional: Vec<u16>,
    /// Texto del buscador de movimientos nuevos
    buscar_movs: String,
}

fn semilla_nueva() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let mut az = boundless::random::Azar::new(t);
    (az.sig() % 1_000_000_000).to_string()
}

/// Número de semilla: el texto si es un número; si no, un resumen del texto.
fn semilla_num(s: &str) -> u64 {
    let s = s.trim();
    s.parse().unwrap_or_else(|_| s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)))
}

impl Default for EstadoRandom {
    fn default() -> Self {
        let mut op = Opciones::default();
        op.aprendizaje = ModoMovs::MismoTipo;
        EstadoRandom {
            ruta: None,
            info: None,
            op,
            semilla: semilla_nueva(),
            sub: Sub::Pokemon,
            carga: None,
            trabajo: None,
            mensaje: None,
            registro: None,
            iniciales_ocultos: true,
            nacional: Vec::new(),
            buscar_movs: String::new(),
        }
    }
}

impl EstadoRandom {
    pub fn ocupado(&self) -> bool {
        self.carga.is_some() || self.trabajo.is_some()
    }

    /// Lee la ROM en segundo plano para mostrar qué juego es.
    pub fn cargar(&mut self, ruta: PathBuf) {
        if self.ocupado() {
            return;
        }
        let (tx_, rx) = channel();
        let nacional = self.nacional.clone();
        std::thread::spawn(move || {
            let r = plataforma::leer(&ruta)
                .map_err(|e| tf!("No se pudo leer la ROM: {e}", "Couldn't read the ROM: {e}"))
                .and_then(Nds::abrir)
                .and_then(|nds| leer_info(&nds, &nacional))
                .map(|info| (ruta, info));
            let _ = tx_.send(r);
        });
        self.carga = Some(rx);
        self.mensaje = None;
    }

    #[cfg(target_os = "android")]
    fn dialogo_abrir(&mut self) {
        plataforma::android::pedir_abrir(plataforma::Uso::AbrirRom);
    }

    #[cfg(target_os = "android")]
    fn dialogo_guardar(&mut self) {
        let Some(origen) = &self.ruta else { return };
        let base = origen.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "ROM".into());
        plataforma::android::pedir_crear(plataforma::Uso::GuardarRom, &format!("{base} (Random).nds"));
    }

    /// Escribe el registro de cambios donde se ha elegido.
    #[cfg(target_os = "android")]
    pub fn guardar_registro(&mut self, ruta: PathBuf) {
        let Some((_, t)) = &self.registro else { return };
        self.mensaje = Some(match plataforma::escribir(&ruta, t.as_bytes()) {
            Ok(()) => (true, tx("Registro de cambios guardado.", "Change log saved.").into()),
            Err(e) => (false, tf!("No se pudo guardar el registro: {e}", "Couldn't save the log: {e}")),
        });
    }

    #[cfg(not(target_os = "android"))]
    fn dialogo_abrir(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter(tx("ROM de DS (.nds)", "DS ROM (.nds)"), &["nds"]).add_filter(tx("Todos", "All"), &["*"]);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.pick_file() {
            self.cargar(r);
        }
    }

    #[cfg(not(target_os = "android"))]
    fn dialogo_guardar(&mut self) {
        let Some(origen) = self.ruta.clone() else { return };
        let base = origen.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "ROM".into());
        let mut d = rfd::FileDialog::new().add_filter(tx("ROM de DS (.nds)", "DS ROM (.nds)"), &["nds"]).set_file_name(format!("{base} (Random).nds"));
        if let Some(dir) = origen.parent() {
            d = d.set_directory(dir);
        }
        let Some(mut salida) = d.save_file() else { return };
        if salida.extension().is_none() {
            salida.set_extension("nds");
        }
        self.guardar(salida);
    }

    /// Aleatoriza en segundo plano y guarda la ROM nueva en `salida`.
    pub fn guardar(&mut self, salida: PathBuf) {
        let Some(origen) = self.ruta.clone() else { return };
        if self.ocupado() {
            return;
        }
        if misma_ruta(&salida, &origen) {
            self.mensaje = Some((false, tx("Elige otro nombre: la ROM original no se sobrescribe.", "Pick another name: the original ROM is never overwritten.").into()));
            return;
        }
        let op = self.op.clone();
        let semilla = semilla_num(&self.semilla);
        let nacional = self.nacional.clone();
        let (tx_, rx) = channel();
        std::thread::spawn(move || {
            let r = (|| -> Result<(PathBuf, Registro), String> {
                let datos = plataforma::leer(&origen).map_err(|e| tf!("No se pudo leer la ROM: {e}", "Couldn't read the ROM: {e}"))?;
                let mut nds = Nds::abrir(datos)?;
                let log = aleatorizar(&mut nds, &op, semilla, &nacional)?;
                plataforma::escribir(&salida, &nds.datos).map_err(|e| tf!("No se pudo guardar la ROM: {e}", "Couldn't save the ROM: {e}"))?;
                if cfg!(target_os = "android") {
                    let nombre = salida.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    return Ok((salida, Registro::Pendiente(format!("{nombre}.txt"), log)));
                }
                let ruta_log = salida.with_extension("txt");
                std::fs::write(&ruta_log, log).map_err(|e| tf!("No se pudo guardar el registro: {e}", "Couldn't save the log: {e}"))?;
                Ok((salida, Registro::Guardado(ruta_log)))
            })();
            let _ = tx_.send(r);
        });
        self.trabajo = Some(rx);
        self.mensaje = None;
        self.registro = None;
    }

    fn recibir(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.carga {
            match rx.try_recv() {
                Ok(Ok((ruta, info))) => {
                    self.ruta = Some(ruta);
                    self.info = Some(info);
                    self.carga = None;
                }
                Ok(Err(e)) => {
                    self.mensaje = Some((false, e));
                    self.carga = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.carga = None,
            }
        }
        if let Some(rx) = &self.trabajo {
            match rx.try_recv() {
                Ok(Ok((rom, log))) => {
                    let n = |p: &Path| p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    self.mensaje = Some((
                        true,
                        match log {
                            Registro::Guardado(log) => tf!("Guardada «{}» (registro de cambios en «{}»).", "Saved \"{}\" (change log in \"{}\").", n(&rom), n(&log)),
                            Registro::Pendiente(nombre, t) => {
                                self.registro = Some((nombre, t));
                                tf!("Guardada «{}».", "Saved \"{}\".", n(&rom))
                            }
                        },
                    ));
                    self.trabajo = None;
                }
                Ok(Err(e)) => {
                    self.mensaje = Some((false, e));
                    self.trabajo = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.trabajo = None,
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, datos: &Datos, iconos: &mut Iconos) {
        if self.nacional.is_empty() {
            self.nacional = datos.nacional.clone();
        }
        self.recibir(ui.ctx());
        ui.horizontal(|ui| {
            ui.label(RichText::new("Randomizer").size(24.0).strong());
            if compacto() {
                return;
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tx("Pokémon Negro 2 y Boundless Black 2, en español o en inglés", "Pokémon Black 2 and Boundless Black 2, in Spanish or English")).color(TEXTO_SUAVE()));
        });
        ui.add_space(8.0);
        // --- ROM, semilla y botón principal ---
        marco(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if boton(ui, Glifo::Abrir, tx("Abrir ROM (.nds)", "Open ROM (.nds)")).clicked() && !self.ocupado() {
                    self.dialogo_abrir();
                }
                ui.add_space(6.0);
                if self.carga.is_some() {
                    ui.spinner();
                    ui.label(tx("Leyendo la ROM...", "Reading the ROM..."));
                } else if let (Some(info), Some(ruta)) = (&self.info, &self.ruta) {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(info.nombre()).strong());
                        ui.label(
                            RichText::new(tf!(
                                "{} · código {} · {} especies · {} entrenadores · {} zonas",
                                "{} · code {} · {} species · {} trainers · {} areas",
                                ruta.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                                info.codigo,
                                info.especies,
                                info.entrenadores,
                                info.zonas
                            ))
                            .small()
                            .color(TEXTO_SUAVE()),
                        );
                    });
                } else {
                    ui.label(RichText::new(texto(tx("Abre una ROM o arrástrala a la ventana.", "Open a ROM or drag it onto the window."))).color(TEXTO_SUAVE()));
                }
            });
            ui.add_space(6.0);
            fila(ui, |ui| {
                ui.label(tx("Semilla", "Seed"));
                ui.add(egui::TextEdit::singleline(&mut self.semilla).desired_width(140.0));
                if boton(ui, Glifo::Dados, "").on_hover_text(tx("Semilla nueva", "New seed")).clicked() {
                    self.semilla = semilla_nueva();
                }
                ui.label(RichText::new(tx("Con la misma semilla y opciones sale la misma ROM.", "The same seed and options give the same ROM.")).small().color(TEXTO_SUAVE()));
            });
            ui.add_space(6.0);
            fila(ui, |ui| {
                let listo = self.info.is_some() && !self.ocupado();
                let r = ui.add_enabled_ui(listo, |ui| boton_color(ui, Glifo::Guardar, tx("Aleatorizar y guardar...", "Randomize and save..."), ACENTO())).inner;
                if r.clicked() && listo {
                    self.dialogo_guardar();
                }
                if self.trabajo.is_some() {
                    ui.spinner();
                    ui.label(tx("Aleatorizando...", "Randomizing..."));
                } else if let Some((ok, m)) = &self.mensaje {
                    ui.label(RichText::new(m).color(if *ok { OK() } else { ERROR() }));
                }
                #[cfg(target_os = "android")]
                if let Some((nombre, _)) = &self.registro {
                    if ui.button(tx("Guardar el registro de cambios...", "Save the change log...")).clicked() {
                        plataforma::android::pedir_crear(plataforma::Uso::GuardarRegistro, nombre);
                    }
                }
            });
            ui.label(
                RichText::new(tx(
                    "Se crea una ROM nueva; la original no se toca. Usa una partida nueva con la ROM aleatorizada.",
                    "A new ROM is created; the original is left untouched. Start a new game with the randomized ROM.",
                ))
                .small()
                .color(TEXTO_SUAVE()),
            );
        });
        ui.add_space(10.0);
        // --- Subpestañas (como las del encabezado: la abierta se une al panel) ---
        let primera = self.pestanas(ui);
        // Las dificultades preajustadas fuerzan sus valores
        aplicar_dificultad(&mut self.op);
        let esquina = CornerRadius { nw: if primera { 0 } else { 10 }, ne: 10, sw: 10, se: 10 };
        egui::Frame::new().fill(PANEL()).corner_radius(esquina).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            // En el teléfono se desplaza la página entera
            let mut contenido = |ui: &mut egui::Ui| {
                let info = self.info.as_ref();
                let op = &mut self.op;
                match self.sub {
                    Sub::Pokemon => pokemon(ui, op),
                    Sub::Iniciales => {
                        let semilla = semilla_num(&self.semilla);
                        iniciales(ui, op, info, &mut self.iniciales_ocultos, semilla, datos, iconos)
                    }
                    Sub::Movimientos => {
                        movimientos(ui, op);
                        movs_nuevos(ui, op, info.map(|i| i.juego), &mut self.buscar_movs);
                    }
                    Sub::Mt => mt_tutores(ui, op),
                    Sub::Entrenadores => entrenadores(ui, op, info.map(|i| i.juego)),
                    Sub::Salvajes => salvajes(ui, op),
                    Sub::Objetos => objetos(ui, op, info.map(|i| i.juego)),
                    Sub::Dificultad => dificultad(ui, op, info.map(|i| i.ases_lideres)),
                }
            };
            if movil() {
                contenido(ui);
            } else {
                ui.set_min_height(ui.available_height());
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, contenido);
            }
        });
    }

    /// Dibuja las subpestañas. Devuelve si la abierta es la primera (para
    /// que la esquina del panel bajo ella quede recta).
    fn pestanas(&mut self, ui: &mut egui::Ui) -> bool {
        let lista = [
            (Sub::Pokemon, "Pokémon"),
            (Sub::Iniciales, tx("Iniciales y estáticos", "Starters & statics")),
            (Sub::Movimientos, tx("Movimientos", "Moves")),
            (Sub::Mt, tx("MT/MO y tutores", "TMs/HMs & tutors")),
            (Sub::Entrenadores, tx("Entrenadores", "Trainers")),
            (Sub::Salvajes, tx("Salvajes", "Wild Pokémon")),
            (Sub::Objetos, tx("Objetos", "Items")),
            (Sub::Dificultad, tx("Dificultad", "Difficulty")),
        ];
        if compacto() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (s, t) in lista {
                    if ui.add(egui::Button::new(t).selected(self.sub == s)).clicked() {
                        self.sub = s;
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button(tx("Restaurar opciones", "Reset options")).clicked() {
                    self.op = EstadoRandom::default().op;
                }
            });
            return false;
        }
        let fuente = egui::FontId::proportional(13.5);
        let anchos: Vec<f32> = lista.iter().map(|(_, t)| ui.painter().layout_no_wrap(t.to_string(), fuente.clone(), TEXTO()).size().x).collect();
        let total: f32 = anchos.iter().sum();
        let libre = ui.available_width() - 150.0;
        let relleno = ((libre - total) / lista.len() as f32).clamp(12.0, 30.0);
        let alto = 32.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (k, ((s, t), w)) in lista.iter().zip(&anchos).enumerate() {
                let activa = self.sub == *s;
                let (r, resp) = ui.allocate_exact_size(vec2(w + relleno, alto), Sense::click());
                let p = ui.painter();
                if activa {
                    p.rect_filled(r, CornerRadius { nw: 9, ne: 9, sw: 0, se: 0 }, PANEL());
                    // Esquinas curvas hacia fuera en la base, como en el encabezado
                    let rad = 8.0;
                    for (x, signo) in [(r.left(), -1.0f32), (r.right(), 1.0)] {
                        if k == 0 && signo < 0.0 {
                            continue;
                        }
                        let esquina = egui::Rect::from_min_size(egui::pos2(if signo < 0.0 { x - rad } else { x }, r.bottom() - rad), vec2(rad, rad));
                        p.rect_filled(esquina, CornerRadius::ZERO, PANEL());
                        p.circle_filled(egui::pos2(x + signo * rad, r.bottom() - rad), rad, FONDO());
                    }
                } else if resp.hovered() {
                    p.rect_filled(r.shrink2(vec2(1.0, 0.0)).with_max_y(r.bottom() - 5.0), CornerRadius::same(7), TARJETA_HOVER().gamma_multiply(0.6));
                }
                p.text(
                    r.center() - vec2(0.0, if activa { 0.0 } else { 2.0 }),
                    egui::Align2::CENTER_CENTER,
                    *t,
                    fuente.clone(),
                    if activa { TEXTO() } else { TEXTO_SUAVE() },
                );
                if resp.clicked() {
                    self.sub = *s;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tx("Restaurar opciones", "Reset options")).clicked() {
                    self.op = EstadoRandom::default().op;
                }
            });
        });
        // Sin hueco entre las pestañas y el panel
        ui.add_space(-ui.spacing().item_spacing.y);
        self.sub == Sub::Pokemon
    }
}

// ---------------------------------------------------------------------------
// Piezas comunes
// ---------------------------------------------------------------------------

fn nota(ui: &mut egui::Ui, t: &str) {
    ui.add(egui::Label::new(RichText::new(t).small().color(TEXTO_SUAVE())).wrap());
}

/// Un bloque con título, como los recuadros de opciones agrupadas.
fn bloque(ui: &mut egui::Ui, titulo: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(TARJETA())
        .stroke(Stroke::new(1.0, BORDE()))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Casillas y barras con más contraste sobre el fondo del bloque
            let w = &mut ui.visuals_mut().widgets;
            w.inactive.bg_fill = BORDE();
            w.inactive.weak_bg_fill = BORDE();
            w.hovered.bg_fill = TARJETA_HOVER();
            ui.label(RichText::new(titulo).size(15.0).strong().color(ACENTO()));
            ui.add_space(4.0);
            add(ui);
        });
    ui.add_space(10.0);
}

/// Dos columnas de bloques si hay sitio; si no, uno debajo de otro.
fn columnas(ui: &mut egui::Ui, op: &mut Opciones, izq: impl FnOnce(&mut egui::Ui, &mut Opciones), der: impl FnOnce(&mut egui::Ui, &mut Opciones)) {
    if ui.available_width() >= 820.0 {
        ui.columns(2, |c| {
            let (a, b) = c.split_at_mut(1);
            izq(&mut a[0], op);
            der(&mut b[0], op);
        });
    } else {
        izq(ui, op);
        der(ui, op);
    }
}

fn modo3(ui: &mut egui::Ui, v: &mut Modo3) {
    ui.horizontal_wrapped(|ui| {
        ui.radio_value(v, Modo3::SinCambios, tx("Sin cambios", "Unchanged"));
        ui.radio_value(v, Modo3::Mezclar, tx("Mezclar", "Shuffle"));
        ui.radio_value(v, Modo3::Aleatorio, tx("Aleatorio", "Random"));
    });
}

fn porcentaje(ui: &mut egui::Ui, texto: &str, v: &mut i32) {
    fila(ui, |ui| {
        ui.label(texto);
        ui.add(egui::Slider::new(v, -50..=100).suffix(" %"));
    });
}

fn deslizador_u8(ui: &mut egui::Ui, texto: &str, v: &mut u8, rango: std::ops::RangeInclusive<u8>, sufijo: &str) {
    fila(ui, |ui| {
        ui.label(texto);
        ui.add(egui::Slider::new(v, rango).suffix(sufijo));
    });
}

// ---------------------------------------------------------------------------
// Pestañas
// ---------------------------------------------------------------------------

fn pokemon(ui: &mut egui::Ui, op: &mut Opciones) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Estadísticas base", "Base stats"), |ui| {
                modo3(ui, &mut op.estadisticas);
                nota(ui, tx("«Mezclar» reparte las mismas estadísticas en otro orden; «Aleatorio» las rehace con el mismo total.", "\"Shuffle\" reorders the same stats; \"Random\" rebuilds them keeping the total."));
            });
            bloque(ui, tx("Habilidades", "Abilities"), |ui| {
                ui.checkbox(&mut op.habilidades, tx("Habilidades aleatorias", "Random abilities"));
                ui.add_enabled_ui(op.habilidades, |ui| {
                    ui.checkbox(&mut op.habilidades_seguir_evos, tx("Las evoluciones mantienen las habilidades", "Evolutions keep the abilities"));
                    ui.checkbox(&mut op.sin_superguarda, tx("Sin Superguarda", "No Wonder Guard"));
                });
            });
        },
        |ui, op| {
            bloque(ui, tx("Tipos", "Types"), |ui| {
                ui.horizontal(|ui| {
                    ui.radio_value(&mut op.tipos, Modo3::SinCambios, tx("Sin cambios", "Unchanged"));
                    ui.radio_value(&mut op.tipos, Modo3::Aleatorio, tx("Aleatorios", "Random"));
                });
                if op.tipos == Modo3::Mezclar {
                    op.tipos = Modo3::Aleatorio;
                }
                ui.add_enabled_ui(op.tipos != Modo3::SinCambios, |ui| {
                    ui.checkbox(&mut op.tipos_seguir_evos, tx("Las evoluciones mantienen el tipo de su preevolución", "Evolutions keep their pre-evolution's type"));
                });
            });
            bloque(ui, tx("Captura", "Catching"), |ui| {
                deslizador_u8(ui, tx("Ratio de captura mínimo", "Minimum catch rate"), &mut op.ratio_captura_min, 0..=255, "");
                nota(ui, tx("0 = sin cambios; 255 = todos se capturan igual de fácil.", "0 = unchanged; 255 = everything is as easy to catch."));
            });
        },
    );
}

fn nombre_especie(info: Option<&InfoRom>, e: u16) -> String {
    info.and_then(|i| i.nombres_especies.get(e as usize).cloned()).unwrap_or_else(|| format!("#{e}"))
}

#[allow(clippy::too_many_arguments)]
fn iniciales(ui: &mut egui::Ui, op: &mut Opciones, info: Option<&InfoRom>, ocultos: &mut bool, semilla: u64, datos: &Datos, iconos: &mut Iconos) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Pokémon iniciales", "Starter Pokémon"), |ui| {
                ui.radio_value(&mut op.iniciales, ModoIniciales::SinCambios, tx("Sin cambios", "Unchanged"));
                ui.radio_value(&mut op.iniciales, ModoIniciales::Personalizados, tx("Elegidos a mano", "Custom"));
                ui.radio_value(&mut op.iniciales, ModoIniciales::Aleatorios, tx("Aleatorios", "Random"));
                ui.radio_value(&mut op.iniciales, ModoIniciales::DosEvoluciones, tx("Aleatorios, básicos que evolucionan dos veces", "Random basic Pokémon with 2 evolutions"));
                if op.iniciales == ModoIniciales::Personalizados {
                    ui.add_space(4.0);
                    match info {
                        Some(inf) => {
                            let n = inf.n_especies;
                            let nombres = &inf.nombres_especies;
                            let incluir = |i: usize| i >= 1 && i <= n && nombres.get(i).is_some_and(|s| !s.is_empty() && !s.starts_with('-'));
                            for k in 0..3 {
                                ui.horizontal(|ui| {
                                    ui.label(tf!("Inicial {}", "Starter {}", k + 1));
                                    combo_busqueda(ui, ("inicial_pers", k), &mut op.iniciales_pers[k], nombres, 200.0, &incluir);
                                });
                            }
                        }
                        None => nota(ui, tx("Abre una ROM para elegir las especies.", "Open a ROM to pick the species.")),
                    }
                }
                ui.add_space(6.0);
                ui.checkbox(ocultos, tx("Ocultos (no enseñar qué iniciales tocarán)", "Hidden (don't show which starters you'll get)"));
                if !*ocultos {
                    match info.and_then(|i| i.elegir_iniciales(op, semilla)) {
                        Some(v) => {
                            ui.horizontal(|ui| {
                                for e in v {
                                    ui.vertical(|ui| {
                                        ui.set_width(96.0);
                                        let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
                                        ui.painter().rect_filled(r, CornerRadius::same(8), PANEL());
                                        if let Some(t) = iconos.textura(ui.ctx(), datos, e, 0) {
                                            ui.painter().image(t.id(), r.shrink(4.0), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                                        }
                                        ui.label(RichText::new(nombre_especie(info, e)).strong());
                                    });
                                }
                            });
                            nota(ui, tx("Cambian con la semilla y con las opciones de iniciales y de dificultad.", "They change with the seed and with the starter and difficulty options."));
                        }
                        None if info.is_none() => nota(ui, tx("Abre una ROM para ver los iniciales.", "Open a ROM to see the starters.")),
                        None => nota(ui, tx("No se encontraron los iniciales en esta ROM.", "The starters weren't found in this ROM.")),
                    }
                }
                if info.is_some_and(|i| i.juego == Juego::Boundless) {
                    nota(ui, tx("En Boundless, si el inicial es de la 6.ª generación o posterior, en la pantalla de elección se sigue viendo la imagen del original.", "In Boundless, starters from generation 6 onwards keep the original picture on the selection screen."));
                }
            });
        },
        |ui, op| {
            bloque(ui, tx("Pokémon estáticos", "Static Pokémon"), |ui| {
                nota(ui, tx("Legendarios y Pokémon que se regalan o aparecen en el mapa (Zorua, los dragones, los golems...).", "Legendaries and gift or overworld Pokémon (Zorua, the dragons, the golems...)."));
                ui.radio_value(&mut op.estaticos, ModoEstaticos::SinCambios, tx("Sin cambios", "Unchanged"));
                ui.radio_value(&mut op.estaticos, ModoEstaticos::LegPorLeg, tx("Legendario por legendario y normal por normal", "Swap legendaries & standards"));
                ui.radio_value(&mut op.estaticos, ModoEstaticos::Aleatorio, tx("Totalmente aleatorios", "Completely random"));
                ui.radio_value(&mut op.estaticos, ModoEstaticos::Similar, tx("Aleatorios de fuerza parecida", "Random, similar strength"));
                ui.add_enabled_ui(op.estaticos != ModoEstaticos::SinCambios, |ui| {
                    porcentaje(ui, tx("Cambiar su nivel", "Change their level"), &mut op.est_nivel_pct);
                });
            });
            bloque(ui, tx("Intercambios en el juego", "In-game trades"), |ui| {
                ui.radio_value(&mut op.intercambios, ModoIntercambios::SinCambios, tx("Sin cambios", "Unchanged"));
                ui.radio_value(&mut op.intercambios, ModoIntercambios::SoloDados, tx("Aleatorizar solo el que te dan", "Randomize given Pokémon only"));
                ui.radio_value(&mut op.intercambios, ModoIntercambios::Ambos, tx("Aleatorizar el que te dan y el que piden", "Randomize both requested and given"));
                ui.add_enabled_ui(op.intercambios != ModoIntercambios::SinCambios, |ui| {
                    ui.checkbox(&mut op.inter_sin_legendarios, tx("Sin legendarios ni singulares", "No legendaries or mythicals"));
                    ui.add_enabled_ui(op.intercambios == ModoIntercambios::Ambos, |ui| {
                        ui.checkbox(&mut op.inter_similar, tx("El que piden, parecido en fuerza al original (±10 %)", "Requested Pokémon of similar strength to the original (±10%)"));
                    });
                    ui.checkbox(&mut op.inter_ivs, tx("IV aleatorios", "Random IVs"));
                    ui.checkbox(&mut op.inter_objetos, tx("Objeto aleatorio", "Random held item"));
                });
                nota(ui, tx("Los diálogos del intercambio siguen nombrando a los Pokémon originales.", "Trade dialogue still names the original Pokémon."));
            });
        },
    );
}

fn movimientos(ui: &mut egui::Ui, op: &mut Opciones) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Movimientos que aprenden al subir de nivel", "Level-up moves"), |ui| {
                ui.radio_value(&mut op.aprendizaje, ModoMovs::SinCambios, tx("Sin cambios", "Unchanged"));
                ui.radio_value(&mut op.aprendizaje, ModoMovs::MismoTipo, tx("Aleatorios, preferir su tipo", "Random, prefer own type"));
                ui.radio_value(&mut op.aprendizaje, ModoMovs::Aleatorio, tx("Totalmente aleatorios", "Fully random"));
                ui.add_enabled_ui(op.aprendizaje == ModoMovs::MismoTipo, |ui| {
                    deslizador_u8(ui, tx("Probabilidad de que sean de su tipo (STAB)", "Chance of being its own type (STAB)"), &mut op.prob_stab, 0..=100, " %");
                    nota(ui, tx("Es la probabilidad de elegir a propósito un movimiento de su tipo; el resto se elige entre todos, así que también pueden salir de su tipo por azar. Con un 15 %, más o menos 1 de cada 4 será de su tipo.", "The chance of picking a move of its own type on purpose; the rest are picked from all moves, so some will match by chance too. At 15%, about 1 in 4 will match its type."));
                });
                ui.add_space(4.0);
                ui.checkbox(&mut op.sin_movs_rotos, tx("Sin movimientos de daño fijo ni de KO directo (Bomba Sónica, Furia Dragón, Guillotina...)", "No fixed-damage or OHKO moves (Sonic Boom, Dragon Rage, Guillotine...)"));
            });
            bloque(ui, tx("Ataques que hacen daño", "Damaging moves"), |ui| {
                deslizador_u8(ui, tx("Mínimo entre los 4 que conoce", "Minimum among the 4 it knows"), &mut op.movs_dano_min, 0..=4, "");
                deslizador_u8(ui, tx("Mínimo de su tipo (STAB) entre los 4", "Minimum of its own type (STAB) among the 4"), &mut op.movs_stab_min, 0..=4, "");
                deslizador_u8(ui, tx("Preferir su categoría (física o especial)", "Prefer its category (physical or special)"), &mut op.prob_categoria, 0..=100, " %");
                nota(
                    ui,
                    tx(
                        "Categoría: si su Ataque es mayor que su Ataque Especial, sus ataques de daño tienden un poco más a ser físicos (y al revés). Con un 15 %, de cada 100 ataques de la otra categoría, unos 15 se cambian por uno de la suya. También vale para la compatibilidad aleatoria de MT y tutores.",
                        "Category: if its Attack is higher than its Sp. Atk, its damaging moves lean a bit more towards physical (and vice versa). At 15%, about 15 in 100 moves of the other category are swapped for one of its own. Also applies to random TM and tutor compatibility.",
                    ),
                );
                nota(
                    ui,
                    tx(
                        "A cualquier nivel, los 4 últimos movimientos aprendidos tendrán al menos este número de ataques que hacen daño, así ningún Pokémon (tuyo, salvaje o de un entrenador) se queda solo con movimientos de estado. 0 = sin garantía.",
                        "At any level, the last 4 moves learned will include at least this many damaging moves, so no Pokémon (yours, wild or a trainer's) ends up with only status moves. 0 = no guarantee.",
                    ),
                );
            });
        },
        |ui, op| {
            bloque(ui, tx("Datos de los movimientos", "Move data"), |ui| {
                ui.checkbox(&mut op.movs_potencia, tx("Potencia aleatoria", "Random power"));
                ui.checkbox(&mut op.movs_precision, tx("Precisión aleatoria", "Random accuracy"));
                ui.checkbox(&mut op.movs_pp, tx("PP aleatorios", "Random PP"));
                ui.checkbox(&mut op.movs_tipo, tx("Tipo aleatorio", "Random type"));
                nota(ui, tx("Solo cambian los movimientos que hacen daño.", "Only damaging moves change."));
            });
            bloque(ui, tx("Potencia según las medallas", "Power by badges"), |ui| {
                nota(ui, tx("La potencia máxima de los ataques que se aprenden en cada tramo de medallas se ajusta en la pestaña «Dificultad».", "The max power of moves learned in each badge stage is set in the \"Difficulty\" tab."));
            });
        },
    );
}

/// Para buscar sin importar mayúsculas ni tildes.
fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            c => c,
        })
        .filter(|c| !c.is_whitespace() && *c != '\'')
        .collect()
}

fn movs_nuevos(ui: &mut egui::Ui, op: &mut Opciones, juego: Option<Juego>, buscar: &mut String) {
    use boundless::movs_nuevos::GRUPO_A;
    bloque(ui, tx("Añadir más movimientos (experimental)", "Add more moves (experimental)"), |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(tx(
                    "Función experimental: puede dar errores en el juego (animaciones raras, textos o efectos que no funcionan bien). Guarda la partida a menudo.",
                    "Experimental feature: it may cause errors in the game (odd animations, texts or effects that don't work properly). Save often.",
                ))
                .color(AVISO()),
            )
            .wrap(),
        );
        nota(
            ui,
            tx(
                "Rellena huecos vacíos de Boundless con movimientos que todavía no trae la versión 1.1.0 (Pikaturbo, Vasta Fuerza, Telatrampa...). Cada uno tiene su nombre y descripción en el idioma de la ROM y usa la animación de un movimiento parecido (Pikaturbo, la de Chispa). Solo en Boundless.",
                "Fills empty Boundless slots with moves that version 1.1.0 doesn't include yet (Zippy Zap, Expanding Force, Silk Trap...). Each has its name and description in the ROM's language and uses the animation of a similar move (Zippy Zap uses Spark's). Boundless only.",
            ),
        );
        let disponible = juego != Some(Juego::Negro2);
        ui.add_enabled_ui(disponible, |ui| {
            ui.checkbox(&mut op.movs_nuevos_activo, tx("Añadir los movimientos marcados", "Add the ticked moves"));
        });
        if op.movs_nuevos_activo && op.aprendizaje == ModoMovs::SinCambios && !op.mt_movs && !op.tutor_movs {
            nota(ui, tx("Para que algún Pokémon los aprenda, activa los movimientos aleatorios por nivel, en las MT o en los tutores.", "For any Pokémon to learn them, turn on random level-up, TM or tutor moves."));
        }
        ui.add_enabled_ui(disponible && op.movs_nuevos_activo, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(buscar).hint_text(tx("Buscar movimiento", "Search move")).desired_width(220.0));
                if ui.button(tx("Todos", "All")).clicked() {
                    op.movs_nuevos = GRUPO_A.iter().map(|m| m.id).collect();
                }
                if ui.button(tx("Ninguno", "None")).clicked() {
                    op.movs_nuevos.clear();
                }
                ui.label(RichText::new(tf!("{} de {}", "{} of {}", op.movs_nuevos.len(), GRUPO_A.len())).color(TEXTO_SUAVE()));
            });
            ui.add_space(4.0);
            let q = normalizar(buscar);
            let lista: Vec<_> = GRUPO_A.iter().filter(|m| q.is_empty() || normalizar(m.es).contains(&q) || normalizar(m.en).contains(&q)).collect();
            if lista.is_empty() {
                nota(ui, tx("Ningún movimiento coincide.", "No move matches."));
            }
            let cols = ((ui.available_width() / 210.0).floor() as usize).clamp(1, 4);
            egui::Grid::new("movs_nuevos").num_columns(cols).spacing(vec2(12.0, 4.0)).show(ui, |ui| {
                for (k, m) in lista.iter().enumerate() {
                    let mut marcado = op.movs_nuevos.contains(&m.id);
                    let nombre = tx(m.es, m.en);
                    let r = ui.checkbox(&mut marcado, nombre).on_hover_text(tx(m.desc_es, m.desc_en).replace('\n', " "));
                    if r.changed() {
                        if marcado {
                            op.movs_nuevos.push(m.id);
                        } else {
                            op.movs_nuevos.retain(|&x| x != m.id);
                        }
                    }
                    if (k + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
        });
    });
}

fn compat(ui: &mut egui::Ui, v: &mut ModoMt, sanidad: &mut bool, evos: &mut bool, id: &str) {
    ui.push_id(id, |ui| {
        ui.radio_value(v, ModoMt::SinCambios, tx("Sin cambios", "Unchanged"));
        ui.radio_value(v, ModoMt::PorTipo, tx("Aleatoria, preferir su tipo", "Random (prefer same type)"));
        ui.radio_value(v, ModoMt::Aleatoria, tx("Totalmente aleatoria", "Random (completely)"));
        ui.radio_value(v, ModoMt::Total, tx("Todos pueden aprenderlos todos", "Full compatibility"));
        ui.add_enabled_ui(matches!(*v, ModoMt::PorTipo | ModoMt::Aleatoria), |ui| {
            ui.checkbox(sanidad, tx("Si lo aprende por nivel, también puede aprenderlo así", "Learnable if it learns it by level-up"));
            ui.checkbox(evos, tx("Las evoluciones siguen a su preevolución", "Follow evolutions"));
        });
    });
}

fn mt_tutores(ui: &mut egui::Ui, op: &mut Opciones) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Movimientos de las MT", "TM moves"), |ui| {
                ui.checkbox(&mut op.mt_movs, tx("Movimientos aleatorios en las MT", "Random TM moves"));
                ui.add_enabled_ui(op.mt_movs, |ui| {
                    ui.checkbox(&mut op.mt_mantener_campo, tx("Mantener las MT de movimientos de campo (Destello, Excavar...)", "Keep field move TMs (Flash, Dig...)"));
                    deslizador_u8(ui, tx("Mínimo que hacen daño", "Force good damaging moves"), &mut op.mt_pct_dano, 0..=100, " %");
                    ui.checkbox(&mut op.mt_sin_rotos, tx("Sin movimientos que rompen el juego", "No game-breaking moves"));
                });
                nota(ui, tx("Las MO no cambian. La descripción de cada MT se actualiza con la de su movimiento nuevo.", "HMs don't change. Each TM's description is updated to its new move's."));
            });
            bloque(ui, tx("Compatibilidad con MT", "TM compatibility"), |ui| {
                compat(ui, &mut op.mt_compat, &mut op.mt_compat_sanidad, &mut op.mt_compat_evos, "compat_mt");
                ui.add_space(4.0);
                ui.checkbox(&mut op.mo_total, tx("Todos pueden aprender todas las MO", "Full HM compatibility"));
            });
        },
        |ui, op| {
            bloque(ui, tx("Movimientos de los tutores", "Move tutor moves"), |ui| {
                ui.checkbox(&mut op.tutor_movs, tx("Movimientos aleatorios en los tutores", "Random move tutor moves"));
                ui.add_enabled_ui(op.tutor_movs, |ui| {
                    ui.checkbox(&mut op.tutor_mantener_campo, tx("Mantener los movimientos de campo", "Keep field move tutors"));
                    deslizador_u8(ui, tx("Mínimo que hacen daño", "Force good damaging moves"), &mut op.tutor_pct_dano, 0..=100, " %");
                    ui.checkbox(&mut op.tutor_sin_rotos, tx("Sin movimientos que rompen el juego", "No game-breaking moves"));
                });
            });
            bloque(ui, tx("Compatibilidad con tutores", "Move tutor compatibility"), |ui| {
                compat(ui, &mut op.tutor_compat, &mut op.tutor_compat_sanidad, &mut op.tutor_compat_evos, "compat_tutor");
            });
        },
    );
}

fn entrenadores(ui: &mut egui::Ui, op: &mut Opciones, juego: Option<Juego>) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Pokémon de los entrenadores", "Trainer Pokémon"), |ui| {
                ui.checkbox(&mut op.entrenadores, tx("Aleatorizar los Pokémon de los entrenadores", "Randomize trainer Pokémon"));
                ui.add_enabled_ui(op.entrenadores, |ui| {
                    ui.checkbox(&mut op.entr_similar, tx("Parecidos en fuerza al original (estadísticas base ±10 %)", "Similar strength to the original (base stats ±10%)"));
                    ui.checkbox(&mut op.entr_megas, tx("Quien tenga megaevolución recibe otro Pokémon que también megaevolucione", "Trainers with a Mega Evolution get another Pokémon that can Mega Evolve"));
                    if juego == Some(Juego::Negro2) {
                        nota(ui, tx("(Negro 2 no tiene megaevoluciones: solo afecta a Boundless.)", "(Black 2 has no Mega Evolutions: only affects Boundless.)"));
                    }
                    ui.checkbox(&mut op.entr_sin_legendarios, tx("Sin legendarios ni singulares", "No legendaries or mythicals"));
                });
            });
            bloque(ui, tx("Niveles", "Levels"), |ui| {
                porcentaje(ui, tx("Cambiar niveles de los entrenadores", "Change trainer levels"), &mut op.entr_nivel_pct);
                nota(ui, tx("La dificultad «Difícil» lo pone en +10 %.", "\"Hard\" difficulty sets it to +10%."));
            });
        },
        |ui, op| {
            bloque(ui, tx("Combates importantes", "Important battles"), |ui| {
                nota(ui, tx("Líderes de gimnasio, rival, Alto Mando y campeón.", "Gym leaders, rival, Elite Four and champion."));
                ui.checkbox(&mut op.entr_tam_importantes, tx("Elegir cuántos Pokémon lleva cada uno", "Choose how many Pokémon each one has"));
                ui.add_enabled_ui(op.entr_tam_importantes, |ui| {
                    let editable = op.dificultad == Dificultad::Personalizada;
                    if !editable {
                        nota(ui, tx("Los pone la dificultad elegida (pestaña «Dificultad»); con «Personalizada» se pueden cambiar.", "Set by the chosen difficulty (\"Difficulty\" tab); with \"Custom\" they can be changed."));
                    }
                    egui::CollapsingHeader::new(tx("Pokémon por combate", "Pokémon per battle")).id_salt("tam_combates").show(ui, |ui| {
                        ui.add_enabled_ui(editable, |ui| {
                            egui::Grid::new("grid_tam_combates").striped(true).spacing(vec2(14.0, 3.0)).show(ui, |ui| {
                                for (k, c) in COMBATES.iter().enumerate() {
                                    ui.label(tx(c.es, c.en));
                                    ui.add(egui::DragValue::new(&mut op.entr_tam[k]).range(1..=6).speed(0.05));
                                    ui.end_row();
                                }
                            });
                        });
                    });
                    nota(ui, tx("Si el combate tiene más Pokémon, se quitan los primeros (el más fuerte se queda); si tiene menos, se añaden de su nivel.", "If the battle has more Pokémon, the first ones are removed (the strongest stays); if fewer, some of its level are added."));
                });
                ui.checkbox(&mut op.entr_objetos, tx("Objetos competitivos que les convengan", "Competitive held items that suit them"));
                nota(
                    ui,
                    tx(
                        "Baya que reduce un ataque si tiene una debilidad x4, Mineral Evolutivo si aún evoluciona, Cinta o Gafas Elección según ataque físico o especial, Vidasfera, Banda Focus, Restos, Chaleco Asalto... Sin repetir objeto en el equipo y sin quitar las megapiedras.",
                        "A resist berry for a 4x weakness, Eviolite if it can still evolve, Choice Band or Specs for physical or special attackers, Life Orb, Focus Sash, Leftovers, Assault Vest... No repeated items in a team and megastones are kept.",
                    ),
                );
            });
            bloque(ui, tx("Mochila", "Bag"), |ui| {
                ui.add_enabled_ui(juego != Some(Juego::Negro2), |ui| {
                    ui.checkbox(&mut op.mochila_entrenadores, tx("Mochila contra entrenadores en modo Normal y Reto", "Bag in Trainer battles on Normal and Challenge Mode"));
                });
                nota(
                    ui,
                    tx(
                        "Boundless solo deja usar la Mochila contra entrenadores en modo Fácil. Con esta opción se puede usar en cualquier modo, como en Negro 2. Solo en Boundless.",
                        "Boundless only lets you use the Bag in Trainer battles on Easy Mode. With this option it works on any mode, like in Black 2. Boundless only.",
                    ),
                );
            });
        },
    );
}

fn salvajes(ui: &mut egui::Ui, op: &mut Opciones) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Pokémon salvajes", "Wild Pokémon"), |ui| {
                ui.radio_value(&mut op.salvajes, ModoSalvajes::SinCambios, tx("Sin cambios", "Unchanged"));
                ui.radio_value(&mut op.salvajes, ModoSalvajes::Aleatorio, tx("Totalmente aleatorios", "Fully random"));
                ui.radio_value(&mut op.salvajes, ModoSalvajes::UnoAUnoZona, tx("Cada especie cambia por otra dentro de cada zona", "Each species is swapped for another within each area"));
                ui.radio_value(&mut op.salvajes, ModoSalvajes::UnoAUnoGlobal, tx("Cada especie cambia por la misma en todo el juego", "Each species is swapped for the same one everywhere"));
                if op.salvajes == ModoSalvajes::UnoAUnoGlobal {
                    nota(ui, tx("En este modo no se aplica el escalado de dificultad a los salvajes.", "Difficulty scaling doesn't apply to wild Pokémon in this mode."));
                }
            });
        },
        |ui, op| {
            bloque(ui, tx("Restricciones", "Restrictions"), |ui| {
                ui.add_enabled_ui(op.salvajes != ModoSalvajes::SinCambios, |ui| {
                    ui.checkbox(&mut op.salv_similar, tx("Parecidos en fuerza al original (estadísticas base ±10 %)", "Similar strength to the original (base stats ±10%)"));
                    ui.checkbox(&mut op.salv_sin_legendarios, tx("Sin legendarios ni singulares en las rutas", "No legendaries or mythicals in the wild"));
                });
            });
            bloque(ui, tx("Niveles", "Levels"), |ui| {
                porcentaje(ui, tx("Cambiar niveles de los salvajes", "Change wild levels"), &mut op.salv_nivel_pct);
            });
        },
    );
}

fn objetos(ui: &mut egui::Ui, op: &mut Opciones, juego: Option<Juego>) {
    columnas(
        ui,
        op,
        |ui, op| {
            bloque(ui, tx("Objetos del suelo", "Field items"), |ui| {
                nota(ui, tx("Los objetos que se ven en el mapa y los ocultos (los que encuentras con el Zahorí).", "Visible items on the map and hidden ones (found with the Dowsing MCHN)."));
                modo3(ui, &mut op.objetos_suelo);
                ui.add_enabled_ui(op.objetos_suelo != Modo3::SinCambios, |ui| {
                    ui.checkbox(&mut op.obj_sin_malos, tx("Sin objetos inútiles (Parches, Fósiles, Abonos...)", "No bad items (Shards, Fossils, Mulch...)"));
                });
                ui.checkbox(&mut op.obj_mezclar_mt, tx("Mezclar las MT entre ellas (siguen siendo MT)", "Shuffle TMs among themselves (they stay TMs)"));
                ui.add_enabled_ui(op.objetos_suelo != Modo3::SinCambios && juego != Some(Juego::Negro2), |ui| {
                    ui.checkbox(&mut op.obj_megapiedras, tx("También pueden salir megapiedras", "Megastones can appear too"));
                    ui.add_enabled_ui(op.obj_megapiedras && op.objetos_suelo == Modo3::Aleatorio, |ui| {
                        deslizador_u8(ui, tx("Probabilidad de megapiedra", "Megastone chance"), &mut op.obj_mega_pct, 1..=100, " %");
                    });
                });
                nota(
                    ui,
                    tx(
                        "Con «Aleatorio», cada objeto del suelo tiene esa probabilidad de ser una megapiedra (con un 3 %, unas 15 de los 527 objetos que cambian) y las megapiedras originales se quedan donde estaban; con «Mezclar», las megapiedras entran en la mezcla. Solo en Boundless (Negro 2 no tiene megapiedras).",
                        "With \"Random\", each field item has that chance of being a megastone (at 3%, about 15 of the 527 items that change) and the original megastones stay where they were; with \"Shuffle\", megastones join the shuffle. Boundless only (Black 2 has no megastones).",
                    ),
                );
                ui.add_enabled_ui(op.objetos_suelo == Modo3::Aleatorio, |ui| {
                    ui.checkbox(&mut op.obj_mts, tx("También pueden salir MT", "TMs can appear too"));
                    ui.add_enabled_ui(op.obj_mts, |ui| {
                        deslizador_u8(ui, tx("Probabilidad de MT", "TM chance"), &mut op.obj_mt_pct, 1..=100, " %");
                    });
                });
                nota(
                    ui,
                    tx(
                        "Solo con «Aleatorio». Las MT y megapiedras nuevas nunca se repiten: no sale ninguna que ya esté en el suelo ni dos veces la misma. Si se acaban, el resto son objetos normales.",
                        "\"Random\" only. New TMs and megastones never repeat: none that is already on the ground and never the same one twice. If they run out, the rest are normal items.",
                    ),
                );
                nota(ui, tx("El Orbe Pase y los objetos clave no cambian.", "The Pass Orb and key items don't change."));
            });
        },
        |ui, op| {
            bloque(ui, tx("Objetos que dan los NPC", "Items from NPCs"), |ui| {
                modo3(ui, &mut op.objetos_npc);
                nota(
                    ui,
                    tx(
                        "Lo que te regala la gente (pociones, bayas, Balls, objetos equipables...). No cambian los objetos clave, las MT y MO, las megapiedras, los fósiles, las primeras Poké Balls ni nada que pida algún evento. Los que dan varias unidades se cambian por pociones, bayas o Balls.",
                        "What people give you (potions, berries, Balls, held items...). Key items, TMs and HMs, megastones, fossils, the first Poké Balls and anything an event asks for don't change. Gifts of several units are swapped for potions, berries or Balls.",
                    ),
                );
                nota(ui, tx("El diálogo del NPC puede seguir hablando del objeto original; el aviso de «obtenido» dice el de verdad.", "The NPC may still talk about the original item; the \"obtained\" message shows the real one."));
            });
            bloque(ui, tx("Objetos de los Pokémon salvajes", "Wild Pokémon held items"), |ui| {
                ui.checkbox(&mut op.objetos_salvajes, tx("Objetos aleatorios", "Random held items"));
                nota(ui, tx("Solo en las especies que ya llevaban algún objeto.", "Only on species that already held an item."));
            });
            bloque(ui, tx("Tiendas", "Shops"), |ui| {
                ui.checkbox(&mut op.tiendas, tx("Objetos aleatorios en el segundo dependiente de cada Centro Pokémon", "Random items at the second clerk of each Pokémon Center"));
                ui.checkbox(&mut op.tiendas_mt, tx("También los que venden MT (venden otras MT)", "Also the ones that sell TMs (they sell other TMs)"));
                nota(
                    ui,
                    tx(
                        "Cada tienda vende el mismo número de objetos que antes, sin repetir y sin Master Ball ni Caramelos Raros. El dependiente principal (Poké Balls, Pociones...) y las demás tiendas no cambian.",
                        "Each shop sells the same number of items as before, with no repeats and no Master Ball or Rare Candy. The main clerk (Poké Balls, Potions...) and other shops don't change.",
                    ),
                );
            });
        },
    );
}

fn nombre_tramo(t: usize) -> String {
    match t {
        0 => tx("Sin medallas", "No badges").into(),
        1 => tx("1 medalla", "1 badge").into(),
        8 => tx("8 medallas y Liga", "8 badges and League").into(),
        n => tf!("{n} medallas", "{n} badges"),
    }
}

/// Nivel extra de los entrenadores en el modo difícil
const NIVEL_DIFICIL: i32 = 10;

/// Con «Normal» y «Difícil» los valores del escalado son los del preajuste.
fn aplicar_dificultad(op: &mut Opciones) {
    match op.dificultad {
        Dificultad::Normal => {
            op.escalado.tomar_valores(&Escalado::default());
            op.entr_tam = tam_combates(Dificultad::Normal);
        }
        Dificultad::Dificil => {
            op.escalado.tomar_valores(&Escalado::dificil());
            op.entr_tam = tam_combates(Dificultad::Dificil);
        }
        Dificultad::Personalizada => {}
    }
}

fn dificultad(ui: &mut egui::Ui, op: &mut Opciones, ases: Option<[u8; 8]>) {
    bloque(ui, tx("Dificultad", "Difficulty"), |ui| {
        fila(ui, |ui| {
            let antes = op.dificultad;
            ui.radio_value(&mut op.dificultad, Dificultad::Normal, tx("Normal", "Normal"));
            ui.radio_value(&mut op.dificultad, Dificultad::Dificil, tx("Difícil", "Hard"));
            ui.radio_value(&mut op.dificultad, Dificultad::Personalizada, tx("Personalizada", "Custom"));
            if antes != op.dificultad {
                match op.dificultad {
                    Dificultad::Normal => op.entr_nivel_pct = 0,
                    Dificultad::Dificil => op.entr_nivel_pct = NIVEL_DIFICIL,
                    Dificultad::Personalizada => {}
                }
                aplicar_dificultad(op);
            }
        });
        nota(
            ui,
            match op.dificultad {
                Dificultad::Normal => tx(
                    "Normal: ataques de hasta 60 de potencia hasta la 2.ª medalla, que luego suben poco a poco; solo evoluciones finales desde la 5.ª medalla. Combates importantes con 4 Pokémon hasta el 1.er gimnasio, 5 hasta el 2.º y luego 6 (el 1.er combate con el rival, con 1).",
                    "Normal: moves up to 60 power until the 2nd badge, then rising bit by bit; fully evolved only from the 5th badge. Important battles with 4 Pokémon up to the 1st gym, 5 up to the 2nd and 6 after that (the 1st rival battle with 1).",
                ),
                Dificultad::Dificil => tx(
                    "Difícil: Pokémon más fuertes desde antes, solo evoluciones finales desde la 4.ª medalla, ataques algo más potentes al principio, entrenadores un 10 % más altos de nivel y combates importantes con 5 Pokémon hasta el 1.er gimnasio y 6 desde ahí (el 1.er combate con el rival, con 1).",
                    "Hard: stronger Pokémon earlier, fully evolved only from the 4th badge, slightly stronger moves early on, trainers 10% higher level and important battles with 5 Pokémon up to the 1st gym and 6 from then on (the 1st rival battle with 1).",
                ),
                Dificultad::Personalizada => tx("Personalizada: todos los valores de abajo se pueden cambiar.", "Custom: every value below can be changed."),
            },
        );
    });
    let editable = op.dificultad == Dificultad::Personalizada;
    let esc = &mut op.escalado;
    bloque(ui, tx("Escalado según las medallas", "Scaling by badges"), |ui| {
        ui.checkbox(&mut esc.activo, RichText::new(tx("Escalado de dificultad según las medallas", "Difficulty scaling by badges")).strong());
        nota(
            ui,
            tx(
                "Cada combate, hueco de Pokémon salvaje y movimiento aprendido se sitúa en un tramo según su nivel, comparado con el del Pokémon más fuerte de cada líder. En cada tramo solo salen Pokémon cuya suma de estadísticas base esté entre el mínimo y el máximo, y los ataques que se aprenden no pasan de la potencia máxima.",
                "Each battle, wild slot and learned move is placed in a stage by its level, compared to each leader's strongest Pokémon. In each stage only Pokémon whose base stat total is between the minimum and maximum appear, and learned moves don't go over the max power.",
            ),
        );
        ui.add_enabled_ui(esc.activo, |ui| {
            fila(ui, |ui| {
                ui.checkbox(&mut esc.a_salvajes, tx("Aplicar a los salvajes", "Apply to wild Pokémon"));
                ui.checkbox(&mut esc.a_entrenadores, tx("Aplicar a los entrenadores", "Apply to trainers"));
            });
            ui.add_space(6.0);
            if !editable {
                nota(ui, tx("Elige «Personalizada» para cambiar la tabla.", "Choose \"Custom\" to change the table."));
            }
            ui.add_enabled_ui(editable, |ui| {
                ancha(ui, "ancha_tramos", |ui| {
                    egui::Grid::new("tabla_tramos").striped(true).spacing(vec2(18.0, 4.0)).show(ui, |ui| {
                        ui.label(RichText::new(tx("Tramo", "Stage")).strong());
                        ui.label(RichText::new(tx("Hasta nivel", "Up to level")).strong());
                        ui.label(RichText::new(tx("Estadísticas mín.", "Min. stats")).strong());
                        ui.label(RichText::new(tx("Estadísticas máx.", "Max. stats")).strong());
                        ui.label(RichText::new(tx("Potencia máx. de ataques", "Max. move power")).strong());
                        ui.end_row();
                        for t in 0..TRAMOS {
                            ui.label(nombre_tramo(t));
                            let hasta = match ases {
                                Some(a) if t < 8 && a[t] > 0 => a[t].to_string(),
                                Some(_) if t == 8 => "100".into(),
                                _ => "-".into(),
                            };
                            ui.label(RichText::new(hasta).color(TEXTO_SUAVE()));
                            ui.add(egui::DragValue::new(&mut esc.ebs_min[t]).range(0..=999).speed(5));
                            ui.add(egui::DragValue::new(&mut esc.ebs_max[t]).range(0..=999).speed(5));
                            if esc.ebs_min[t] > esc.ebs_max[t] {
                                esc.ebs_min[t] = esc.ebs_max[t];
                            }
                            ui.horizontal(|ui| {
                                let mut libre = esc.potencia[t] >= POTENCIA_LIBRE;
                                if libre {
                                    ui.add_enabled_ui(false, |ui| ui.add_sized([44.0, 20.0], egui::DragValue::new(&mut 0u8).custom_formatter(|_, _| "-".into())));
                                } else {
                                    ui.add_sized([44.0, 20.0], egui::DragValue::new(&mut esc.potencia[t]).range(10..=250).speed(1));
                                }
                                if ui.checkbox(&mut libre, tx("sin límite", "no limit")).changed() {
                                    esc.potencia[t] = if libre {
                                        POTENCIA_LIBRE
                                    } else {
                                        // Lo mismo que el tramo anterior (o 60)
                                        (0..t).rev().map(|k| esc.potencia[k]).find(|&p| p < POTENCIA_LIBRE).unwrap_or(60)
                                    };
                                }
                            });
                            ui.end_row();
                        }
                    });
                });
                nota(ui, tx("Referencias: Caterpie 195, Metapod 205, Fletchinder 382, Lucario 525, Garchomp 600. 999 = sin límite.", "Reference: Caterpie 195, Metapod 205, Fletchinder 382, Lucario 525, Garchomp 600. 999 = no limit."));
                nota(ui, tx("Potencia: Pistola Agua 40, Placaje 50, Mordisco 60, Rayo 90, Hidrobomba 110.", "Power: Water Gun 40, Tackle 50, Bite 60, Thunderbolt 90, Hydro Pump 110."));
                ui.add_space(8.0);
                fila(ui, |ui| {
                    ui.label(tx("Solo evoluciones finales desde", "Fully evolved only from"));
                    let mut v = esc.final_desde.min(TRAMOS);
                    egui::ComboBox::from_id_salt("final_desde")
                        .selected_text(if v >= TRAMOS { tx("Nunca", "Never").to_string() } else { nombre_tramo(v) })
                        .show_ui(ui, |ui| {
                            for t in 0..TRAMOS {
                                ui.selectable_value(&mut v, t, nombre_tramo(t));
                            }
                            ui.selectable_value(&mut v, TRAMOS, tx("Nunca", "Never"));
                        });
                    esc.final_desde = v;
                });
                ui.add_space(6.0);
                fila(ui, |ui| {
                    if ui.button(tx("Copiar valores de Normal", "Copy Normal values")).clicked() {
                        esc.tomar_valores(&Escalado::default());
                    }
                    if ui.button(tx("Copiar valores de Difícil", "Copy Hard values")).clicked() {
                        esc.tomar_valores(&Escalado::dificil());
                    }
                });
            });
        });
    });
}
