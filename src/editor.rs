//! Pestañas del editor de un Pokémon (misma distribución que PKHeX).

use crate::widgets::*;
use boundless::datos::{Datos, Idioma};
use boundless::pk5::{Pk5, ORDEN_VISUAL};
use eframe::egui::{self, Color32, RichText};

const NOMBRES_STATS: [&str; 6] = ["PS", "Ataque", "Defensa", "Velocidad", "Atq. Esp.", "Def. Esp."];
const ANCHO: f32 = 230.0;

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

fn rejilla(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([10.0, 8.0]).min_col_width(130.0).show(ui, add);
}

pub fn inicio(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    rejilla(ui, "inicio", |ui| {
        etiqueta(ui, "PID:");
        ui.horizontal(|ui| {
            let mut t = format!("{:08X}", pk.pid());
            let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(86.0).font(egui::TextStyle::Monospace));
            if r.changed() {
                if let Ok(v) = u32::from_str_radix(t.trim(), 16) {
                    pk.set_pid(v);
                }
            }
            if boton(ui, Glifo::Dados, "Generar").on_hover_text("PID aleatorio (mantiene el shiny)").clicked() {
                let sh = pk.es_shiny();
                pk.set_pid(boundless::aleatorio());
                pk.set_shiny(sh);
            }
        });
        ui.end_row();

        etiqueta(ui, "Especie:");
        let mut esp = pk.especie();
        let total = datos.num_especies();
        if combo_busqueda(ui, "especie", &mut esp, &n.especies, ANCHO, &|i| i > 0 && i < total && !n.especies[i].is_empty()) {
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

        etiqueta(ui, "Mote:");
        ui.horizontal(|ui| {
            let mut con = pk.tiene_mote();
            if ui.checkbox(&mut con, "").on_hover_text("Marcado: tiene mote. Desmarcado: se llama como la especie").changed() {
                pk.set_tiene_mote(con);
                if !con {
                    pk.set_mote(&Datos::nombre(&n.especies, pk.especie() as usize));
                }
            }
            let mut m = pk.mote();
            if ui.add(egui::TextEdit::singleline(&mut m).char_limit(10).desired_width(ANCHO - 30.0)).changed() {
                pk.set_mote(&m);
                pk.set_tiene_mote(true);
            }
        });
        ui.end_row();

        etiqueta(ui, "Puntos de experiencia:");
        ui.horizontal(|ui| {
            let mut e = pk.exp();
            let max = datos.exp_para_nivel(pk.especie(), 100);
            if ui.add(egui::DragValue::new(&mut e).range(0..=max).speed(20.0)).changed() {
                pk.set_exp(e);
            }
            ui.label(RichText::new("Nivel:").color(TEXTO_SUAVE));
            let mut nv = pk.nivel(datos);
            if arrastre_u8(ui, &mut nv, 1, 100) {
                pk.set_exp(datos.exp_para_nivel(pk.especie(), nv));
            }
            if ui.small_button("100").on_hover_text("Subir a nivel 100").clicked() {
                pk.set_exp(max);
            }
        });
        ui.end_row();

        etiqueta(ui, "Naturaleza:");
        let mut nat = pk.naturaleza() as u16;
        if combo_busqueda(ui, "naturaleza", &mut nat, &n.naturalezas, ANCHO, &|_| true) {
            pk.set_naturaleza(nat as u8);
        }
        ui.end_row();

        let nformas = datos.personal(pk.especie(), 0).map(|p| p.fc.max(1)).unwrap_or(1);
        etiqueta(ui, "Forma:");
        ui.horizontal(|ui| {
            let mut f = pk.forma();
            if arrastre_u8(ui, &mut f, 0, 31) {
                pk.set_forma(f);
            }
            ui.label(RichText::new(format!("de {nformas}")).small().color(TEXTO_SUAVE));
        });
        ui.end_row();

        etiqueta(ui, "Objeto equipado:");
        let mut o = pk.objeto();
        if combo_busqueda(ui, "objeto", &mut o, &n.objetos, ANCHO, &|i| i == 0 || !n.objetos[i].starts_with('?')) {
            pk.set_objeto(o);
        }
        ui.end_row();

        etiqueta(ui, "Habilidad:");
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let mut h = pk.habilidad();
                if combo_busqueda(ui, "habilidad", &mut h, &n.habilidades, ANCHO, &|i| i > 0 && n.habilidades[i] != "--") {
                    pk.set_habilidad(h);
                }
                ui.label(RichText::new(format!("{}", pk.habilidad())).small().color(TEXTO_SUAVE));
            });
            if let Some(p) = datos.personal(pk.especie(), pk.forma()) {
                ui.horizontal_wrapped(|ui| {
                    for (k, et) in ["1", "2", "O"].iter().enumerate() {
                        let id = p.h[k];
                        if id == 0 && k > 0 {
                            continue;
                        }
                        let activo = pk.habilidad() == id;
                        let txt = format!("{et}: {}", Datos::nombre(&n.habilidades, id as usize));
                        if ui.selectable_label(activo, RichText::new(txt).small()).on_hover_text("Habilidades de la especie (O = oculta)").clicked() {
                            pk.set_habilidad(id);
                            pk.set_habilidad_oculta(k == 2);
                        }
                    }
                });
            }
        });
        ui.end_row();

        etiqueta(ui, "Sexo:");
        ui.horizontal(|ui| {
            let s = pk.sexo();
            for (v, g, col, tip) in [(0u8, Glifo::Macho, AZUL_MACHO, "Macho"), (1, Glifo::Hembra, ROSA_HEMBRA, "Hembra")] {
                let r = ui.add(egui::Button::new("").selected(s == v).min_size(egui::vec2(30.0, 24.0))).on_hover_text(tip);
                pintar_glifo(ui.painter(), r.rect.shrink(5.0), g, if s == v { col } else { GLIFO });
                if r.clicked() {
                    pk.set_sexo(v);
                }
            }
            if ui.add(egui::Button::new("Sin sexo").selected(s == 2)).clicked() {
                pk.set_sexo(2);
            }
            if ui.small_button("Según especie").on_hover_text("Ajusta el sexo al ratio de la especie y al PID").clicked() {
                let s = pk.sexo_por_pid(datos);
                pk.set_sexo(s);
            }
        });
        ui.end_row();

        etiqueta(ui, "Variocolor:");
        ui.horizontal(|ui| {
            let mut sh = pk.es_shiny();
            if ui.checkbox(&mut sh, "Shiny").changed() {
                pk.set_shiny(sh);
            }
            if sh {
                glifo(ui, Glifo::Estrella, 14.0, ORO);
            }
        });
        ui.end_row();

        etiqueta(ui, "Amistad:");
        ui.horizontal(|ui| {
            let mut a = pk.amistad();
            if arrastre_u8(ui, &mut a, 0, 255) {
                pk.set_amistad(a);
            }
            if ui.small_button("Máx.").clicked() {
                pk.set_amistad(255);
            }
        });
        ui.end_row();

        etiqueta(ui, "Idioma:");
        ui.horizontal(|ui| {
            let mut i = pk.idioma();
            if arrastre_u8(ui, &mut i, 0, 8) {
                pk.set_idioma(i);
            }
            let nom = match i { 1 => "JPN", 2 => "ENG", 3 => "FRA", 4 => "ITA", 5 => "DEU", 7 => "ESP", 8 => "KOR", _ => "" };
            ui.label(RichText::new(nom).color(TEXTO_SUAVE));
        });
        ui.end_row();

        etiqueta(ui, "");
        let mut h = pk.es_huevo();
        if ui.checkbox(&mut h, "Huevo").changed() {
            pk.set_huevo(h);
        }
        ui.end_row();
    });
}

