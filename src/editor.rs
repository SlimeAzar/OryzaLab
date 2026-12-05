//! Pestañas del editor de un Pokémon.

use crate::widgets::*;
use boundless::datos::{nombre_juego, Datos, Idioma, ENCUENTROS, IDIOMAS, JUEGOS};
use boundless::pk5::{Pk5, ORDEN_VISUAL};
use eframe::egui::{self, Color32, RichText};

const NOMBRES_STATS: [&str; 6] = ["PS", "Ataque", "Defensa", "Velocidad", "Atq. Esp.", "Def. Esp."];
const ANCHO: f32 = 230.0;

fn arrastre_u8(ui: &mut egui::Ui, v: &mut u8, min: u8, max: u8) -> bool {
    let mut x = *v as u32;
    let r = ui.add(egui::DragValue::new(&mut x).clamp_existing_to_range(false).range(min as u32..=max as u32).speed(0.3));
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
            if ui.add(egui::DragValue::new(&mut e).clamp_existing_to_range(false).range(0..=max).speed(20.0)).changed() {
                pk.set_exp(e);
            }
            ui.label(RichText::new("Nivel:").color(TEXTO_SUAVE()));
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

        // Solo las formas que tiene la especie; cada una con sus tipos para
        // reconocerla (regionales, megas, Gigamax...)
        let nformas = datos.personal(pk.especie(), 0).map(|p| p.fc.max(1)).unwrap_or(1);
        etiqueta(ui, "Forma:");
        ui.horizontal(|ui| {
            let texto_forma = |f: u8| -> String {
                let tipos = datos
                    .personal(pk.especie(), f)
                    .map(|p| {
                        let t1 = Datos::nombre(&n.tipos, p.t[0] as usize);
                        if p.t[1] == p.t[0] { t1 } else { format!("{t1} / {}", Datos::nombre(&n.tipos, p.t[1] as usize)) }
                    })
                    .unwrap_or_default();
                if f == 0 { format!("Normal  ({tipos})") } else { format!("Forma {f}  ({tipos})") }
            };
            let actual = pk.forma();
            let mut elegida = actual;
            ui.add_enabled_ui(nformas > 1, |ui| {
                egui::ComboBox::from_id_salt("forma")
                    .width(ANCHO)
                    .selected_text(if actual < nformas { texto_forma(actual) } else { format!("Forma {actual} (no existe)") })
                    .show_ui(ui, |ui| {
                        for f in 0..nformas {
                            ui.selectable_value(&mut elegida, f, texto_forma(f));
                        }
                    });
            });
            if elegida != actual {
                pk.set_forma(elegida);
            }
            let txt = if nformas > 1 { format!("{nformas} formas") } else { "sin otras formas".into() };
            ui.label(RichText::new(txt).small().color(TEXTO_SUAVE()));
        });
        ui.end_row();

        etiqueta(ui, "Objeto equipado:");
        ui.horizontal(|ui| {
            let mut o = pk.objeto();
            if combo_objetos(ui, "objeto", &mut o, &n.objetos, ANCHO, &|i| i == 0 || !n.objetos[i].starts_with('?')) {
                pk.set_objeto(o);
            }
            icono_objeto(ui, pk.objeto(), 26.0);
        });
        ui.end_row();

        etiqueta(ui, "Habilidad:");
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let mut h = pk.habilidad();
                if combo_busqueda(ui, "habilidad", &mut h, &n.habilidades, ANCHO, &|i| i > 0 && n.habilidades[i] != "--") {
                    pk.set_habilidad(h);
                }
                ui.label(RichText::new(format!("{}", pk.habilidad())).small().color(TEXTO_SUAVE()));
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
            for (v, g, col, tip) in [(0u8, Glifo::Macho, AZUL_MACHO(), "Macho"), (1, Glifo::Hembra, ROSA_HEMBRA(), "Hembra")] {
                let r = ui.add(egui::Button::new("").selected(s == v).min_size(egui::vec2(30.0, 24.0))).on_hover_text(tip);
                pintar_glifo(ui.painter(), r.rect.shrink(5.0), g, if s == v { col } else { GLIFO() });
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
                glifo(ui, Glifo::Estrella, 14.0, ORO());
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
        let mut i = pk.idioma() as u16;
        let ops: Vec<(u16, String)> = IDIOMAS.iter().map(|(c, n)| (*c as u16, n.to_string())).collect();
        let actual = IDIOMAS.iter().find(|(c, _)| *c as u16 == i).map(|(_, n)| n.to_string()).unwrap_or(format!("Idioma {i}"));
        if combo_codigos(ui, "idioma_pk", &mut i, &ops, actual, ANCHO) {
            pk.set_idioma(i as u8);
        }
        ui.end_row();

        etiqueta(ui, "");
        let mut h = pk.es_huevo();
        if ui.checkbox(&mut h, "Huevo").changed() {
            pk.set_huevo(h);
        }
        ui.end_row();
    });
}

