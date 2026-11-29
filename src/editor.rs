//! Pestañas del editor de un Pokémon.

use crate::widgets::*;
use boundless::datos::{Datos, Idioma};
use boundless::pk5::{Pk5, ORDEN_VISUAL};
use eframe::egui::{self, Color32, RichText};

const NOMBRES_STATS: [&str; 6] = ["PS", "Ataque", "Defensa", "Velocidad", "At. Esp.", "Def. Esp."];

fn fila(ui: &mut egui::Ui, etiqueta: &str) {
    ui.label(RichText::new(etiqueta).color(TEXTO_SUAVE));
}

fn arrastre_u8(ui: &mut egui::Ui, v: &mut u8, min: u8, max: u8) -> bool {
    let mut x = *v as u32;
    let r = ui.add(egui::DragValue::new(&mut x).range(min as u32..=max as u32).speed(0.3));
    if r.changed() {
        *v = x as u8;
        true
    } else {
        false
    }
}

pub fn inicio(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    let ancho = 260.0;
    egui::Grid::new("inicio").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
        // Especie
        fila(ui, "Especie");
        let mut esp = pk.especie();
        let total = datos.num_especies();
        if combo_busqueda(ui, "especie", &mut esp, &n.especies, ancho, &|i| i > 0 && i < total) {
            let nivel = pk.nivel(datos);
            let mote_auto = !pk.tiene_mote();
            pk.set_especie(esp);
            pk.set_forma(0);
            pk.set_exp(datos.exp_para_nivel(esp, nivel));
            if mote_auto {
                pk.set_mote(&Datos::nombre(&n.especies, esp as usize));
            }
        }
        ui.end_row();

        // Forma
        let nformas = datos.personal(pk.especie(), 0).map(|p| p.fc.max(1)).unwrap_or(1);
        fila(ui, "Forma");
        ui.horizontal(|ui| {
            let mut f = pk.forma();
            if arrastre_u8(ui, &mut f, 0, 31) {
                pk.set_forma(f);
            }
            ui.label(RichText::new(format!("(la especie tiene {nformas})")).color(TEXTO_SUAVE).small());
        });
        ui.end_row();

        // Mote
        fila(ui, "Mote");
        ui.horizontal(|ui| {
            let mut con = pk.tiene_mote();
            let mut m = pk.mote();
            let r = ui.add(egui::TextEdit::singleline(&mut m).char_limit(10).desired_width(ancho - 90.0));
            if r.changed() {
                pk.set_mote(&m);
                pk.set_tiene_mote(true);
            }
            if ui.checkbox(&mut con, "con mote").on_hover_text("Si se quita, el nombre vuelve a ser el de la especie").changed() {
                pk.set_tiene_mote(con);
                if !con {
                    pk.set_mote(&Datos::nombre(&n.especies, pk.especie() as usize));
                }
            }
        });
        ui.end_row();

        // Nivel y experiencia
        fila(ui, "Nivel");
        ui.horizontal(|ui| {
            let mut nv = pk.nivel(datos);
            if arrastre_u8(ui, &mut nv, 1, 100) {
                pk.set_exp(datos.exp_para_nivel(pk.especie(), nv));
            }
            ui.label(RichText::new("Exp.").color(TEXTO_SUAVE));
            let mut e = pk.exp();
            let max = datos.exp_para_nivel(pk.especie(), 100);
            if ui.add(egui::DragValue::new(&mut e).range(0..=max).speed(20.0)).changed() {
                pk.set_exp(e);
            }
            if ui.small_button("Nv. 100").clicked() {
                pk.set_exp(max);
            }
        });
        ui.end_row();

        // Naturaleza
        fila(ui, "Naturaleza");
        let mut nat = pk.naturaleza() as u16;
        if combo_busqueda(ui, "naturaleza", &mut nat, &n.naturalezas, ancho, &|_| true) {
            pk.set_naturaleza(nat as u8);
        }
        ui.end_row();

        // Habilidad
        fila(ui, "Habilidad");
        ui.vertical(|ui| {
            let mut h = pk.habilidad();
            if combo_busqueda(ui, "habilidad", &mut h, &n.habilidades, ancho, &|i| i > 0) {
                pk.set_habilidad(h);
            }
            if let Some(p) = datos.personal(pk.especie(), pk.forma()) {
                ui.horizontal_wrapped(|ui| {
                    for (k, et) in ["1", "2", "O"].iter().enumerate() {
                        let id = p.h[k];
                        if id == 0 && k > 0 {
                            continue;
                        }
                        let activo = pk.habilidad() == id;
                        let txt = format!("{et}: {}", Datos::nombre(&n.habilidades, id as usize));
                        let r = ui.selectable_label(activo, RichText::new(txt).small());
                        if r.clicked() {
                            pk.set_habilidad(id);
                            pk.set_habilidad_oculta(k == 2);
                        }
                    }
                });
            }
            if pk.habilidad() > 255 {
                ui.label(RichText::new("Habilidad > 255: se guarda con la ampliación de Boundless").small().color(TEXTO_SUAVE));
            }
        });
        ui.end_row();

        // Objeto
        fila(ui, "Objeto");
        let mut o = pk.objeto();
        if combo_busqueda(ui, "objeto", &mut o, &n.objetos, ancho, &|i| i == 0 || !n.objetos[i].starts_with('?')) {
            pk.set_objeto(o);
        }
        ui.end_row();

        // Sexo
        fila(ui, "Sexo");
        ui.horizontal(|ui| {
            let s = pk.sexo();
            for (v, t) in [(0u8, "♂ Macho"), (1, "♀ Hembra"), (2, "Sin sexo")] {
                if ui.selectable_label(s == v, t).clicked() {
                    pk.set_sexo(v);
                }
            }
            if ui.small_button("Según especie").on_hover_text("Ajusta el sexo al ratio de la especie y al PID").clicked() {
                let s = pk.sexo_por_pid(datos);
                pk.set_sexo(s);
            }
        });
        ui.end_row();

        // Shiny
        fila(ui, "Variocolor");
        ui.horizontal(|ui| {
            let mut sh = pk.es_shiny();
            let color = if sh { ORO } else { Color32::GRAY };
            if ui.checkbox(&mut sh, RichText::new("★ Shiny").color(color)).changed() {
                pk.set_shiny(sh);
            }
        });
        ui.end_row();

        // Amistad
        fila(ui, "Amistad");
        ui.horizontal(|ui| {
            let mut a = pk.amistad();
            if ui.add(egui::Slider::new(&mut a, 0..=255)).changed() {
                pk.set_amistad(a);
            }
            if ui.small_button("Máx.").clicked() {
                pk.set_amistad(255);
            }
        });
        ui.end_row();

        // PID
        fila(ui, "PID");
        ui.horizontal(|ui| {
            let mut t = format!("{:08X}", pk.pid());
            let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(90.0).font(egui::TextStyle::Monospace));
            if r.changed() {
                if let Ok(v) = u32::from_str_radix(t.trim(), 16) {
                    pk.set_pid(v);
                }
            }
            if ui.button("🎲 Nuevo").on_hover_text("PID aleatorio (mantiene shiny si lo era)").clicked() {
                let sh = pk.es_shiny();
                pk.set_pid(boundless::aleatorio());
                pk.set_shiny(sh);
            }
        });
        ui.end_row();

        fila(ui, "Huevo");
        let mut h = pk.es_huevo();
        if ui.checkbox(&mut h, "Es un huevo").changed() {
            pk.set_huevo(h);
        }
        ui.end_row();
    });
}