pub fn encuentro(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    rejilla(ui, "encuentro", |ui| {
        etiqueta(ui, "Juego de origen:");
        ui.horizontal(|ui| {
            let mut v = pk.version();
            if arrastre_u8(ui, &mut v, 0, 255) {
                pk.set_version(v);
            }
            let nom = match v { 20 => "Blanco", 21 => "Negro", 22 => "Blanco 2", 23 => "Negro 2", _ => "" };
            ui.label(RichText::new(nom).color(TEXTO_SUAVE));
        });
        ui.end_row();

        etiqueta(ui, "Lugar (número):");
        let mut l = pk.lugar_encuentro();
        if ui.add(egui::DragValue::new(&mut l)).changed() {
            pk.set_lugar_encuentro(l);
        }
        ui.end_row();

        etiqueta(ui, "Ball:");
        let mut b = pk.ball() as u16;
        if combo_busqueda(ui, "ball", &mut b, &n.objetos, ANCHO, &|i| (1..=16).contains(&i)) && b <= 255 {
            pk.set_ball(b as u8);
        }
        ui.end_row();

        etiqueta(ui, "Fecha:");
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

        etiqueta(ui, "Nivel:");
        ui.horizontal(|ui| {
            let mut nv = pk.nivel_encuentro();
            if arrastre_u8(ui, &mut nv, 0, 100) {
                pk.set_nivel_encuentro(nv);
            }
            let mut f = pk.encuentro_fatidico();
            if ui.checkbox(&mut f, "Encuentro fatídico").changed() {
                if f { pk.d[0x40] |= 1 } else { pk.d[0x40] &= !1 }
            }
        });
        ui.end_row();
    });
}