fn fecha(ui: &mut egui::Ui, f: &mut [u8; 3]) -> bool {
    let mut c = false;
    c |= arrastre_u8(ui, &mut f[2], 1, 31);
    ui.label("/");
    c |= arrastre_u8(ui, &mut f[1], 1, 12);
    ui.label("/ 20");
    c |= arrastre_u8(ui, &mut f[0], 0, 99);
    c
}

pub fn encuentro(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    let lugares = n.lista_lugares();
    rejilla(ui, "encuentro", |ui| {
        etiqueta(ui, "Juego de origen:");
        let mut v = pk.version() as u16;
        let ops: Vec<(u16, String)> = JUEGOS.iter().map(|&j| (j as u16, nombre_juego(j, idioma).to_string())).collect();
        let actual = match nombre_juego(v as u8, idioma) { "" => format!("Juego {v}"), x => x.to_string() };
        if combo_codigos(ui, "juego", &mut v, &ops, actual, ANCHO) {
            pk.set_version(v as u8);
        }
        ui.end_row();

        etiqueta(ui, "Lugar:");
        let mut l = pk.lugar_encuentro();
        let actual = n.lugar(l);
        if combo_codigos(ui, "lugar", &mut l, &lugares, actual, ANCHO) {
            pk.set_lugar_encuentro(l);
        }
        ui.end_row();

        etiqueta(ui, "Ball:");
        ui.horizontal(|ui| {
            if let Some(t) = textura_ball(ui.ctx(), pk.ball()) {
                ui.image((t.id(), egui::vec2(24.0, 24.0)));
            }
            let mut b = pk.ball() as u16;
            if combo_objetos(ui, "ball", &mut b, &n.objetos, ANCHO - 30.0, &|i| (1..=16).contains(&i)) && b <= 255 {
                pk.set_ball(b as u8);
            }
        });
        ui.end_row();

        etiqueta(ui, "Fecha:");
        ui.horizontal(|ui| {
            let mut f = pk.fecha_encuentro();
            if fecha(ui, &mut f) {
                pk.set_fecha_encuentro(f);
            }
            if ui.small_button("Hoy").clicked() {
                pk.set_fecha_encuentro(boundless::fecha_hoy());
            }
        });
        ui.end_row();

        etiqueta(ui, "Nivel de encuentro:");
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

        etiqueta(ui, "Tipo de encuentro:");
        let mut t = pk.tipo_encuentro() as u16;
        let ops: Vec<(u16, String)> = ENCUENTROS.iter().map(|(c, n)| (*c as u16, n.to_string())).collect();
        let actual = ENCUENTROS.iter().find(|(c, _)| *c as u16 == t).map(|(_, n)| n.to_string()).unwrap_or(format!("Otro ({t})"));
        ui.horizontal(|ui| {
            if combo_codigos(ui, "tipo_enc", &mut t, &ops, actual, ANCHO) {
                pk.set_tipo_encuentro(t as u8);
            }
        })
        .response
        .on_hover_text("Solo lo usan los Pokémon de 4.ª generación (HGSS, Platino...)");
        ui.end_row();
    });

    ui.add_space(10.0);
    let mut huevo = pk.lugar_huevo() != 0;
    if ui.checkbox(&mut huevo, "Como huevo (eclosionó de un huevo)").changed() {
        if huevo {
            pk.set_lugar_huevo(60002); // Pareja guardería
            pk.set_fecha_huevo(pk.fecha_encuentro());
        } else {
            pk.set_lugar_huevo(0);
            pk.set_fecha_huevo([0, 0, 0]);
        }
    }
    ui.add_enabled_ui(huevo, |ui| {
        marco(ui, |ui| {
            titulo_seccion(ui, "Condiciones del huevo");
            rejilla(ui, "huevo", |ui| {
                etiqueta(ui, "Lugar:");
                let mut l = pk.lugar_huevo();
                let actual = if l == 0 { "(Ninguno)".into() } else { n.lugar(l) };
                if combo_codigos(ui, "lugar_huevo", &mut l, &lugares, actual, ANCHO) {
                    pk.set_lugar_huevo(l);
                }
                ui.end_row();
                etiqueta(ui, "Fecha:");
                ui.horizontal(|ui| {
                    let mut f = pk.fecha_huevo();
                    if fecha(ui, &mut f) {
                        pk.set_fecha_huevo(f);
                    }
                });
                ui.end_row();
            });
        });
    });
}

