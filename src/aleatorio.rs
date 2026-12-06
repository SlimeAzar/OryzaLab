//! Página «Randomizer»: cargar una ROM (.nds), elegir opciones y guardar una
//! ROM nueva aleatorizada. La ROM no se guarda en memoria: se lee al cargarla
//! (para mostrar qué juego es) y otra vez al aleatorizar, en segundo plano.

use crate::widgets::*;
use boundless::random::{aleatorizar, leer_info, Escalado, InfoRom, Juego, Modo3, ModoMovs, ModoMt, ModoSalvajes, Opciones, TRAMOS};
use boundless::rom::Nds;
use boundless::{i18n::tx, tf};
use eframe::egui::{self, vec2, CornerRadius, RichText, Stroke};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sub {
    Pokemon,
    Movimientos,
    Entrenadores,
    Salvajes,
    Escalado,
}

pub struct EstadoRandom {
    ruta: Option<PathBuf>,
    info: Option<InfoRom>,
    op: Opciones,
    semilla: String,
    sub: Sub,
    carga: Option<Receiver<Result<(PathBuf, InfoRom), String>>>,
    trabajo: Option<Receiver<Result<(PathBuf, PathBuf), String>>>,
    /// Último resultado: (correcto, texto)
    mensaje: Option<(bool, String)>,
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
        EstadoRandom { ruta: None, info: None, op, semilla: semilla_nueva(), sub: Sub::Pokemon, carga: None, trabajo: None, mensaje: None }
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
        std::thread::spawn(move || {
            let r = std::fs::read(&ruta)
                .map_err(|e| tf!("No se pudo leer la ROM: {e}", "Couldn't read the ROM: {e}"))
                .and_then(Nds::abrir)
                .and_then(|nds| leer_info(&nds))
                .map(|info| (ruta, info));
            let _ = tx_.send(r);
        });
        self.carga = Some(rx);
        self.mensaje = None;
    }

    fn dialogo_abrir(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter(tx("ROM de DS (.nds)", "DS ROM (.nds)"), &["nds"]).add_filter(tx("Todos", "All"), &["*"]);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.pick_file() {
            self.cargar(r);
        }
    }

    fn dialogo_guardar(&mut self, nacional: &[u16]) {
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
        if misma_ruta(&salida, &origen) {
            self.mensaje = Some((false, tx("Elige otro nombre: la ROM original no se sobrescribe.", "Pick another name: the original ROM is never overwritten.").into()));
            return;
        }
        let op = self.op.clone();
        let semilla = semilla_num(&self.semilla);
        let nacional = nacional.to_vec();
        let (tx_, rx) = channel();
        std::thread::spawn(move || {
            let r = (|| -> Result<(PathBuf, PathBuf), String> {
                let datos = std::fs::read(&origen).map_err(|e| tf!("No se pudo leer la ROM: {e}", "Couldn't read the ROM: {e}"))?;
                let mut nds = Nds::abrir(datos)?;
                let log = aleatorizar(&mut nds, &op, semilla, &nacional)?;
                std::fs::write(&salida, &nds.datos).map_err(|e| tf!("No se pudo guardar la ROM: {e}", "Couldn't save the ROM: {e}"))?;
                let ruta_log = salida.with_extension("txt");
                std::fs::write(&ruta_log, log).map_err(|e| tf!("No se pudo guardar el registro: {e}", "Couldn't save the log: {e}"))?;
                Ok((salida, ruta_log))
            })();
            let _ = tx_.send(r);
        });
        self.trabajo = Some(rx);
        self.mensaje = None;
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
                    self.mensaje = Some((true, tf!("Guardada «{}» (registro de cambios en «{}»).", "Saved \"{}\" (change log in \"{}\").", n(&rom), n(&log))));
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

    pub fn ui(&mut self, ui: &mut egui::Ui, nacional: &[u16]) {
        self.recibir(ui.ctx());
        ui.horizontal(|ui| {
            ui.label(RichText::new("Randomizer").size(24.0).strong());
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
                    ui.label(RichText::new(tx("Abre una ROM o arrástrala a la ventana.", "Open a ROM or drag it onto the window.")).color(TEXTO_SUAVE()));
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(tx("Semilla", "Seed"));
                ui.add(egui::TextEdit::singleline(&mut self.semilla).desired_width(140.0));
                if boton(ui, Glifo::Dados, "").on_hover_text(tx("Semilla nueva", "New seed")).clicked() {
                    self.semilla = semilla_nueva();
                }
                ui.label(RichText::new(tx("Con la misma semilla y opciones sale la misma ROM.", "The same seed and options give the same ROM.")).small().color(TEXTO_SUAVE()));
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let listo = self.info.is_some() && !self.ocupado();
                let r = ui.add_enabled_ui(listo, |ui| boton_color(ui, Glifo::Guardar, tx("Aleatorizar y guardar...", "Randomize and save..."), ACENTO())).inner;
                if r.clicked() && listo {
                    self.dialogo_guardar(nacional);
                }
                if self.trabajo.is_some() {
                    ui.spinner();
                    ui.label(tx("Aleatorizando...", "Randomizing..."));
                } else if let Some((ok, m)) = &self.mensaje {
                    ui.label(RichText::new(m).color(if *ok { OK() } else { ERROR() }));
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
        ui.add_space(8.0);
        // --- Subpestañas ---
        ui.horizontal(|ui| {
            for (s, t) in [
                (Sub::Pokemon, "Pokémon"),
                (Sub::Movimientos, tx("Movimientos", "Moves")),
                (Sub::Entrenadores, tx("Entrenadores", "Trainers")),
                (Sub::Salvajes, tx("Salvajes", "Wild Pokémon")),
                (Sub::Escalado, tx("Escalado de dificultad", "Difficulty scaling")),
            ] {
                let sel = self.sub == s;
                let b = egui::Button::new(RichText::new(t).color(if sel { TEXTO() } else { TEXTO_SUAVE() }).strong())
                    .fill(if sel { ACENTO_SUAVE() } else { TARJETA() })
                    .stroke(Stroke::new(1.0, BORDE()))
                    .corner_radius(CornerRadius::same(6));
                if ui.add(b).clicked() {
                    self.sub = s;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tx("Restaurar opciones", "Reset options")).clicked() {
                    self.op = EstadoRandom::default().op;
                }
            });
        });
        ui.add_space(6.0);
        let juego = self.info.as_ref().map(|i| i.juego);
        let ases = self.info.as_ref().map(|i| i.ases_lideres);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            marco(ui, |ui| {
                ui.set_width(ui.available_width());
                let op = &mut self.op;
                match self.sub {
                    Sub::Pokemon => pokemon(ui, op),
                    Sub::Movimientos => movimientos(ui, op),
                    Sub::Entrenadores => entrenadores(ui, op, juego),
                    Sub::Salvajes => salvajes(ui, op),
                    Sub::Escalado => escalado(ui, op, ases),
                }
            });
        });
    }
}