pub fn movimientos(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    let total = n.movimientos.len();
    for i in 0..4 {
        tarjeta(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}", i + 1)).heading().color(ACENTO));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let mut m = pk.movimiento(i);
                        if combo_busqueda(ui, ("mov", i), &mut m, &n.movimientos, 230.0, &|k| k < total) {
                            pk.set_movimiento(i, m);
                            let pp = pk.pp_maximos(datos, i);
                            pk.set_pp(i, pp);
                        }
                        if let Some(mv) = datos.movimiento(pk.movimiento(i)).filter(|_| pk.movimiento(i) != 0) {
                            insignia_tipo(ui, &Datos::nombre(&n.tipos, mv.tipo as usize), mv.tipo);
                            let cat = ["Físico", "Especial", "Estado"].get(mv.categoria as usize).unwrap_or(&"?");
                            let pot = if mv.potencia > 1 { mv.potencia.to_string() } else { "—".into() };
                            let pre = if mv.precision > 0 && mv.precision <= 100 { format!("{}%", mv.precision) } else { "—".into() };
                            ui.label(RichText::new(format!("{cat} · Pot. {pot} · Prec. {pre}")).small().color(TEXTO_SUAVE));
                        }
                    });
                    ui.horizontal(|ui| {
                        let max = pk.pp_maximos(datos, i);
                        ui.label(RichText::new("PP").color(TEXTO_SUAVE));
                        let mut pp = pk.pp(i);
                        if arrastre_u8(ui, &mut pp, 0, 255) {
                            pk.set_pp(i, pp);
                        }
                        ui.label(RichText::new(format!("/ {max}")).color(TEXTO_SUAVE));
                        ui.add_space(12.0);
                        ui.label(RichText::new("Más PP").color(TEXTO_SUAVE));
                        let mut up = pk.pp_up(i);
                        if arrastre_u8(ui, &mut up, 0, 3) {
                            pk.set_pp_up(i, up);
                            let m = pk.pp_maximos(datos, i);
                            pk.set_pp(i, m);
                        }
                        if pk.movimiento(i) != 0 && ui.small_button("Quitar").clicked() {
                            pk.set_movimiento(i, 0);
                            pk.set_pp(i, 0);
                            pk.set_pp_up(i, 0);
                        }
                    });
                });
            });
        });
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        if ui.button("Rellenar todos los PP").clicked() {
            for i in 0..4 {
                let m = pk.pp_maximos(datos, i);
                pk.set_pp(i, m);
            }
        }
        if ui.button("Más PP al máximo").clicked() {
            for i in 0..4 {
                if pk.movimiento(i) != 0 {
                    pk.set_pp_up(i, 3);
                    let m = pk.pp_maximos(datos, i);
                    pk.set_pp(i, m);
                }
            }
        }
    });
}