pub fn estadisticas(ui: &mut egui::Ui, datos: &Datos, _idioma: Idioma, pk: &mut Pk5) {
    let st = pk.calcular_estadisticas(datos);
    let base = datos.personal(pk.especie(), pk.forma()).map(|p| p.b).unwrap_or([0; 6]);
    let nat = pk.naturaleza() as usize % 25;
    let (sube, baja) = (nat / 5, nat % 5);
    egui::Grid::new("stats").num_columns(5).spacing([12.0, 7.0]).show(ui, |ui| {
        for t in ["", "Base", "IVs", "EVs", "Estadísticas"] {
            ui.label(RichText::new(t).small().strong().color(TEXTO_SUAVE()));
        }
        ui.end_row();
        for &i in ORDEN_VISUAL.iter() {
            let color = if i > 0 && sube != baja && i - 1 == sube {
                Color32::from_rgb(236, 140, 140)
            } else if i > 0 && sube != baja && i - 1 == baja {
                Color32::from_rgb(130, 170, 240)
            } else {
                TEXTO_SUAVE()
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("{}:", NOMBRES_STATS[i])).color(color));
            });
            // Base con color según el valor, en tonos del tema
            let b = base[i] as f32;
            let tono = if modo_claro() {
                Color32::from_rgb((225.0 - b * 0.45).max(150.0) as u8, (232.0 - b * 0.25).max(190.0) as u8, (250.0 - b * 0.1).max(225.0) as u8)
            } else {
                Color32::from_rgb((40.0 + b * 0.35).min(110.0) as u8, (55.0 + b * 0.45).min(140.0) as u8, (90.0 + b * 0.55).min(190.0) as u8)
            };
            egui::Frame::new().fill(tono).corner_radius(4).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                ui.label(RichText::new(format!("{:03}", base[i])).monospace().color(TEXTO()));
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
            ui.label(RichText::new("Total:").color(TEXTO_SUAVE()));
        });
        ui.label(RichText::new(format!("{tb}")).monospace());
        ui.label(RichText::new(format!("{tiv}")).monospace());
        ui.label(RichText::new(format!("{tev}")).monospace().color(if tev > 510 { AVISO() } else { TEXTO() }));
        ui.label("");
        ui.end_row();
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (t, pot) = pk.poder_oculto();
        ui.label(RichText::new("Tipo del Poder Oculto:").color(TEXTO_SUAVE()));
        insignia_tipo(ui, &Datos::nombre(&datos.n(_idioma).tipos, t as usize), t);
        ui.label(RichText::new(format!("potencia {pot}")).color(TEXTO_SUAVE()));
    })
    .response
    .on_hover_text("Se calcula con los IVs; cambia los IVs para cambiar el tipo");
    ui.add_space(6.0);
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
    ui.label(RichText::new("Rojo: la naturaleza sube la estadística. Azul: la baja.").small().color(TEXTO_SUAVE()));
}