fn misma_ruta(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn nota(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).small().color(TEXTO_SUAVE()));
}

fn modo3(ui: &mut egui::Ui, v: &mut Modo3) {
    ui.horizontal(|ui| {
        ui.radio_value(v, Modo3::SinCambios, tx("Sin cambios", "Unchanged"));
        ui.radio_value(v, Modo3::Mezclar, tx("Mezclar", "Shuffle"));
        ui.radio_value(v, Modo3::Aleatorio, tx("Aleatorio", "Random"));
    });
}

fn pokemon(ui: &mut egui::Ui, op: &mut Opciones) {
    titulo_seccion(ui, tx("Estadísticas base", "Base stats"));
    modo3(ui, &mut op.estadisticas);
    nota(ui, tx("«Mezclar» reparte las mismas estadísticas en otro orden; «Aleatorio» las rehace con el mismo total.", "\"Shuffle\" reorders the same stats; \"Random\" rebuilds them keeping the total."));
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Tipos", "Types"));
    ui.horizontal(|ui| {
        ui.radio_value(&mut op.tipos, Modo3::SinCambios, tx("Sin cambios", "Unchanged"));
        ui.radio_value(&mut op.tipos, Modo3::Aleatorio, tx("Aleatorios", "Random"));
    });
    if op.tipos == Modo3::Mezclar {
        op.tipos = Modo3::Aleatorio;
    }
    ui.checkbox(&mut op.tipos_seguir_evos, tx("Las evoluciones mantienen el tipo de su preevolución", "Evolutions keep their pre-evolution's type"));
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Habilidades", "Abilities"));
    ui.checkbox(&mut op.habilidades, tx("Habilidades aleatorias", "Random abilities"));
    ui.add_enabled_ui(op.habilidades, |ui| {
        ui.checkbox(&mut op.habilidades_seguir_evos, tx("Las evoluciones mantienen las habilidades", "Evolutions keep the abilities"));
        ui.checkbox(&mut op.sin_superguarda, tx("Sin Superguarda", "No Wonder Guard"));
    });
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Otros", "Other"));
    ui.horizontal(|ui| {
        ui.label(tx("Ratio de captura mínimo", "Minimum catch rate"));
        ui.add(egui::Slider::new(&mut op.ratio_captura_min, 0..=255));
    });
    nota(ui, tx("0 = sin cambios; 255 = todos se capturan igual de fácil.", "0 = unchanged; 255 = everything is as easy to catch."));
    ui.add_space(4.0);
    ui.label(tx("Compatibilidad con MT y MO", "TM and HM compatibility"));
    ui.horizontal(|ui| {
        ui.radio_value(&mut op.mt_compat, ModoMt::SinCambios, tx("Sin cambios", "Unchanged"));
        ui.radio_value(&mut op.mt_compat, ModoMt::Aleatoria, tx("Aleatoria", "Random"));
        ui.radio_value(&mut op.mt_compat, ModoMt::Total, tx("Todos aprenden todas", "Full compatibility"));
    });
}