pub fn estadisticas(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    let st = pk.calcular_estadisticas(datos);
    let base = datos.personal(pk.especie(), pk.forma()).map(|p| p.b).unwrap_or([0; 6]);
    let nat = pk.naturaleza() as usize % 25;
    let (sube, baja) = (nat / 5, nat % 5);
    ui.label(
        RichText::new(format!(
            "Nivel {} · Naturaleza {}",
            pk.nivel(datos),
            Datos::nombre(&n.naturalezas, pk.naturaleza() as usize)
        ))
        .color(TEXTO_SUAVE),
    );
    ui.add_space(6.0);
    egui::Grid::new("stats").num_columns(6).spacing([14.0, 8.0]).show(ui, |ui| {
        for t in ["", "Base", "IV", "EV", "Total", ""] {
            ui.label(RichText::new(t).small().strong().color(TEXTO_SUAVE));
        }
        ui.end_row();
        for &i in ORDEN_VISUAL.iter() {
            let color = if i > 0 && sube != baja && i - 1 == sube {
                Color32::from_rgb(255, 130, 130)
            } else if i > 0 && sube != baja && i - 1 == baja {
                Color32::from_rgb(120, 170, 255)
            } else {
                Color32::from_gray(220)
            };
            ui.label(RichText::new(NOMBRES_STATS[i]).color(color));
            ui.label(base[i].to_string());
            let mut iv = pk.iv(i);
            if arrastre_u8(ui, &mut iv, 0, 31) {
                pk.set_iv(i, iv);
            }
            let mut ev = pk.ev(i);
            if arrastre_u8(ui, &mut ev, 0, 255) {
                pk.set_ev(i, ev);
            }
            ui.label(RichText::new(st[i].to_string()).strong());
            let frac = (st[i] as f32 / if i == 0 { 714.0 } else { 526.0 }).min(1.0);
            ui.add(egui::ProgressBar::new(frac).desired_width(150.0).fill(color.gamma_multiply(0.75)));
            ui.end_row();
        }
    });
    let total_ev: u32 = (0..6).map(|i| pk.ev(i) as u32).sum();
    ui.add_space(6.0);
    ui.label(
        RichText::new(format!("EVs totales: {total_ev} (el juego normal limita a 510; aquí no hay límites)"))
            .small()
            .color(if total_ev > 510 { AVISO } else { TEXTO_SUAVE }),
    );
    ui.horizontal(|ui| {
        if ui.button("IVs a 31").clicked() {
            for i in 0..6 {
                pk.set_iv(i, 31);
            }
        }
        if ui.button("IVs aleatorios").clicked() {
            for i in 0..6 {
                pk.set_iv(i, (boundless::aleatorio() % 32) as u8);
            }
        }
        if ui.button("EVs a 0").clicked() {
            for i in 0..6 {
                pk.set_ev(i, 0);
            }
        }
        if ui.button("EVs a 252").on_hover_text("Pone 252 en todas (sin límite de 510)").clicked() {
            for i in 0..6 {
                pk.set_ev(i, 252);
            }
        }
    });
}