pub fn estadisticas(ui: &mut egui::Ui, datos: &Datos, _idioma: Idioma, pk: &mut Pk5) {
    let st = pk.calcular_estadisticas(datos);
    let base = datos.personal(pk.especie(), pk.forma()).map(|p| p.b).unwrap_or([0; 6]);
    let nat = pk.naturaleza() as usize % 25;
    let (sube, baja) = (nat / 5, nat % 5);
    egui::Grid::new("stats").num_columns(5).spacing([12.0, 7.0]).show(ui, |ui| {
        for t in ["", "Base", "IVs", "EVs", "Estadísticas"] {
            ui.label(RichText::new(t).small().strong().color(TEXTO_SUAVE));
        }
        ui.end_row();
        for &i in ORDEN_VISUAL.iter() {
            let color = if i > 0 && sube != baja && i - 1 == sube {
                Color32::from_rgb(236, 140, 140)
            } else if i > 0 && sube != baja && i - 1 == baja {
                Color32::from_rgb(130, 170, 240)
            } else {
                TEXTO_SUAVE
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("{}:", NOMBRES_STATS[i])).color(color));
            });
            // Base con color según el valor (como PKHeX), en tonos del tema
            let b = base[i] as f32;
            let tono = Color32::from_rgb((40.0 + b * 0.35).min(110.0) as u8, (55.0 + b * 0.45).min(140.0) as u8, (90.0 + b * 0.55).min(190.0) as u8);
            egui::Frame::new().fill(tono).corner_radius(4).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                ui.label(RichText::new(format!("{:03}", base[i])).monospace().color(TEXTO));
            });
            let mut iv = pk.iv(i);
            if arrastre_u8(ui, &mut iv, 0, 31) {
                pk.set_iv(i, iv);
            }
            let mut ev = pk.ev(i);
            if arrastre_u8(ui, &mut ev, 0, 255) {
                pk.set_ev(i, ev);
            }
            ui.label(RichText::new(st[i].to_string()).strong().monospace());
            ui.end_row();
        }
        let tb: u32 = base.iter().map(|&x| x as u32).sum();
        let tiv: u32 = (0..6).map(|i| pk.iv(i) as u32).sum();
        let tev: u32 = (0..6).map(|i| pk.ev(i) as u32).sum();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new("Total:").color(TEXTO_SUAVE));
        });
        ui.label(RichText::new(format!("{tb}")).monospace());
        ui.label(RichText::new(format!("{tiv}")).monospace());
        ui.label(RichText::new(format!("{tev}")).monospace().color(if tev > 510 { AVISO } else { TEXTO }));
        ui.label("");
        ui.end_row();
    });
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("IVs a 31").clicked() {
            for i in 0..6 {
                pk.set_iv(i, 31);
            }
        }
        if ui.button("Aleatorizar IVs").clicked() {
            for i in 0..6 {
                pk.set_iv(i, (boundless::aleatorio() % 32) as u8);
            }
        }
        if ui.button("EVs a 0").clicked() {
            for i in 0..6 {
                pk.set_ev(i, 0);
            }
        }
        if ui.button("EVs a 252").on_hover_text("252 en todas, sin límite de 510").clicked() {
            for i in 0..6 {
                pk.set_ev(i, 252);
            }
        }
    });
    ui.label(RichText::new("Rojo: la naturaleza sube la estadística. Azul: la baja.").small().color(TEXTO_SUAVE));
}