fn movimientos(ui: &mut egui::Ui, op: &mut Opciones) {
    titulo_seccion(ui, tx("Movimientos que aprenden al subir de nivel", "Level-up moves"));
    ui.horizontal(|ui| {
        ui.radio_value(&mut op.aprendizaje, ModoMovs::SinCambios, tx("Sin cambios", "Unchanged"));
        ui.radio_value(&mut op.aprendizaje, ModoMovs::MismoTipo, tx("Aleatorios, preferir su tipo", "Random, prefer own type"));
        ui.radio_value(&mut op.aprendizaje, ModoMovs::Aleatorio, tx("Totalmente aleatorios", "Fully random"));
    });
    ui.add_enabled_ui(op.aprendizaje == ModoMovs::MismoTipo, |ui| {
        ui.horizontal(|ui| {
            ui.label(tx("Probabilidad de que sean de su tipo (STAB)", "Chance of being its own type (STAB)"));
            ui.add(egui::Slider::new(&mut op.prob_stab, 0..=100).suffix(" %"));
        });
    });
    nota(ui, tx("Con un 60 %, más o menos 6 de cada 10 movimientos aleatorios serán de uno de los tipos del Pokémon.", "At 60%, about 6 in 10 random moves will match one of the Pokémon's types."));
    ui.checkbox(&mut op.sin_movs_rotos, tx("Sin movimientos de daño fijo ni de KO directo (Bomba Sónica, Furia Dragón, Guillotina...)", "No fixed-damage or OHKO moves (Sonic Boom, Dragon Rage, Guillotine...)"));
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Datos de los movimientos", "Move data"));
    ui.checkbox(&mut op.movs_potencia, tx("Potencia aleatoria", "Random power"));
    ui.checkbox(&mut op.movs_precision, tx("Precisión aleatoria", "Random accuracy"));
    ui.checkbox(&mut op.movs_pp, tx("PP aleatorios", "Random PP"));
    ui.checkbox(&mut op.movs_tipo, tx("Tipo aleatorio", "Random type"));
    nota(ui, tx("Solo cambian los movimientos que hacen daño.", "Only damaging moves change."));
}

fn porcentaje(ui: &mut egui::Ui, texto: &str, v: &mut i32) {
    ui.horizontal(|ui| {
        ui.label(texto);
        ui.add(egui::Slider::new(v, -50..=100).suffix(" %"));
    });
}