pub fn origen(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    egui::Grid::new("origen").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
        fila(ui, "Entrenador original");
        ui.horizontal(|ui| {
            let mut eo = pk.nombre_eo();
            if ui.add(egui::TextEdit::singleline(&mut eo).char_limit(7).desired_width(120.0)).changed() {
                pk.set_nombre_eo(&eo);
            }
            let mut m = pk.eo_mujer();
            if ui.selectable_label(!m, "♂").clicked() {
                m = false;
            }
            if ui.selectable_label(m, "♀").clicked() {
                m = true;
            }
            pk.set_eo_mujer(m);
        });
        ui.end_row();

        fila(ui, "ID / ID secreto");
        ui.horizontal(|ui| {
            let mut t = pk.tid();
            let mut s = pk.sid();
            if ui.add(egui::DragValue::new(&mut t)).changed() {
                pk.set_tid(t);
            }
            if ui.add(egui::DragValue::new(&mut s)).changed() {
                pk.set_sid(s);
            }
        });
        ui.end_row();

        fila(ui, "Ball");
        let mut b = pk.ball() as u16;
        if combo_busqueda(ui, "ball", &mut b, &n.objetos, 200.0, &|i| (1..=16).contains(&i)) {
            if b <= 255 {
                pk.set_ball(b as u8);
            }
        }
        ui.end_row();

        fila(ui, "Nivel de encuentro");
        let mut nv = pk.nivel_encuentro();
        if arrastre_u8(ui, &mut nv, 0, 100) {
            pk.set_nivel_encuentro(nv);
        }
        ui.end_row();

        fila(ui, "Lugar de encuentro (nº)");
        let mut l = pk.lugar_encuentro();
        if ui.add(egui::DragValue::new(&mut l)).changed() {
            pk.set_lugar_encuentro(l);
        }
        ui.end_row();

        fila(ui, "Fecha de encuentro");
        ui.horizontal(|ui| {
            let mut f = pk.fecha_encuentro();
            let mut c = false;
            c |= arrastre_u8(ui, &mut f[2], 1, 31);
            ui.label("/");
            c |= arrastre_u8(ui, &mut f[1], 1, 12);
            ui.label("/ 20");
            c |= arrastre_u8(ui, &mut f[0], 0, 99);
            if c {
                pk.set_fecha_encuentro(f);
            }
            if ui.small_button("Hoy").clicked() {
                pk.set_fecha_encuentro(boundless::fecha_hoy());
            }
        });
        ui.end_row();

        fila(ui, "Juego de origen");
        let mut v = pk.version();
        ui.horizontal(|ui| {
            if arrastre_u8(ui, &mut v, 0, 255) {
                pk.set_version(v);
            }
            let nom = match v { 20 => "Blanco", 21 => "Negro", 22 => "Blanco 2", 23 => "Negro 2", _ => "" };
            ui.label(RichText::new(nom).color(TEXTO_SUAVE));
        });
        ui.end_row();

        fila(ui, "Idioma");
        let mut i = pk.idioma();
        ui.horizontal(|ui| {
            if arrastre_u8(ui, &mut i, 0, 8) {
                pk.set_idioma(i);
            }
            let nom = match i { 1 => "Japonés", 2 => "Inglés", 3 => "Francés", 4 => "Italiano", 5 => "Alemán", 7 => "Español", 8 => "Coreano", _ => "" };
            ui.label(RichText::new(nom).color(TEXTO_SUAVE));
        });
        ui.end_row();

        fila(ui, "Pokérus");
        let mut p = pk.pokerus();
        if arrastre_u8(ui, &mut p, 0, 255) {
            pk.set_pokerus(p);
        }
        ui.end_row();
    });
    ui.add_space(8.0);
    ui.label(
        RichText::new(format!(
            "Suma de comprobación: {:04X} · encuentro fatídico: {}",
            pk.calcular_suma(),
            if pk.encuentro_fatidico() { "sí" } else { "no" }
        ))
        .small()
        .color(TEXTO_SUAVE),
    );
}
