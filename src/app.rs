//! Ventana principal: barra superior, editor (izquierda) y cajas (derecha).

use crate::mochila::{self, EstadoMochila};
use crate::widgets::*;
use crate::editor;
use boundless::datos::{Datos, Idioma};
use boundless::pk5::Pk5;
use boundless::sav::{Hueco, Sav, HUECOS_CAJA, N_CAJAS};
use eframe::egui::{self, Color32, CornerRadius, RichText, Sense, Stroke, Vec2};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sel {
    Equipo(usize),
    Caja(usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pestana {
    Inicio,
    Movimientos,
    Estadisticas,
    Origen,
    Mochila,
}

struct Mensaje {
    texto: String,
    error: bool,
    hasta: f64,
}

pub struct App {
    datos: &'static Datos,
    idioma: Idioma,
    sav: Option<Sav>,
    ruta: Option<PathBuf>,
    sel: Option<Sel>,
    /// Copia del Pokémon al seleccionarlo, para "Deshacer cambios"
    al_seleccionar: Option<Option<Pk5>>,
    caja: usize,
    pestana: Pestana,
    mochila: EstadoMochila,
    portapapeles: Option<Pk5>,
    nueva_especie: u16,
    nuevo_nivel: u8,
    mensaje: Option<Mensaje>,
    iconos: Iconos,
    ver_avisos: bool,
    pedir_salir: bool,
    salir_ya: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, ruta: Option<String>) -> App {
        aplicar_tema(&cc.egui_ctx);
        let mut app = App {
            datos: Box::leak(Box::new(Datos::cargar())),
            idioma: Idioma::Es,
            sav: None,
            ruta: None,
            sel: None,
            al_seleccionar: None,
            caja: 0,
            pestana: Pestana::Inicio,
            mochila: EstadoMochila::default(),
            portapapeles: None,
            nueva_especie: 25,
            nuevo_nivel: 5,
            mensaje: None,
            iconos: Iconos::default(),
            ver_avisos: false,
            pedir_salir: false,
            salir_ya: false,
        };
        if let Some(r) = ruta {
            app.abrir_ruta(PathBuf::from(r), 0.0);
        }
        app
    }

    fn avisar(&mut self, texto: impl Into<String>, error: bool, ahora: f64) {
        self.mensaje = Some(Mensaje { texto: texto.into(), error, hasta: ahora + if error { 10.0 } else { 5.0 } });
    }

    // ------------------------------------------------------------------
    // Archivo
    // ------------------------------------------------------------------
    fn abrir_ruta(&mut self, ruta: PathBuf, ahora: f64) {
        match std::fs::read(&ruta).map_err(|e| e.to_string()).and_then(Sav::abrir) {
            Ok(s) => {
                let n = s.avisos.len();
                let txt = format!(
                    "Abierta la partida de {} ({} en el equipo, {} en cajas).{}",
                    s.entrenador.nombre,
                    s.equipo.len(),
                    s.n_pokemon_cajas(),
                    if n > 0 { format!(" {n} aviso(s).") } else { String::new() }
                );
                self.sav = Some(s);
                self.ruta = Some(ruta);
                self.caja = 0;
                self.seleccionar(Some(Sel::Equipo(0)));
                self.avisar(txt, false, ahora);
                self.ver_avisos = n > 0;
            }
            Err(e) => self.avisar(format!("No se ha podido abrir: {e}"), true, ahora),
        }
    }

    fn dialogo_abrir(&mut self, ahora: f64) {
        let mut d = rfd::FileDialog::new().add_filter("Partida de melonDS", &["sav"]).add_filter("Todos", &["*"]);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.pick_file() {
            self.abrir_ruta(r, ahora);
        }
    }

    fn guardar_en(&mut self, ruta: PathBuf, ahora: f64) {
        let Some(s) = self.sav.as_mut() else { return };
        // Si se sobrescribe el archivo abierto, se guarda antes una copia .bak
        if Some(&ruta) == self.ruta.as_ref() && ruta.exists() {
            let bak = PathBuf::from(format!("{}.bak", ruta.display()));
            if !bak.exists() {
                if let Err(e) = std::fs::copy(&ruta, &bak) {
                    self.avisar(format!("No se ha podido crear la copia {}: {e}", bak.display()), true, ahora);
                    return;
                }
            }
        }
        let (bytes, cambios) = s.exportar();
        match std::fs::write(&ruta, &bytes) {
            Ok(()) => {
                // Se vuelve a leer lo guardado para comprobarlo
                let comprobado = std::fs::read(&ruta).ok().and_then(|b| Sav::abrir(b).ok());
                let ok = comprobado.map(|c| c.avisos.is_empty()).unwrap_or(false);
                let nombre = ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.ruta = Some(ruta);
                if ok {
                    self.avisar(format!("Guardado «{nombre}» ({cambios} bloque(s) actualizados). Comprobado al releerlo ✔"), false, ahora);
                } else {
                    self.avisar(format!("Guardado «{nombre}», pero al releerlo hay avisos. Revisa antes de usarlo."), true, ahora);
                }
            }
            Err(e) => self.avisar(format!("No se ha podido guardar: {e}"), true, ahora),
        }
    }

    fn dialogo_guardar_como(&mut self, ahora: f64) {
        let nombre = self
            .ruta
            .as_ref()
            .and_then(|r| r.file_stem())
            .map(|s| format!("{} - editado.sav", s.to_string_lossy()))
            .unwrap_or_else(|| "partida editada.sav".into());
        let mut d = rfd::FileDialog::new().add_filter("Partida de melonDS", &["sav"]).set_file_name(nombre);
        if let Some(dir) = self.ruta.as_ref().and_then(|r| r.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(r) = d.save_file() {
            self.guardar_en(r, ahora);
        }
    }

    // ------------------------------------------------------------------
    // Huecos
    // ------------------------------------------------------------------
    fn pk_en(&self, s: Sel) -> Option<&Pk5> {
        let sav = self.sav.as_ref()?;
        match s {
            Sel::Equipo(i) => sav.equipo.get(i)?.pk.as_ref(),
            Sel::Caja(c, h) => sav.cajas[c][h].pk.as_ref(),
        }
    }

    fn seleccionar(&mut self, s: Option<Sel>) {
        self.sel = s;
        self.al_seleccionar = s.map(|s| self.pk_en(s).cloned());
        if let Some(Sel::Caja(c, _)) = s {
            self.caja = c;
        }
        if self.pestana == Pestana::Mochila && s.and_then(|s| self.pk_en(s)).is_some() {
            self.pestana = Pestana::Inicio;
        }
    }

    /// Pone (o quita, con None) un Pokémon en un hueco. Devuelve dónde ha quedado.
    fn poner(&mut self, s: Sel, pk: Option<Pk5>) -> Result<Option<Sel>, String> {
        let datos = self.datos;
        let sav = self.sav.as_mut().ok_or("No hay partida abierta")?;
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
                        return Err("El equipo no puede quedarse vacío: el juego necesita al menos un Pokémon.".into());
                    }
                    sav.equipo.remove(i);
                    Ok(None)
                }
            },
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
                    if pb.is_none() {
                        self.poner(a, None)?;
                    } else {
                        self.poner(a, pb)?;
                    }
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
            Ok(dest) => self.seleccionar(dest.or(Some(b))),
            Err(e) => self.avisar(e, true, ahora),
        }
    }

    fn crear_en(&mut self, s: Sel, ahora: f64) {
        let Some(sav) = self.sav.as_ref() else { return };
        let plantilla = sav.equipo.first().and_then(|h| h.pk.clone());
        let p = boundless::nuevo_pokemon(&self.datos, self.idioma, &sav.entrenador, self.nueva_especie, self.nuevo_nivel, plantilla.as_ref());
        let nombre = Datos::nombre(&self.datos.n(self.idioma).especies, self.nueva_especie as usize);
        match self.poner(s, Some(p)) {
            Ok(dest) => {
                self.seleccionar(dest);
                self.avisar(format!("Creado {nombre} Nv. {}. Edítalo a la izquierda y guarda la partida.", self.nuevo_nivel), false, ahora);
            }
            Err(e) => self.avisar(e, true, ahora),
        }
    }

    fn primer_hueco_libre(&self) -> Option<Sel> {
        let sav = self.sav.as_ref()?;
        if sav.equipo.len() < 6 {
            return Some(Sel::Equipo(sav.equipo.len()));
        }
        for c in (self.caja..N_CAJAS).chain(0..self.caja) {
            if let Some(h) = sav.cajas[c].iter().position(|h| h.pk.is_none()) {
                return Some(Sel::Caja(c, h));
            }
        }
        None
    }

    // ------------------------------------------------------------------
    // Interfaz
    // ------------------------------------------------------------------
    fn barra_superior(&mut self, ui: &mut egui::Ui, ahora: f64) {
        egui::Panel::top("barra")
            .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::symmetric(16, 10)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◓").size(26.0).color(ACENTO));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Boundless Black 2").strong().size(17.0));
                        ui.label(RichText::new("Editor de partidas").small().color(TEXTO_SUAVE));
                    });
                    ui.add_space(18.0);
                    if ui.button("📂  Abrir…").clicked() {
                        self.dialogo_abrir(ahora);
                    }
                    let hay = self.sav.is_some();
                    if ui.add_enabled(hay, egui::Button::new("💾  Guardar como…")).on_hover_text("Guarda en un .sav nuevo (recomendado)").clicked() {
                        self.dialogo_guardar_como(ahora);
                    }
                    if ui
                        .add_enabled(hay, egui::Button::new("Guardar"))
                        .on_hover_text("Sobrescribe el archivo abierto (antes crea una copia .bak)")
                        .clicked()
                    {
                        if let Some(r) = self.ruta.clone() {
                            self.guardar_en(r, ahora);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("idioma")
                            .width(110.0)
                            .selected_text(if self.idioma == Idioma::Es { "Nombres: ES" } else { "Nombres: EN" })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.idioma, Idioma::Es, "Español");
                                ui.selectable_value(&mut self.idioma, Idioma::En, "English");
                            });
                        if let Some(s) = &self.sav {
                            let e = &s.entrenador;
                            let cambios = if s.hay_cambios() { "  ● sin guardar" } else { "" };
                            let nombre = self.ruta.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                            ui.label(RichText::new(cambios).color(AVISO));
                            ui.label(
                                RichText::new(format!("{}  ·  ID {:05}  ·  {}", e.nombre, e.tid, nombre))
                                    .color(TEXTO_SUAVE),
                            );
                            if !s.avisos.is_empty() && ui.small_button(format!("⚠ {}", s.avisos.len())).clicked() {
                                self.ver_avisos = true;
                            }
                        }
                    });
                });
            });
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui, ahora: f64) {
        egui::Panel::bottom("estado")
            .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::symmetric(16, 6)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    match &self.mensaje {
                        Some(m) if m.hasta > ahora => {
                            ui.label(RichText::new(&m.texto).color(if m.error { ERROR } else { OK }));
                        }
                        _ => {
                            ui.label(
                                RichText::new("Clic: seleccionar · Arrastrar: mover/intercambiar · Clic derecho: más opciones · Sin comprobaciones de legalidad")
                                    .small()
                                    .color(TEXTO_SUAVE),
                            );
                        }
                    }
                });
            });
    }

    /// Dibuja un hueco (equipo o caja). Devuelve la respuesta para gestionar clics.
    fn hueco(&mut self, ui: &mut egui::Ui, s: Sel, tam: f32, ahora: f64) {
        let pk = self.pk_en(s).cloned();
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(tam), Sense::click_and_drag());
        let seleccionado = self.sel == Some(s);
        let hover = resp.hovered();
        let dnd_encima = resp.dnd_hover_payload::<Sel>().is_some();
        let fondo = if seleccionado {
            ACENTO_SUAVE
        } else if hover || dnd_encima {
            TARJETA_HOVER
        } else {
            TARJETA
        };
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(10), fondo);
        if seleccionado {
            p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(2.0, ACENTO), egui::StrokeKind::Inside);
        } else if dnd_encima {
            p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.5, ACENTO), egui::StrokeKind::Inside);
        }
        if let Some(pk) = &pk {
            if let Some(tex) = self.iconos.textura(ui.ctx(), &self.datos, pk.especie(), pk.forma()) {
                let lado = (tam - 8.0).min(64.0);
                let r = egui::Rect::from_center_size(rect.center() - Vec2::new(0.0, 3.0), Vec2::splat(lado));
                ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            } else {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("#{}", pk.especie()),
                    egui::FontId::proportional(13.0),
                    TEXTO_SUAVE,
                );
            }
            let nv = pk.nivel(&self.datos);
            ui.painter().text(
                rect.left_bottom() + Vec2::new(5.0, -3.0),
                egui::Align2::LEFT_BOTTOM,
                format!("{nv}"),
                egui::FontId::proportional(11.0),
                TEXTO_SUAVE,
            );
            if pk.es_shiny() {
                ui.painter().text(rect.right_top() + Vec2::new(-5.0, 3.0), egui::Align2::RIGHT_TOP, "★", egui::FontId::proportional(12.0), ORO);
            }
            if pk.objeto() != 0 {
                ui.painter().circle_filled(rect.right_bottom() + Vec2::new(-7.0, -7.0), 3.0, AVISO);
            }
        }
        // Arrastrar y soltar
        if pk.is_some() && resp.drag_started() {
            resp.dnd_set_drag_payload(s);
        }
        if let Some(origen) = resp.dnd_release_payload::<Sel>() {
            self.mover(*origen, s, ahora);
        }
        if resp.clicked() {
            self.seleccionar(Some(s));
        }
        let resp = if let Some(pk) = &pk {
            let datos: &'static Datos = self.datos;
        let n = datos.n(self.idioma);
            let especie = Datos::nombre(&n.especies, pk.especie() as usize);
            let hab = Datos::nombre(&n.habilidades, pk.habilidad() as usize);
            resp.on_hover_text(format!("{} ({especie})\nNv. {} · {}", pk.mote(), pk.nivel(&self.datos), hab))
        } else {
            resp
        };
        resp.context_menu(|ui| {
            if pk.is_some() {
                if ui.button("Editar").clicked() {
                    self.seleccionar(Some(s));
                    ui.close();
                }
                if ui.button("Copiar").clicked() {
                    self.portapapeles = pk.clone();
                    ui.close();
                }
            } else if ui.button(format!("Crear {} aquí", Datos::nombre(&self.datos.n(self.idioma).especies, self.nueva_especie as usize))).clicked() {
                self.crear_en(s, ahora);
                ui.close();
            }
            if self.portapapeles.is_some() && ui.button("Pegar").clicked() {
                let p = self.portapapeles.clone();
                match self.poner(s, p) {
                    Ok(d) => self.seleccionar(d),
                    Err(e) => self.avisar(e, true, ahora),
                }
                ui.close();
            }
            if pk.is_some() && ui.button(RichText::new("Borrar").color(ERROR)).clicked() {
                match self.poner(s, None) {
                    Ok(_) => self.seleccionar(Some(s)),
                    Err(e) => self.avisar(e, true, ahora),
                }
                ui.close();
            }
        });
    }

    fn panel_cajas(&mut self, ui: &mut egui::Ui, ahora: f64) {
        let tam = 62.0;
        let esp = 6.0;
        ui.add_space(6.0);
        titulo_seccion(ui, "Equipo");
        egui::Grid::new("equipo").spacing([esp, esp]).show(ui, |ui| {
            for i in 0..6 {
                self.hueco(ui, Sel::Equipo(i), tam, ahora);
                if i == 5 {
                    ui.end_row();
                }
            }
        });
        ui.add_space(10.0);
        titulo_seccion(ui, "Cajas");
        let nombres = self.sav.as_ref().map(|s| s.nombres_cajas.clone()).unwrap_or_default();
        ui.horizontal(|ui| {
            if ui.button("◀").clicked() {
                self.caja = (self.caja + N_CAJAS - 1) % N_CAJAS;
            }
            egui::ComboBox::from_id_salt("caja")
                .width(6.0 * tam + 5.0 * esp - 90.0)
                .height(400.0)
                .selected_text(nombres.get(self.caja).cloned().unwrap_or_default())
                .show_ui(ui, |ui| {
                    for (i, n) in nombres.iter().enumerate() {
                        let cuenta = self.sav.as_ref().map(|s| s.cajas[i].iter().filter(|h| h.pk.is_some()).count()).unwrap_or(0);
                        ui.selectable_value(&mut self.caja, i, format!("{n}   ({cuenta}/30)"));
                    }
                });
            if ui.button("▶").clicked() {
                self.caja = (self.caja + 1) % N_CAJAS;
            }
        });
        ui.add_space(4.0);
        let c = self.caja;
        egui::Grid::new(("caja", c)).spacing([esp, esp]).show(ui, |ui| {
            for h in 0..HUECOS_CAJA {
                self.hueco(ui, Sel::Caja(c, h), tam, ahora);
                if h % 6 == 5 {
                    ui.end_row();
                }
            }
        });
        ui.add_space(10.0);
        tarjeta(ui, |ui| {
            ui.set_width(6.0 * tam + 5.0 * esp - 28.0);
            titulo_seccion(ui, "Nuevo Pokémon");
            let datos: &'static Datos = self.datos;
        let n = datos.n(self.idioma);
            let total = self.datos.num_especies();
            ui.horizontal(|ui| {
                combo_busqueda(ui, "nueva_especie", &mut self.nueva_especie, &n.especies, 170.0, &|i| i > 0 && i < total);
                ui.label(RichText::new("Nv.").color(TEXTO_SUAVE));
                ui.add(egui::DragValue::new(&mut self.nuevo_nivel).range(1..=100));
            });
            ui.horizontal(|ui| {
                let vacio_sel = self.sel.filter(|&s| self.pk_en(s).is_none());
                if ui.add_enabled(vacio_sel.is_some(), egui::Button::new("Crear en el hueco elegido")).clicked() {
                    if let Some(s) = vacio_sel {
                        self.crear_en(s, ahora);
                    }
                }
                if ui.button("Crear en el primer hueco libre").clicked() {
                    match self.primer_hueco_libre() {
                        Some(s) => self.crear_en(s, ahora),
                        None => self.avisar("No queda ningún hueco libre.", true, ahora),
                    }
                }
            });
        });
    }

    fn cabecera_pokemon(&mut self, ui: &mut egui::Ui, pk: &Pk5, s: Sel, ahora: f64) {
        let datos: &'static Datos = self.datos;
        let n = datos.n(self.idioma);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(96.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(16), TARJETA);
            if let Some(tex) = self.iconos.textura(ui.ctx(), &self.datos, pk.especie(), pk.forma()) {
                ui.painter().image(tex.id(), rect.shrink(4.0), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(pk.mote()).heading().strong());
                    let sexo = ["♂", "♀", ""][pk.sexo().min(2) as usize];
                    let col = if pk.sexo() == 1 { Color32::from_rgb(255, 130, 170) } else { Color32::from_rgb(120, 170, 255) };
                    ui.label(RichText::new(sexo).size(20.0).color(col));
                    if pk.es_shiny() {
                        ui.label(RichText::new("★").size(18.0).color(ORO));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}  ·  #{}  ·  Nv. {}",
                            Datos::nombre(&n.especies, pk.especie() as usize),
                            pk.especie(),
                            pk.nivel(&self.datos)
                        ))
                        .color(TEXTO_SUAVE),
                    );
                    if let Some(p) = self.datos.personal(pk.especie(), pk.forma()) {
                        insignia_tipo(ui, &Datos::nombre(&n.tipos, p.t[0] as usize), p.t[0]);
                        if p.t[1] != p.t[0] {
                            insignia_tipo(ui, &Datos::nombre(&n.tipos, p.t[1] as usize), p.t[1]);
                        }
                    }
                });
                let donde = match s {
                    Sel::Equipo(i) => format!("Equipo, posición {}", i + 1),
                    Sel::Caja(c, h) => format!(
                        "{}, hueco {}",
                        self.sav.as_ref().map(|x| x.nombres_cajas[c].clone()).unwrap_or_default(),
                        h + 1
                    ),
                };
                ui.label(RichText::new(donde).small().color(TEXTO_SUAVE));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                if ui.button(RichText::new("🗑 Borrar").color(ERROR)).clicked() {
                    match self.poner(s, None) {
                        Ok(_) => self.seleccionar(Some(s)),
                        Err(e) => self.avisar(e, true, ahora),
                    }
                }
                if ui.button("📋 Copiar").clicked() {
                    self.portapapeles = Some(pk.clone());
                    self.avisar("Copiado. Clic derecho en otro hueco → Pegar.", false, ahora);
                }
                let cambiado = self.al_seleccionar.as_ref().map(|o| o.as_ref() != Some(pk)).unwrap_or(false);
                if ui.add_enabled(cambiado, egui::Button::new("↶ Deshacer cambios")).on_hover_text("Vuelve a como estaba al seleccionarlo").clicked() {
                    if let Some(orig) = self.al_seleccionar.clone() {
                        let _ = self.poner(s, orig);
                    }
                }
            });
        });
    }

    fn panel_editor(&mut self, ui: &mut egui::Ui, ahora: f64) {
        // Pestañas
        ui.horizontal(|ui| {
            for (p, t) in [
                (Pestana::Inicio, "Inicio"),
                (Pestana::Movimientos, "Movimientos"),
                (Pestana::Estadisticas, "Estadísticas"),
                (Pestana::Origen, "Origen / EO"),
                (Pestana::Mochila, "🎒 Mochila"),
            ] {
                let activo = self.pestana == p;
                let txt = RichText::new(t).size(15.0).color(if activo { Color32::WHITE } else { TEXTO_SUAVE });
                if ui.add(egui::Button::new(txt).selected(activo).frame(activo)).clicked() {
                    self.pestana = p;
                }
            }
        });
        ui.separator();

        if self.pestana == Pestana::Mochila {
            let mut msg = None;
            if let Some(sav) = self.sav.as_mut() {
                mochila::mostrar(ui, sav, &self.datos, self.idioma, &mut self.mochila, &mut msg);
            }
            if let Some(m) = msg {
                self.avisar(m, false, ahora);
            }
            return;
        }

        let Some(s) = self.sel else {
            ui.label(RichText::new("Elige un hueco del equipo o de una caja (a la derecha).").color(TEXTO_SUAVE));
            return;
        };
        let Some(orig) = self.pk_en(s).cloned() else {
            // Hueco vacío
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Hueco vacío").heading());
                ui.label(RichText::new("Elige especie y nivel y crea un Pokémon aquí.").color(TEXTO_SUAVE));
                ui.add_space(10.0);
                let datos: &'static Datos = self.datos;
        let n = datos.n(self.idioma);
                let total = self.datos.num_especies();
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 420.0).max(0.0) / 2.0);
                    combo_busqueda(ui, "especie_vacio", &mut self.nueva_especie, &n.especies, 220.0, &|i| i > 0 && i < total);
                    ui.label("Nv.");
                    ui.add(egui::DragValue::new(&mut self.nuevo_nivel).range(1..=100));
                    if ui.button(RichText::new("＋ Crear").strong()).clicked() {
                        self.crear_en(s, ahora);
                    }
                });
                if let Some(p) = self.portapapeles.clone() {
                    ui.add_space(6.0);
                    if ui.button(format!("Pegar «{}»", p.mote())).clicked() {
                        match self.poner(s, Some(p)) {
                            Ok(d) => self.seleccionar(d),
                            Err(e) => self.avisar(e, true, ahora),
                        }
                    }
                }
            });
            return;
        };

        self.cabecera_pokemon(ui, &orig, s, ahora);
        ui.add_space(8.0);
        // Se puede haber borrado desde la cabecera
        let Some(orig) = self.pk_en(s).cloned() else { return };
        let mut pk = orig.clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.pestana {
                    Pestana::Inicio => editor::inicio(ui, &self.datos, self.idioma, &mut pk),
                    Pestana::Movimientos => editor::movimientos(ui, &self.datos, self.idioma, &mut pk),
                    Pestana::Estadisticas => editor::estadisticas(ui, &self.datos, self.idioma, &mut pk),
                    Pestana::Origen => editor::origen(ui, &self.datos, self.idioma, &mut pk),
                    Pestana::Mochila => {}
                }
            });
        });
        if pk != orig {
            if let Some(sav) = self.sav.as_mut() {
                match s {
                    Sel::Equipo(i) => {
                        pk.actualizar_equipo(&self.datos);
                        if let Some(h) = sav.equipo.get_mut(i) {
                            h.pk = Some(pk);
                        }
                    }
                    Sel::Caja(c, h) => sav.cajas[c][h].pk = Some(pk),
                }
            }
        }
    }

    fn bienvenida(&mut self, ui: &mut egui::Ui, ahora: f64) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.22);
            ui.label(RichText::new("◓").size(64.0).color(ACENTO));
            ui.label(RichText::new("Editor de partidas de Boundless Black 2").heading().strong());
            ui.add_space(6.0);
            ui.label(RichText::new("Abre el .sav de melonDS (1 MB). El archivo original no se toca hasta que guardes.").color(TEXTO_SUAVE));
            ui.add_space(16.0);
            if ui.add(egui::Button::new(RichText::new("📂  Abrir partida…").size(17.0)).min_size(Vec2::new(220.0, 44.0))).clicked() {
                self.dialogo_abrir(ahora);
            }
            ui.add_space(10.0);
            ui.label(RichText::new("También puedes arrastrar el archivo .sav a esta ventana.").small().color(TEXTO_SUAVE));
        });
    }

    fn ventanas(&mut self, ctx: &egui::Context, ahora: f64) {
        if self.ver_avisos {
            let avisos = self.sav.as_ref().map(|s| s.avisos.clone()).unwrap_or_default();
            let mut abierto = true;
            egui::Window::new("Avisos al abrir la partida").open(&mut abierto).collapsible(false).default_width(480.0).show(ctx, |ui| {
                for a in &avisos {
                    ui.label(format!("• {a}"));
                }
                if avisos.is_empty() {
                    ui.label("Sin avisos.");
                }
            });
            self.ver_avisos = abierto;
        }
        if self.pedir_salir {
            egui::Modal::new(egui::Id::unique("modal_salir")).show(ctx, |ui| {
                ui.set_width(360.0);
                ui.heading("Hay cambios sin guardar");
                ui.label("¿Quieres salir igualmente? Se perderán los cambios.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Guardar como…").clicked() {
                        self.pedir_salir = false;
                        self.dialogo_guardar_como(ahora);
                    }
                    if ui.button(RichText::new("Salir sin guardar").color(ERROR)).clicked() {
                        self.salir_ya = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.button("Cancelar").clicked() {
                        self.pedir_salir = false;
                    }
                });
            });
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ahora = ctx.input(|i| i.time);

        // Archivo arrastrado a la ventana
        let soltado = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(r) = soltado {
            self.abrir_ruta(r, ahora);
        }
        // Cerrar con cambios pendientes
        if ctx.input(|i| i.viewport().close_requested()) && !self.salir_ya {
            if self.sav.as_ref().map(|s| s.hay_cambios()).unwrap_or(false) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pedir_salir = true;
            }
        }
        // Atajos de teclado
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.dialogo_abrir(ahora);
        }
        if self.sav.is_some() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.dialogo_guardar_como(ahora);
        }

        self.barra_superior(ui, ahora);
        self.barra_estado(ui, ahora);
        if self.sav.is_none() {
            egui::CentralPanel::default().show(ui, |ui| self.bienvenida(ui, ahora));
        } else {
            egui::Panel::right("cajas")
                .resizable(false)
                .exact_size(6.0 * 62.0 + 5.0 * 6.0 + 32.0)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(14)))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.panel_cajas(ui, ahora));
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(FONDO).inner_margin(egui::Margin::same(18)))
                .show(ui, |ui| self.panel_editor(ui, ahora));
        }
        self.ventanas(&ctx, ahora);
        if let Some(m) = &self.mensaje {
            if m.hasta > ahora {
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
    }
}