fn entrenadores(ui: &mut egui::Ui, op: &mut Opciones, juego: Option<Juego>) {
    titulo_seccion(ui, tx("Pokémon de los entrenadores", "Trainer Pokémon"));
    ui.checkbox(&mut op.entrenadores, tx("Aleatorizar los Pokémon de los entrenadores", "Randomize trainer Pokémon"));
    ui.add_enabled_ui(op.entrenadores, |ui| {
        ui.checkbox(&mut op.entr_similar, tx("Parecidos en fuerza al original (estadísticas base ±10 %)", "Similar strength to the original (base stats ±10%)"));
        ui.checkbox(&mut op.entr_megas, tx("Quien tenga megaevolución recibe otro Pokémon que también megaevolucione", "Trainers with a Mega Evolution get another Pokémon that can Mega Evolve"));
        if juego == Some(Juego::Negro2) {
            nota(ui, tx("(Negro 2 no tiene megaevoluciones: solo afecta a Boundless.)", "(Black 2 has no Mega Evolutions: only affects Boundless.)"));
        }
    });
    ui.checkbox(&mut op.entr_sin_legendarios, tx("Sin legendarios ni singulares", "No legendaries or mythicals"));
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Combates importantes", "Important battles"));
    nota(ui, tx("Líderes de gimnasio, rival, Alto Mando y campeón.", "Gym leaders, rival, Elite Four and champion."));
    ui.checkbox(&mut op.entr_seis_importantes, tx("Siempre con 6 Pokémon", "Always 6 Pokémon"));
    ui.checkbox(&mut op.entr_objetos, tx("Objetos competitivos que les convengan", "Competitive held items that suit them"));
    nota(
        ui,
        tx(
            "Baya que reduce un ataque si tiene una debilidad x4, Mineral Evolutivo si aún evoluciona, Cinta o Gafas Elección según ataque físico o especial, Vidasfera, Banda Focus, Restos, Chaleco Asalto... Sin repetir objeto en el equipo y sin quitar las megapiedras.",
            "A resist berry for a 4x weakness, Eviolite if it can still evolve, Choice Band or Specs for physical or special attackers, Life Orb, Focus Sash, Leftovers, Assault Vest... No repeated items in a team and megastones are kept.",
        ),
    );
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Niveles", "Levels"));
    porcentaje(ui, tx("Cambiar niveles de los entrenadores", "Change trainer levels"), &mut op.entr_nivel_pct);
}