pub fn movimientos(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    let total = n.movimientos.len();
    egui::Grid::new("movs").num_columns(4).spacing([10.0, 8.0]).show(ui, |ui| {
        ui.label(RichText::new("Movimientos actuales").small().strong().color(TEXTO_SUAVE));
        ui.label(RichText::new("PP").small().strong().color(TEXTO_SUAVE));
        ui.label(RichText::new("Más").small().strong().color(TEXTO_SUAVE));
        ui.label("");
        ui.end_row();
        for i in 0..4 {
            let mut m = pk.movimiento(i);
            if combo_busqueda(ui, ("mov", i), &mut m, &n.movimientos, ANCHO, &|k| k < total) {
                pk.set_movimiento(i, m);
                let pp = pk.pp_maximos(datos, i);
                pk.set_pp(i, pp);
            }
            ui.horizontal(|ui| {
                let mut pp = pk.pp(i);
                if arrastre_u8(ui, &mut pp, 0, 255) {
                    pk.set_pp(i, pp);
                }
                ui.label(RichText::new(format!("/{}", pk.pp_maximos(datos, i))).small().color(TEXTO_SUAVE));
            });
            let mut up = pk.pp_up(i);
            egui::ComboBox::from_id_salt(("ppup", i)).width(40.0).selected_text(up.to_string()).show_ui(ui, |ui| {
                for v in 0..=3u8 {
                    if ui.selectable_value(&mut up, v, v.to_string()).clicked() {
                        pk.set_pp_up(i, v);
                        let mx = pk.pp_maximos(datos, i);
                        pk.set_pp(i, mx);
                    }
                }
            });
            ui.horizontal(|ui| {
                if let Some(mv) = datos.movimiento(pk.movimiento(i)).filter(|_| pk.movimiento(i) != 0) {
                    insignia_tipo(ui, &Datos::nombre(&n.tipos, mv.tipo as usize), mv.tipo);
                    let cat = ["Estado", "Físico", "Especial"].get(mv.categoria as usize).unwrap_or(&"?");
                    let pot = if mv.potencia > 1 { mv.potencia.to_string() } else { "-".into() };
                    let pre = if mv.precision > 0 && mv.precision <= 100 { format!("{}%", mv.precision) } else { "-".into() };
                    ui.label(RichText::new(format!("{cat} · Pot. {pot} · Prec. {pre}")).small().color(TEXTO_SUAVE));
                }
            });
            ui.end_row();
        }
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui.button("Rellenar PP").clicked() {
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

pub fn eo_varios(ui: &mut egui::Ui, _datos: &Datos, _idioma: Idioma, pk: &mut Pk5) {
    rejilla(ui, "eo", |ui| {
        etiqueta(ui, "EO:");
        ui.horizontal(|ui| {
            let mut eo = pk.nombre_eo();
            if ui.add(egui::TextEdit::singleline(&mut eo).char_limit(7).desired_width(120.0)).changed() {
                pk.set_nombre_eo(&eo);
            }
            let m = pk.eo_mujer();
            for (v, g, col) in [(false, Glifo::Macho, AZUL_MACHO), (true, Glifo::Hembra, ROSA_HEMBRA)] {
                let r = ui.add(egui::Button::new("").selected(m == v).min_size(egui::vec2(28.0, 24.0)));
                pintar_glifo(ui.painter(), r.rect.shrink(5.0), g, if m == v { col } else { GLIFO });
                if r.clicked() {
                    pk.set_eo_mujer(v);
                }
            }
        });
        ui.end_row();

        etiqueta(ui, "ID:");
        let mut t = pk.tid();
        if ui.add(egui::DragValue::new(&mut t)).changed() {
            pk.set_tid(t);
        }
        ui.end_row();

        etiqueta(ui, "ID secreto:");
        let mut s = pk.sid();
        if ui.add(egui::DragValue::new(&mut s)).changed() {
            pk.set_sid(s);
        }
        ui.end_row();

        etiqueta(ui, "Pokérus:");
        let mut p = pk.pokerus();
        if arrastre_u8(ui, &mut p, 0, 255) {
            pk.set_pokerus(p);
        }
        ui.end_row();

        etiqueta(ui, "Valor shiny:");
        ui.label(RichText::new(format!("{} (shiny si es menor que 8)", pk.valor_shiny())).color(TEXTO_SUAVE));
        ui.end_row();

        etiqueta(ui, "Suma de comprobación:");
        ui.label(RichText::new(format!("{:04X}", pk.calcular_suma())).monospace().color(TEXTO_SUAVE));
        ui.end_row();
    });
}