pub fn movimientos(ui: &mut egui::Ui, datos: &Datos, idioma: Idioma, pk: &mut Pk5) {
    let n = datos.n(idioma);
    let total = n.movimientos.len();
    egui::Grid::new("movs").num_columns(4).spacing([10.0, 8.0]).show(ui, |ui| {
        ui.label(RichText::new("Movimientos actuales").small().strong().color(TEXTO_SUAVE()));
        ui.label(RichText::new("PP").small().strong().color(TEXTO_SUAVE()));
        ui.label(RichText::new("Más").small().strong().color(TEXTO_SUAVE()));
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
                ui.label(RichText::new(format!("/{}", pk.pp_maximos(datos, i))).small().color(TEXTO_SUAVE()));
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
                    insignia_categoria(ui, mv.categoria);
                    let pot = if mv.potencia > 1 { mv.potencia.to_string() } else { "-".into() };
                    let pre = if mv.precision > 0 && mv.precision <= 100 { format!("{}%", mv.precision) } else { "-".into() };
                    ui.label(RichText::new(format!("Pot. {pot} · Prec. {pre}")).small().color(TEXTO_SUAVE()));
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

/// Dibuja una marca (círculo, triángulo, cuadrado, corazón, estrella, rombo).
fn pintar_marca(p: &egui::Painter, r: egui::Rect, i: usize, color: Color32) {
    use egui::{vec2, Shape, Stroke};
    let c = r.center();
    let s = r.width().min(r.height()) * 0.38;
    match i {
        0 => {
            p.circle_filled(c, s, color);
        }
        1 => {
            p.add(Shape::convex_polygon(vec![c + vec2(0.0, -s), c + vec2(s, s * 0.8), c + vec2(-s, s * 0.8)], color, Stroke::NONE));
        }
        2 => {
            p.rect_filled(egui::Rect::from_center_size(c, vec2(s * 1.7, s * 1.7)), 0.0, color);
        }
        3 => {
            p.circle_filled(c + vec2(-s * 0.45, -s * 0.25), s * 0.55, color);
            p.circle_filled(c + vec2(s * 0.45, -s * 0.25), s * 0.55, color);
            p.add(Shape::convex_polygon(vec![c + vec2(-s * 0.98, -s * 0.05), c + vec2(s * 0.98, -s * 0.05), c + vec2(0.0, s * 0.95)], color, Stroke::NONE));
        }
        4 => estrella(p, c, s * 1.15, color),
        _ => {
            p.add(Shape::convex_polygon(vec![c + vec2(0.0, -s), c + vec2(s * 0.8, 0.0), c + vec2(0.0, s), c + vec2(-s * 0.8, 0.0)], color, Stroke::NONE));
        }
    }
}

pub fn cosmetica(ui: &mut egui::Ui, _datos: &Datos, _idioma: Idioma, pk: &mut Pk5) {
    marco(ui, |ui| {
        titulo_seccion(ui, "Marcas");
        ui.horizontal(|ui| {
            let m = pk.marcas();
            for i in 0..6 {
                let activa = m & (1 << i) != 0;
                let r = ui.add(egui::Button::new("").selected(activa).min_size(egui::vec2(34.0, 30.0)));
                pintar_marca(ui.painter(), r.rect.shrink(6.0), i, if activa { ACENTO() } else { GLIFO().gamma_multiply(0.5) });
                if r.clicked() {
                    pk.set_marcas(m ^ (1 << i));
                }
            }
        });
    });
    ui.add_space(10.0);
    marco(ui, |ui| {
        titulo_seccion(ui, "Estadísticas de concurso");
        egui::Grid::new("concurso").num_columns(6).spacing([14.0, 6.0]).show(ui, |ui| {
            for t in ["Carisma", "Belleza", "Dulzura", "Ingenio", "Dureza", "Brillo"] {
                ui.label(RichText::new(t).small().color(TEXTO_SUAVE()));
            }
            ui.end_row();
            for i in 0..6 {
                let mut v = pk.concurso(i);
                if arrastre_u8(ui, &mut v, 0, 255) {
                    pk.set_concurso(i, v);
                }
            }
            ui.end_row();
        });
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
            for (v, g, col) in [(false, Glifo::Macho, AZUL_MACHO()), (true, Glifo::Hembra, ROSA_HEMBRA())] {
                let r = ui.add(egui::Button::new("").selected(m == v).min_size(egui::vec2(28.0, 24.0)));
                pintar_glifo(ui.painter(), r.rect.shrink(5.0), g, if m == v { col } else { GLIFO() });
                if r.clicked() {
                    pk.set_eo_mujer(v);
                }
            }
        });
        ui.end_row();

        etiqueta(ui, "ID:");
        let mut t = pk.tid();
        if ui.add(egui::DragValue::new(&mut t).clamp_existing_to_range(false)).changed() {
            pk.set_tid(t);
        }
        ui.end_row();

        etiqueta(ui, "ID secreto:");
        let mut s = pk.sid();
        if ui.add(egui::DragValue::new(&mut s).clamp_existing_to_range(false)).changed() {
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
        ui.label(RichText::new(format!("{} (shiny si es menor que 8)", pk.valor_shiny())).color(TEXTO_SUAVE()));
        ui.end_row();

        etiqueta(ui, "Suma de comprobación:");
        ui.label(RichText::new(format!("{:04X}", pk.calcular_suma())).monospace().color(TEXTO_SUAVE()));
        ui.end_row();
    });
}