fn salvajes(ui: &mut egui::Ui, op: &mut Opciones) {
    titulo_seccion(ui, tx("Pokémon salvajes", "Wild Pokémon"));
    ui.radio_value(&mut op.salvajes, ModoSalvajes::SinCambios, tx("Sin cambios", "Unchanged"));
    ui.radio_value(&mut op.salvajes, ModoSalvajes::Aleatorio, tx("Totalmente aleatorios", "Fully random"));
    ui.radio_value(&mut op.salvajes, ModoSalvajes::UnoAUnoZona, tx("Cada especie cambia por otra dentro de cada zona", "Each species is swapped for another within each area"));
    ui.radio_value(&mut op.salvajes, ModoSalvajes::UnoAUnoGlobal, tx("Cada especie cambia por la misma en todo el juego", "Each species is swapped for the same one everywhere"));
    ui.add_enabled_ui(op.salvajes != ModoSalvajes::SinCambios, |ui| {
        ui.checkbox(&mut op.salv_similar, tx("Parecidos en fuerza al original (estadísticas base ±10 %)", "Similar strength to the original (base stats ±10%)"));
        ui.checkbox(&mut op.salv_sin_legendarios, tx("Sin legendarios ni singulares en las rutas", "No legendaries or mythicals in the wild"));
    });
    if op.salvajes == ModoSalvajes::UnoAUnoGlobal {
        nota(ui, tx("En este modo no se aplica el escalado de dificultad a los salvajes.", "Difficulty scaling doesn't apply to wild Pokémon in this mode."));
    }
    ui.add_space(8.0);
    titulo_seccion(ui, tx("Niveles", "Levels"));
    porcentaje(ui, tx("Cambiar niveles de los salvajes", "Change wild levels"), &mut op.salv_nivel_pct);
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

fn escalado(ui: &mut egui::Ui, op: &mut Opciones, ases: Option<[u8; 8]>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(tx("Dificultad", "Difficulty")).strong());
        let normal = op.escalado == Escalado::default() && op.entr_nivel_pct == 0;
        let dificil = op.escalado == Escalado::dificil() && op.entr_nivel_pct == NIVEL_DIFICIL;
        if ui.selectable_label(normal, tx("Normal", "Normal")).clicked() {
            op.escalado = Escalado::default();
            op.entr_nivel_pct = 0;
        }
        if ui.selectable_label(dificil, tx("Difícil", "Hard")).clicked() {
            op.escalado = Escalado::dificil();
            op.entr_nivel_pct = NIVEL_DIFICIL;
        }
        if !normal && !dificil {
            ui.label(RichText::new(tx("(personalizada)", "(custom)")).color(TEXTO_SUAVE()));
        }
    });
    nota(
        ui,
        tx(
            "Difícil: Pokémon más fuertes desde antes, solo evoluciones finales desde la 4.ª medalla, ataques de hasta 70 de potencia antes del 1.er líder y entrenadores un 10 % más altos de nivel. Todo se puede ajustar después.",
            "Hard: stronger Pokémon earlier, fully evolved only from the 4th badge, moves up to 70 power before the 1st leader and trainers 10% higher level. Everything can be tweaked afterwards.",
        ),
    );
    ui.add_space(6.0);
    let esc = &mut op.escalado;
    ui.checkbox(&mut esc.activo, RichText::new(tx("Escalado de dificultad según las medallas", "Difficulty scaling by badges")).strong());
    nota(
        ui,
        tx(
            "Cada combate y cada hueco de Pokémon salvaje se sitúa en un tramo según su nivel, comparado con el del Pokémon más fuerte de cada líder. En cada tramo solo salen Pokémon cuya suma de estadísticas base esté entre el mínimo y el máximo.",
            "Each battle and wild slot is placed in a stage by its level, compared to each leader's strongest Pokémon. In each stage only Pokémon whose base stat total is between the minimum and maximum appear.",
        ),
    );
    ui.add_enabled_ui(esc.activo, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut esc.a_salvajes, tx("Aplicar a los salvajes", "Apply to wild Pokémon"));
            ui.checkbox(&mut esc.a_entrenadores, tx("Aplicar a los entrenadores", "Apply to trainers"));
        });
        ui.add_space(6.0);
        egui::Grid::new("tabla_tramos").striped(true).spacing(vec2(18.0, 4.0)).show(ui, |ui| {
            ui.label(RichText::new(tx("Tramo", "Stage")).strong());
            ui.label(RichText::new(tx("Hasta nivel", "Up to level")).strong());
            ui.label(RichText::new(tx("Estadísticas mín.", "Min. stats")).strong());
            ui.label(RichText::new(tx("Estadísticas máx.", "Max. stats")).strong());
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
                ui.end_row();
            }
        });
        nota(ui, tx("Referencias: Fletchinder 382, Caterpie 195, Metapod 205, Lucario 525, Garchomp 600. 999 = sin límite.", "Reference: Fletchinder 382, Caterpie 195, Metapod 205, Lucario 525, Garchomp 600. 999 = no limit."));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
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
        ui.horizontal(|ui| {
            ui.label(tx("Potencia máxima de los movimientos", "Max move power"));
            ui.add(egui::DragValue::new(&mut esc.potencia_max).range(10..=250).speed(1));
            ui.label(tx("hasta vencer al líder", "until beating leader"));
            let mut v = esc.potencia_hasta.min(8);
            egui::ComboBox::from_id_salt("potencia_hasta")
                .selected_text(if v == 0 { tx("(desactivado)", "(off)").to_string() } else { format!("{v}") })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut v, 0, tx("(desactivado)", "(off)"));
                    for l in 1..=8 {
                        ui.selectable_value(&mut v, l, l.to_string());
                    }
                });
            esc.potencia_hasta = v;
        });
        nota(ui, tx("Afecta a los movimientos que se aprenden hasta el nivel del as de ese líder.", "Affects moves learned up to the level of that leader's ace."));
        ui.add_space(6.0);
        if ui.button(tx("Valores por defecto del escalado", "Default scaling values")).clicked() {
            *esc = Escalado::default();
        }
    });
}
