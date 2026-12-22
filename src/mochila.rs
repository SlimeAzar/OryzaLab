//! Editor de la mochila.

use boundless::{i18n::tx, tf};
use crate::widgets::*;
use boundless::datos::{Datos, Idioma};
use crate::plataforma::compacto;
use boundless::sav::{Ranura, Sav, BOLSILLOS};
use eframe::egui::{self, RichText};

pub struct EstadoMochila {
    pub bolsillo: usize,
    pub nuevo_objeto: u16,
    pub nueva_cantidad: u16,
    pub todos: bool,
}

impl Default for EstadoMochila {
    fn default() -> Self {
        EstadoMochila { bolsillo: 0, nuevo_objeto: 50, nueva_cantidad: 99, todos: false }
    }
}

/// Junta los objetos al principio del bolsillo (el juego no deja huecos).
fn compactar(b: &mut Vec<Ranura>) {
    let n = b.len();
    b.retain(|r| r.objeto != 0 && r.cantidad != 0);
    b.resize(n, Ranura::default());
}

/// Añade un objeto en su bolsillo; si ya está, suma la cantidad.
/// Devuelve un mensaje para el usuario.
pub fn anadir(sav: &mut Sav, datos: &Datos, idioma: Idioma, objeto: u16, cantidad: u16) -> String {
    let nombre = Datos::nombre(&datos.n(idioma).objetos, objeto as usize);
    let tipo = datos.bolsillo_de(objeto);
    let bi = BOLSILLOS.iter().position(|b| b.3 == tipo).unwrap_or(0);
    let b = &mut sav.mochila[bi];
    compactar(b);
    if let Some(r) = b.iter_mut().find(|r| r.objeto == objeto) {
        r.cantidad = (r.cantidad as u32 + cantidad as u32).min(999) as u16;
        return tf!("{nombre}: ahora tienes {} (bolsillo {}).", "{nombre}: you now have {} (pocket {}).", r.cantidad, boundless::i18n::t(BOLSILLOS[bi].0));
    }
    match b.iter_mut().find(|r| r.objeto == 0) {
        Some(r) => {
            *r = Ranura { objeto, cantidad: cantidad.clamp(1, 999) };
            tf!("Añadido {nombre} x{} al bolsillo {}.", "Added {nombre} x{} to pocket {}.", r.cantidad, boundless::i18n::t(BOLSILLOS[bi].0))
        }
        None => tf!("El bolsillo {} está lleno.", "Pocket {} is full.", boundless::i18n::t(BOLSILLOS[bi].0)),
    }
}

pub fn mostrar(ui: &mut egui::Ui, sav: &mut Sav, datos: &Datos, idioma: Idioma, est: &mut EstadoMochila, mensaje: &mut Option<String>) {
    let n = datos.n(idioma);
    let ancho = if compacto() { 150.0 } else { 240.0 };
    // Añadir rápido
    marco(ui, |ui| {
        ui.set_width(ui.available_width());
        titulo_seccion(ui, tx("Añadir objeto", "Add item"));
        ui.horizontal_wrapped(|ui| {
            icono_objeto(ui, est.nuevo_objeto, 28.0);
            combo_objetos(ui, "nuevo_obj", &mut est.nuevo_objeto, &n.objetos, ancho, &|i| i > 0 && !n.objetos[i].starts_with('?'));
            ui.label(RichText::new(tx("Cantidad", "Quantity")).color(TEXTO_SUAVE()));
            ui.add(egui::DragValue::new(&mut est.nueva_cantidad).clamp_existing_to_range(false).range(1..=999));
            if boton(ui, Glifo::Mas, tx("Añadir", "Add")).clicked() && est.nuevo_objeto != 0 {
                *mensaje = Some(anadir(sav, datos, idioma, est.nuevo_objeto, est.nueva_cantidad));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tx("Atajos:", "Shortcuts:")).small().color(TEXTO_SUAVE()));
            for (obj, cant) in [(50u16, 99u16), (1, 10), (23, 50), (28, 50)] {
                let t = format!("{} x{cant}", Datos::nombre(&n.objetos, obj as usize));
                if boton_chico(ui, t).clicked() {
                    *mensaje = Some(anadir(sav, datos, idioma, obj, cant));
                }
            }
        });
        let tipo = datos.bolsillo_de(est.nuevo_objeto);
        if let Some(b) = BOLSILLOS.iter().find(|b| b.3 == tipo) {
            ui.label(RichText::new(tf!("Va al bolsillo: {}", "Goes to pocket: {}", boundless::i18n::t(b.0))).small().color(TEXTO_SUAVE()));
        }
    });
    ui.add_space(8.0);

    // Selector de bolsillo
    ui.horizontal_wrapped(|ui| {
        for (i, b) in BOLSILLOS.iter().enumerate() {
            let usados = sav.mochila[i].iter().filter(|r| r.objeto != 0).count();
            let t = format!("{}  {}/{}", boundless::i18n::t(b.0), usados, sav.mochila[i].len());
            if ui.selectable_label(est.bolsillo == i, t).clicked() {
                est.bolsillo = i;
            }
        }
    });
    fila(ui, |ui| {
        ui.checkbox(&mut est.todos, tx("Permitir cualquier objeto en este bolsillo", "Allow any item in this pocket"));
        if ui.button(tx("Ordenar / quitar huecos", "Sort / remove gaps")).clicked() {
            compactar(&mut sav.mochila[est.bolsillo]);
        }
        if ui.button(tx("Vaciar bolsillo", "Empty pocket")).clicked() {
            for r in sav.mochila[est.bolsillo].iter_mut() {
                *r = Ranura::default();
            }
        }
    });
    ui.add_space(4.0);

    let bi = est.bolsillo;
    let tipo = BOLSILLOS[bi].3;
    let todos = est.todos;
    let mut borrar = None;
    let ultimo = sav.mochila[bi].iter().rposition(|r| r.objeto != 0).map(|x| x + 1).unwrap_or(0);
    let filas = (ultimo + 1).min(sav.mochila[bi].len());
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Grid::new(("mochila", bi)).num_columns(5).striped(true).min_col_width(if compacto() { 0.0 } else { ui.spacing().interact_size.x }).spacing([if compacto() { 6.0 } else { 12.0 }, 6.0]).show(ui, |ui| {
            for k in 0..filas {
                let r = &mut sav.mochila[bi][k];
                ui.label(RichText::new(format!("{:>3}", k + 1)).monospace().color(TEXTO_SUAVE()));
                icono_objeto(ui, r.objeto, 28.0);
                let incluir = |i: usize| i > 0 && !n.objetos[i].starts_with('?') && (todos || datos.bolsillo_de(i as u16) == tipo);
                let mut o = r.objeto;
                if combo_objetos(ui, ("ranura", bi, k), &mut o, &n.objetos, ancho, &incluir) {
                    r.objeto = o;
                    if r.cantidad == 0 {
                        r.cantidad = 1;
                    }
                }
                if r.objeto != 0 {
                    ui.add(egui::DragValue::new(&mut r.cantidad).clamp_existing_to_range(false).range(0..=999).prefix("x"));
                    if boton(ui, Glifo::Papelera, "").on_hover_text(tx("Quitar", "Remove")).clicked() {
                        borrar = Some(k);
                    }
                } else {
                    ui.label(RichText::new(tx("(hueco libre)", "(free slot)")).small().color(TEXTO_SUAVE()));
                    ui.label("");
                }
                ui.end_row();
            }
        });
    });
    if let Some(k) = borrar {
        sav.mochila[bi][k] = Ranura::default();
        compactar(&mut sav.mochila[bi]);
    }
}
