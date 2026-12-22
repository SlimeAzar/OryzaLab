//! Piezas de interfaz reutilizables: tema azul oscuro, glifos dibujados
//! (sin emojis), combos con búsqueda e iconos de Pokémon.

use crate::plataforma::{compacto, movil};
use boundless::i18n::tx;
use boundless::datos::Datos;
use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, TextureHandle, Vec2};
use std::collections::HashMap;

// Paleta: todo en la misma gama de azules, en modo oscuro o claro
static CLARO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static ICONOS_EN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn modo_claro() -> bool {
    CLARO.load(std::sync::atomic::Ordering::Relaxed)
}
/// Idioma de los iconos de tipo (inglés si los nombres están en inglés)
pub fn set_iconos_en(en: bool) {
    ICONOS_EN.store(en, std::sync::atomic::Ordering::Relaxed);
    // y de toda la interfaz
    boundless::i18n::set_ingles(en);
}
fn idioma_iconos() -> boundless::datos::Idioma {
    if ICONOS_EN.load(std::sync::atomic::Ordering::Relaxed) {
        boundless::datos::Idioma::En
    } else {
        boundless::datos::Idioma::Es
    }
}

macro_rules! color {
    ($n:ident, ($a:expr, $b:expr, $c:expr), ($d:expr, $e:expr, $f:expr)) => {
        #[allow(non_snake_case)]
        pub fn $n() -> Color32 {
            if modo_claro() { Color32::from_rgb($d, $e, $f) } else { Color32::from_rgb($a, $b, $c) }
        }
    };
}
color!(FONDO, (13, 20, 34), (232, 237, 245));
// Barra superior: un poco más oscura que el contenido, para que la pestaña
// abierta (del color del contenido) se vea unida a él
color!(BARRA, (8, 13, 24), (212, 221, 234));
color!(PANEL, (18, 27, 45), (245, 248, 252));
color!(TARJETA, (25, 37, 60), (255, 255, 255));
color!(TARJETA_HOVER, (33, 49, 78), (222, 232, 248));
color!(BORDE, (42, 60, 92), (196, 207, 225));
color!(ACENTO, (98, 148, 230), (46, 100, 200));
color!(ACENTO_SUAVE, (36, 60, 102), (204, 220, 247));
color!(TEXTO, (214, 224, 240), (22, 30, 46));
color!(TEXTO_SUAVE, (140, 160, 192), (86, 100, 126));
color!(GLIFO, (176, 192, 218), (66, 86, 122));
color!(OK, (120, 200, 170), (30, 140, 100));
color!(AVISO, (232, 196, 120), (176, 116, 10));
color!(ERROR, (236, 120, 130), (196, 50, 64));
color!(ORO, (240, 208, 110), (196, 150, 20));
color!(AZUL_MACHO, (110, 160, 245), (40, 100, 220));
color!(ROSA_HEMBRA, (240, 130, 170), (214, 70, 130));

pub fn aplicar_tema(ctx: &egui::Context, claro: bool) {
    CLARO.store(claro, std::sync::atomic::Ordering::Relaxed);
    // Se usa el estilo "oscuro" de egui en los dos modos y se le ponen los
    // colores propios, para que todo cambie a la vez
    ctx.set_theme(egui::Theme::Dark);
    let mut v = if claro { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.override_text_color = Some(TEXTO());
    v.panel_fill = PANEL();
    v.window_fill = PANEL();
    v.extreme_bg_color = FONDO();
    v.faint_bg_color = if claro { Color32::from_rgb(230, 236, 247) } else { Color32::from_rgb(21, 32, 53) };
    v.code_bg_color = FONDO();
    v.selection.bg_fill = ACENTO_SUAVE();
    v.selection.stroke = Stroke::new(1.0, ACENTO());
    v.hyperlink_color = ACENTO();
    v.window_stroke = Stroke::new(1.0, BORDE());
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(6);
    let r = CornerRadius::same(5);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
        w.fg_stroke = Stroke::new(1.0, TEXTO());
    }
    v.widgets.noninteractive.bg_fill = PANEL();
    v.widgets.noninteractive.weak_bg_fill = PANEL();
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDE());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXTO_SUAVE());
    v.widgets.inactive.bg_fill = TARJETA();
    v.widgets.inactive.weak_bg_fill = TARJETA();
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDE());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, GLIFO());
    v.widgets.hovered.bg_fill = TARJETA_HOVER();
    v.widgets.hovered.weak_bg_fill = TARJETA_HOVER();
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACENTO());
    v.widgets.active.bg_fill = ACENTO_SUAVE();
    v.widgets.active.weak_bg_fill = ACENTO_SUAVE();
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACENTO());
    v.widgets.open.bg_fill = ACENTO_SUAVE();
    v.widgets.open.weak_bg_fill = ACENTO_SUAVE();
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(10.0, 4.0);
        s.spacing.interact_size.y = 24.0;
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        s.text_styles.insert(TextStyle::Body, FontId::new(14.0, Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(14.0, Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(11.5, Proportional));
        s.text_styles.insert(TextStyle::Heading, FontId::new(19.0, Proportional));
        // Con el dedo hace falta más sitio
        if movil() {
            s.spacing.interact_size = Vec2::new(46.0, 34.0);
            s.spacing.button_padding = Vec2::new(12.0, 7.0);
            s.spacing.icon_width = 20.0;
            s.spacing.icon_width_inner = 12.0;
            s.spacing.slider_width = 130.0;
            s.text_styles.insert(TextStyle::Small, FontId::new(12.5, Proportional));
        }
    });
}

/// Colores de los 18 tipos (orden del juego), algo apagados para el tema.
pub fn color_tipo(t: u8) -> Color32 {
    const C: [(u8, u8, u8); 18] = [
        (168, 167, 122), (194, 46, 40), (169, 143, 243), (163, 62, 161), (226, 191, 101), (182, 161, 54),
        (166, 185, 26), (115, 87, 151), (183, 183, 206), (238, 129, 48), (99, 144, 240), (122, 199, 76),
        (247, 208, 44), (249, 85, 135), (150, 217, 214), (111, 53, 252), (112, 87, 70), (214, 133, 173),
    ];
    let (r, g, b) = C.get(t as usize).copied().unwrap_or((120, 120, 120));
    Color32::from_rgb(r, g, b)
}

/// Textura RGBA guardada en la memoria de egui (se crea la primera vez).
fn textura_rgba(ctx: &egui::Context, clave: (&'static str, usize), w: usize, h: usize, px: Option<&[u8]>) -> Option<TextureHandle> {
    let id = egui::Id::unique(("textura", clave.0, clave.1));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let img = egui::ColorImage::from_rgba_unmultiplied([w, h], px?);
    let t = ctx.load_texture(format!("{}-{}", clave.0, clave.1), img, egui::TextureOptions::NEAREST);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Icono de tipo (0-17) o categoría (18 + cat) en el idioma de los nombres.
fn textura_tipo(ctx: &egui::Context, i: usize) -> Option<TextureHandle> {
    let idioma = idioma_iconos();
    let clave = if idioma == boundless::datos::Idioma::En { "tipo-en" } else { "tipo-es" };
    textura_rgba(ctx, (clave, i), 32, 16, boundless::datos::icono_tipo(i, idioma))
}

/// Icono de una Poké Ball (1-16).
pub fn textura_ball(ctx: &egui::Context, ball: u8) -> Option<TextureHandle> {
    textura_rgba(ctx, ("ball", ball as usize), 32, 32, boundless::datos::icono_ball(ball))
}

/// Icono de un objeto (de la ROM).
pub fn textura_objeto(ctx: &egui::Context, obj: u16) -> Option<TextureHandle> {
    if obj == 0 {
        return None;
    }
    let px = boundless::datos::icono_objeto(obj);
    textura_rgba(ctx, ("objeto", obj as usize), 32, 32, px.as_deref())
}

/// Dibuja el icono de un objeto (o un hueco del mismo tamaño).
pub fn icono_objeto(ui: &mut egui::Ui, obj: u16, lado: f32) {
    match textura_objeto(ui.ctx(), obj) {
        Some(t) => {
            ui.image((t.id(), egui::vec2(lado, lado)));
        }
        None => {
            ui.allocate_exact_size(egui::vec2(lado, lado), Sense::hover());
        }
    }
}

/// Fondo de caja del juego (0-23).
pub fn textura_fondo(ctx: &egui::Context, i: usize) -> Option<TextureHandle> {
    use boundless::datos::{FONDO_H, FONDO_W};
    textura_rgba(ctx, ("fondo", i), FONDO_W, FONDO_H, boundless::datos::fondo_caja(i))
}

/// Icono de tipo del juego (en español); si falta, una etiqueta de color.
pub fn insignia_tipo(ui: &mut egui::Ui, nombre: &str, t: u8) {
    insignia_tipo_tam(ui, nombre, t, 1.5);
}

pub fn insignia_tipo_tam(ui: &mut egui::Ui, nombre: &str, t: u8, escala: f32) {
    if (t as usize) < 18 {
        if let Some(tex) = textura_tipo(ui.ctx(), t as usize) {
            ui.image((tex.id(), vec2(32.0 * escala, 16.0 * escala))).on_hover_text(nombre);
            return;
        }
    }
    let c = color_tipo(t);
    egui::Frame::new()
        .fill(c.gamma_multiply(0.85))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(nombre.to_uppercase()).color(Color32::from_rgb(14, 18, 28)).strong().size(10.5));
        });
}

/// Icono de categoría del movimiento: 0 Estado, 1 Físico, 2 Especial.
pub fn insignia_categoria(ui: &mut egui::Ui, cat: u8) {
    let nombre = ["Estado", "Físico", "Especial"].get(cat as usize).map(|n| boundless::i18n::t(n)).unwrap_or("?");
    match textura_tipo(ui.ctx(), 18 + cat as usize).filter(|_| cat < 3) {
        Some(tex) => {
            ui.image((tex.id(), vec2(48.0, 24.0))).on_hover_text(nombre);
        }
        None => {
            ui.label(RichText::new(nombre).small().color(TEXTO_SUAVE()));
        }
    }
}

/// Etiqueta alineada a la derecha.
pub fn etiqueta(ui: &mut egui::Ui, t: &str) {
    if compacto() {
        if !t.is_empty() {
            ui.label(RichText::new(t).small().color(TEXTO_SUAVE()));
        }
        return;
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(RichText::new(t).color(TEXTO_SUAVE()));
    });
}

pub fn titulo_seccion(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(12.0).strong().color(TEXTO_SUAVE()));
}

pub fn marco<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(TARJETA().gamma_multiply(0.7))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .stroke(Stroke::new(1.0, BORDE()))
        .show(ui, add)
        .inner
}

// ----------------------------------------------------------------------
// Glifos vectoriales (sustituyen a los emojis)
// ----------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq)]
pub enum Glifo {
    Izquierda,
    Derecha,
    Estrella,
    Macho,
    Hembra,
    Abrir,
    Guardar,
    Papelera,
    Copiar,
    Deshacer,
    Dados,
    Buscar,
    Mas,
    Mochila,
    Sol,
    Luna,
    Planeta,
    Minimizar,
    Maximizar,
    Restaurar,
    Cerrar,
}

/// Símbolo de información (una «i» en un círculo) que muestra `texto` al
/// pasar el ratón por encima.
pub fn info(ui: &mut egui::Ui, texto: &str) -> egui::Response {
    let tocar = movil();
    let (lado, sentido) = if tocar { (28.0, egui::Sense::click()) } else { (16.0, egui::Sense::hover()) };
    let (r, resp) = ui.allocate_exact_size(vec2(lado, lado), sentido);
    let color = if resp.hovered() { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
    let p = ui.painter();
    p.circle_stroke(r.center(), 7.0, egui::Stroke::new(1.3, color));
    p.text(r.center() + vec2(0.0, 0.5), egui::Align2::CENTER_CENTER, "i", egui::FontId::proportional(11.0), color);
    if tocar {
        egui::Popup::menu(&resp).show(|ui| {
            ui.set_max_width(300.0);
            ui.add(egui::Label::new(texto).wrap());
        });
        return resp;
    }
    resp.on_hover_ui(|ui| {
        ui.set_max_width(340.0);
        ui.label(texto);
    })
}

pub fn estrella(p: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(c + vec2(a.cos(), a.sin()) * rr);
    }
    // Se pinta como abanico de triángulos (la estrella no es convexa)
    for i in 0..10 {
        p.add(Shape::convex_polygon(vec![c, pts[i], pts[(i + 1) % 10]], color, Stroke::NONE));
    }
}

pub fn pintar_glifo(p: &egui::Painter, rect: Rect, g: Glifo, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) / 2.0;
    let st = Stroke::new(1.6, color);
    match g {
        Glifo::Izquierda => {
            p.add(Shape::convex_polygon(vec![c + vec2(-s * 0.5, 0.0), c + vec2(s * 0.4, -s * 0.6), c + vec2(s * 0.4, s * 0.6)], color, Stroke::NONE));
        }
        Glifo::Derecha => {
            p.add(Shape::convex_polygon(vec![c + vec2(s * 0.5, 0.0), c + vec2(-s * 0.4, s * 0.6), c + vec2(-s * 0.4, -s * 0.6)], color, Stroke::NONE));
        }
        Glifo::Estrella => estrella(p, c, s * 0.9, color),
        Glifo::Macho => {
            let o = c + vec2(-s * 0.2, s * 0.2);
            p.circle_stroke(o, s * 0.45, st);
            let a = c + vec2(s * 0.12, -s * 0.12);
            let b = c + vec2(s * 0.7, -s * 0.7);
            p.line_segment([a, b], st);
            p.line_segment([b, b + vec2(-s * 0.4, 0.0)], st);
            p.line_segment([b, b + vec2(0.0, s * 0.4)], st);
        }
        Glifo::Hembra => {
            let o = c + vec2(0.0, -s * 0.25);
            p.circle_stroke(o, s * 0.42, st);
            p.line_segment([o + vec2(0.0, s * 0.42), c + vec2(0.0, s * 0.85)], st);
            p.line_segment([c + vec2(-s * 0.3, s * 0.55), c + vec2(s * 0.3, s * 0.55)], st);
        }
        Glifo::Abrir => {
            let r = Rect::from_center_size(c + vec2(0.0, s * 0.1), vec2(s * 1.5, s * 1.1));
            p.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.line_segment([r.left_top() + vec2(0.0, 0.0), r.left_top() + vec2(s * 0.5, -s * 0.3)], st);
            p.line_segment([r.left_top() + vec2(s * 0.5, -s * 0.3), r.left_top() + vec2(s * 0.8, 0.0)], st);
        }
        Glifo::Guardar => {
            let r = Rect::from_center_size(c, vec2(s * 1.4, s * 1.4));
            p.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.rect_filled(Rect::from_min_size(r.left_top() + vec2(s * 0.35, 0.0), vec2(s * 0.7, s * 0.45)), CornerRadius::ZERO, color);
            p.rect_stroke(Rect::from_min_size(r.left_top() + vec2(s * 0.25, s * 0.75), vec2(s * 0.9, s * 0.5)), CornerRadius::ZERO, st, egui::StrokeKind::Middle);
        }
        Glifo::Papelera => {
            let r = Rect::from_center_size(c + vec2(0.0, s * 0.15), vec2(s * 1.0, s * 1.2));
            p.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.line_segment([c + vec2(-s * 0.7, -s * 0.55), c + vec2(s * 0.7, -s * 0.55)], st);
            p.line_segment([c + vec2(-s * 0.2, -s * 0.75), c + vec2(s * 0.2, -s * 0.75)], st);
        }
        Glifo::Copiar => {
            p.rect_stroke(Rect::from_center_size(c + vec2(-s * 0.2, -s * 0.2), vec2(s, s * 1.1)), CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.rect_stroke(Rect::from_center_size(c + vec2(s * 0.25, s * 0.25), vec2(s, s * 1.1)), CornerRadius::same(2), st, egui::StrokeKind::Middle);
        }
        Glifo::Deshacer => {
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = std::f32::consts::PI * (0.15 + 1.1 * i as f32 / 12.0);
                    c + vec2(-a.cos(), -a.sin()) * s * 0.65 + vec2(0.0, s * 0.2)
                })
                .collect();
            let fin = pts[0];
            p.add(Shape::line(pts, st));
            p.add(Shape::convex_polygon(vec![fin + vec2(-s * 0.35, -s * 0.1), fin + vec2(s * 0.2, -s * 0.35), fin + vec2(s * 0.1, s * 0.25)], color, Stroke::NONE));
        }
        Glifo::Dados => {
            let r = Rect::from_center_size(c, vec2(s * 1.4, s * 1.4));
            p.rect_stroke(r, CornerRadius::same(3), st, egui::StrokeKind::Middle);
            for d in [vec2(-0.35, -0.35), vec2(0.35, 0.35), vec2(0.0, 0.0)] {
                p.circle_filled(c + d * s, s * 0.13, color);
            }
        }
        Glifo::Buscar => {
            p.circle_stroke(c + vec2(-s * 0.15, -s * 0.15), s * 0.5, st);
            p.line_segment([c + vec2(s * 0.22, s * 0.22), c + vec2(s * 0.7, s * 0.7)], Stroke::new(2.2, color));
        }
        Glifo::Mas => {
            p.line_segment([c + vec2(-s * 0.6, 0.0), c + vec2(s * 0.6, 0.0)], Stroke::new(2.0, color));
            p.line_segment([c + vec2(0.0, -s * 0.6), c + vec2(0.0, s * 0.6)], Stroke::new(2.0, color));
        }
        Glifo::Sol => {
            p.circle_filled(c, s * 0.3, color);
            let st = Stroke::new(1.4, color);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * s * 0.52, c + d * s * 0.9], st);
            }
        }
        Glifo::Luna => {
            // Media luna: círculo con otro "mordisco" del color de fondo
            p.circle_filled(c, s * 0.62, color);
            p.circle_filled(c + vec2(s * 0.32, -s * 0.24), s * 0.52, FONDO());
        }
        Glifo::Planeta => {
            // Globo terráqueo: círculo, ecuador, paralelos y un meridiano
            let st = Stroke::new(1.3, color);
            let r = s * 0.8;
            p.circle_stroke(c, r, st);
            p.line_segment([c + vec2(-r, 0.0), c + vec2(r, 0.0)], st);
            for y in [-0.5f32, 0.5] {
                let w = r * (1.0 - y * y).sqrt();
                p.line_segment([c + vec2(-w * 0.92, y * r), c + vec2(w * 0.92, y * r)], st);
            }
            p.add(egui::Shape::ellipse_stroke(c, vec2(r * 0.42, r), st));
        }
        Glifo::Minimizar => {
            p.line_segment([c + vec2(-s * 0.55, 0.0), c + vec2(s * 0.55, 0.0)], Stroke::new(1.2, color));
        }
        Glifo::Maximizar => {
            p.rect_stroke(Rect::from_center_size(c, vec2(s * 1.1, s * 1.1)), CornerRadius::same(1), Stroke::new(1.2, color), egui::StrokeKind::Middle);
        }
        Glifo::Restaurar => {
            let st = Stroke::new(1.2, color);
            p.rect_stroke(Rect::from_center_size(c + vec2(-s * 0.12, s * 0.12), vec2(s * 0.9, s * 0.9)), CornerRadius::same(1), st, egui::StrokeKind::Middle);
            p.line_segment([c + vec2(-s * 0.33, -s * 0.33), c + vec2(-s * 0.33, -s * 0.57)], st);
            p.line_segment([c + vec2(-s * 0.33, -s * 0.57), c + vec2(s * 0.57, -s * 0.57)], st);
            p.line_segment([c + vec2(s * 0.57, -s * 0.57), c + vec2(s * 0.57, s * 0.33)], st);
            p.line_segment([c + vec2(s * 0.57, s * 0.33), c + vec2(s * 0.33, s * 0.33)], st);
        }
        Glifo::Cerrar => {
            let st = Stroke::new(1.3, color);
            p.line_segment([c + vec2(-s * 0.55, -s * 0.55), c + vec2(s * 0.55, s * 0.55)], st);
            p.line_segment([c + vec2(s * 0.55, -s * 0.55), c + vec2(-s * 0.55, s * 0.55)], st);
        }
        Glifo::Mochila => {
            let r = Rect::from_center_size(c + vec2(0.0, s * 0.15), vec2(s * 1.3, s * 1.3));
            p.rect_stroke(r, CornerRadius::same(4), st, egui::StrokeKind::Middle);
            p.line_segment([r.center_top() + vec2(-s * 0.3, 0.0), r.center_top() + vec2(-s * 0.3, -s * 0.3)], st);
            p.line_segment([r.center_top() + vec2(s * 0.3, 0.0), r.center_top() + vec2(s * 0.3, -s * 0.3)], st);
            p.line_segment([r.center_top() + vec2(-s * 0.3, -s * 0.3), r.center_top() + vec2(s * 0.3, -s * 0.3)], st);
            p.line_segment([r.left_center(), r.right_center()], st);
        }
    }
}

/// Glifo suelto del tamaño del texto.
pub fn glifo(ui: &mut egui::Ui, g: Glifo, tam: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(tam), Sense::hover());
    pintar_glifo(ui.painter(), rect, g, color);
    resp
}

/// Botón pequeño (de tamaño normal en pantallas táctiles).
pub fn boton_chico(ui: &mut egui::Ui, t: impl Into<String>) -> Response {
    if movil() { ui.button(t.into()) } else { ui.small_button(t.into()) }
}

/// Botón con glifo dibujado y texto opcional.
pub fn boton(ui: &mut egui::Ui, g: Glifo, texto: &str) -> Response {
    boton_color(ui, g, texto, GLIFO())
}

pub fn boton_color(ui: &mut egui::Ui, g: Glifo, texto: &str, color: Color32) -> Response {
    let font = egui::FontId::proportional(14.0);
    let galley = ui.painter().layout_no_wrap(texto.to_owned(), font, color);
    let gl = 14.0;
    let pad = vec2(9.0, 4.0);
    let ancho = pad.x * 2.0 + gl + if texto.is_empty() { 0.0 } else { 6.0 + galley.size().x };
    let alto = if movil() { 34.0 } else { 26.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(ancho, alto), Sense::click());
    let vis = ui.style().interact(&resp);
    ui.painter().rect(rect, CornerRadius::same(5), vis.weak_bg_fill, vis.bg_stroke, egui::StrokeKind::Inside);
    let gr = Rect::from_min_size(pos2(rect.left() + pad.x, rect.center().y - gl / 2.0), Vec2::splat(gl));
    pintar_glifo(ui.painter(), gr, g, color);
    if !texto.is_empty() {
        ui.painter().galley(pos2(gr.right() + 6.0, rect.center().y - galley.size().y / 2.0), galley, color);
    }
    resp
}

/// Una fila; en pantallas estrechas pasa a la línea siguiente lo que no cabe.
pub fn fila<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    if compacto() {
        ui.horizontal_wrapped(add)
    } else {
        ui.horizontal(add)
    }
}

/// Tablas anchas: en pantallas estrechas se desplazan de lado.
pub fn ancha(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    if compacto() {
        egui::ScrollArea::horizontal().id_salt(id).auto_shrink([false, true]).show(ui, add);
    } else {
        add(ui);
    }
}

/// Quita tildes y pasa a minúsculas para buscar.
pub fn normalizar(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Lista desplegable con buscador. Devuelve true si cambia.
pub fn combo_busqueda(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    valor: &mut u16,
    lista: &[String],
    ancho: f32,
    incluir: &dyn Fn(usize) -> bool,
) -> bool {
    combo_busqueda_ex(ui, id, valor, lista, ancho, incluir, false)
}

/// Igual que `combo_busqueda`, pero con el icono de cada objeto en la lista.
pub fn combo_objetos(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    valor: &mut u16,
    lista: &[String],
    ancho: f32,
    incluir: &dyn Fn(usize) -> bool,
) -> bool {
    combo_busqueda_ex(ui, id, valor, lista, ancho, incluir, true)
}

fn combo_busqueda_ex(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    valor: &mut u16,
    lista: &[String],
    ancho: f32,
    incluir: &dyn Fn(usize) -> bool,
    iconos: bool,
) -> bool {
    let mut cambiado = false;
    let id = ui.make_persistent_id(id);
    let fid = id.with("filtro");
    let actual = Datos::nombre(lista, *valor as usize);
    let r = egui::ComboBox::from_id_salt(id)
        .width(ancho)
        // Más alto que el contenido (buscador + lista de 300 px) para que la
        // lista desplegable no tenga su propio scroll dentro del de la lista
        .height(480.0)
        .selected_text(actual)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            let primera = ui.data(|d| d.get_temp::<String>(fid)).is_none();
            let mut f: String = ui.data(|d| d.get_temp(fid)).unwrap_or_default();
            let te = ui.add(egui::TextEdit::singleline(&mut f).hint_text(tx("Buscar por nombre o número", "Search by name or number")).desired_width(ancho.max(220.0)));
            // En el teléfono el teclado taparía la lista
            if primera && !movil() {
                te.request_focus();
            }
            ui.data_mut(|d| d.insert_temp(fid, f.clone()));
            let nf = normalizar(f.trim());
            let num: Option<usize> = nf.trim_start_matches('#').parse().ok();
            let filas: Vec<usize> = (0..lista.len())
                .filter(|&i| incluir(i) || i == *valor as usize)
                .filter(|&i| nf.is_empty() || num == Some(i) || normalizar(&lista[i]).contains(&nf))
                .collect();
            let alto = if movil() { 34.0 } else if iconos { 26.0 } else { ui.text_style_height(&egui::TextStyle::Body) + 4.0 };
            // El id cambia con la búsqueda: la lista vuelve arriba al filtrar
            egui::ScrollArea::vertical()
                .id_salt(("filas", nf.clone()))
                .max_height(300.0)
                .auto_shrink([false, true])
                .show_rows(ui, alto, filas.len(), |ui, rango| {
                for &i in &filas[rango] {
                    let texto = format!("{}   #{}", Datos::nombre(lista, i), i);
                    let pulsado = if iconos {
                        ui.horizontal(|ui| {
                            icono_objeto(ui, i as u16, 22.0);
                            ui.selectable_label(i == *valor as usize, texto).clicked()
                        })
                        .inner
                    } else {
                        ui.selectable_label(i == *valor as usize, texto).clicked()
                    };
                    if pulsado {
                        *valor = i as u16;
                        cambiado = true;
                        ui.close();
                    }
                }
            });
            if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(&i) = filas.first() {
                    *valor = i as u16;
                    cambiado = true;
                    ui.close();
                }
            }
        });
    if r.inner.is_none() {
        ui.data_mut(|d| d.remove::<String>(fid));
    }
    cambiado
}

/// Lista desplegable con buscador sobre pares (código, nombre).
pub fn combo_codigos(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    valor: &mut u16,
    opciones: &[(u16, String)],
    actual: String,
    ancho: f32,
) -> bool {
    let mut cambiado = false;
    let id = ui.make_persistent_id(id);
    let fid = id.with("filtro");
    let r = egui::ComboBox::from_id_salt(id)
        .width(ancho)
        .height(480.0)
        .selected_text(actual)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            let primera = ui.data(|d| d.get_temp::<String>(fid)).is_none();
            let mut f: String = ui.data(|d| d.get_temp(fid)).unwrap_or_default();
            let te = ui.add(egui::TextEdit::singleline(&mut f).hint_text(tx("Buscar", "Search")).desired_width(ancho.max(220.0)));
            // En el teléfono el teclado taparía la lista
            if primera && !movil() {
                te.request_focus();
            }
            ui.data_mut(|d| d.insert_temp(fid, f.clone()));
            let nf = normalizar(f.trim());
            let filas: Vec<&(u16, String)> = opciones.iter().filter(|(c, n)| nf.is_empty() || normalizar(n).contains(&nf) || c.to_string() == nf).collect();
            let alto = if movil() { 34.0 } else { ui.text_style_height(&egui::TextStyle::Body) + 4.0 };
            egui::ScrollArea::vertical()
                .id_salt(("filas", nf.clone()))
                .max_height(300.0)
                .auto_shrink([false, true])
                .show_rows(ui, alto, filas.len(), |ui, rango| {
                    for (c, n) in &filas[rango] {
                        if ui.selectable_label(*c == *valor, n.as_str()).clicked() {
                            *valor = *c;
                            cambiado = true;
                            ui.close();
                        }
                    }
                });
            if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some((c, _)) = filas.first() {
                    *valor = *c;
                    cambiado = true;
                    ui.close();
                }
            }
        });
    if r.inner.is_none() {
        ui.data_mut(|d| d.remove::<String>(fid));
    }
    cambiado
}

// ----------------------------------------------------------------------
// Iconos de Pokémon (a/0/0/7). Si se conoce la paleta del icono se pinta
// con sus colores reales; si no, con el sombreado medio teñido del tipo.
// ----------------------------------------------------------------------
pub const PALETAS: [[u16; 16]; 3] = [
    [0x1e69, 0x7fff, 0x17de, 0x52df, 0x5ef7, 0x7f14, 0x165e, 0x2297, 0x4ddd, 0x4ead, 0x7df1, 0x3a10, 0x219a, 0x652c, 0x2d8c, 0x2108],
    [0x662b, 0x7fff, 0x57de, 0x179e, 0x27d2, 0x375a, 0x5ef7, 0x7a5e, 0x2733, 0x2e97, 0x4ddd, 0x266f, 0x39ce, 0x153c, 0x2d8c, 0x2108],
    [0x426c, 0x7fff, 0x17de, 0x471d, 0x5af7, 0x7ab4, 0x6698, 0x16b8, 0x299e, 0x65f2, 0x2e16, 0x3def, 0x65ce, 0x4cb7, 0x2d8c, 0x2108],
];

fn bgr555(c: u16) -> Color32 {
    let e = |v: u16| ((v & 31) as u32 * 255 / 31) as u8;
    Color32::from_rgb(e(c), e(c >> 5), e(c >> 10))
}

fn luminancia(i: usize) -> f32 {
    let mut s = 0.0;
    for p in &PALETAS {
        let c = p[i];
        let (r, g, b) = ((c & 31) as f32 / 31.0, ((c >> 5) & 31) as f32 / 31.0, ((c >> 10) & 31) as f32 / 31.0);
        s += 0.299 * r + 0.587 * g + 0.114 * b;
    }
    s / 3.0
}

#[derive(Default)]
pub struct Iconos {
    cache: HashMap<(u16, u8), Option<TextureHandle>>,
}

impl Iconos {
    pub fn textura(&mut self, ctx: &egui::Context, datos: &Datos, especie: u16, forma: u8) -> Option<TextureHandle> {
        self.cache
            .entry((especie, forma))
            .or_insert_with(|| {
                let idx = datos.indice_icono(especie, forma)?;
                let px = datos.icono(idx).or_else(|| datos.icono(datos.indice_icono(especie, 0)?))?;
                let paleta = datos.paleta_icono(idx);
                let tipo = datos.personal(especie, forma).map(|p| p.t[0]).unwrap_or(0);
                let tc = color_tipo(tipo);
                let mut img = egui::ColorImage::filled([32, 32], Color32::TRANSPARENT);
                for y in 0..32 {
                    for x in 0..32 {
                        let k = y * 32 + x;
                        let b = px[k / 2];
                        let v = if k % 2 == 0 { b & 0xF } else { b >> 4 } as usize;
                        if v == 0 {
                            continue;
                        }
                        img[(x, y)] = match paleta {
                            Some(p) => bgr555(PALETAS[p as usize % 3][v]),
                            None if v == 15 => Color32::from_rgb(16, 18, 26),
                            None => {
                                let l = luminancia(v);
                                let m = |c: u8| -> u8 {
                                    let base = c as f32 * (0.30 + 0.85 * l);
                                    (base + (255.0 - base) * (l - 0.75).max(0.0) * 2.4).min(255.0) as u8
                                };
                                Color32::from_rgb(m(tc.r()), m(tc.g()), m(tc.b()))
                            }
                        };
                    }
                }
                Some(ctx.load_texture(format!("icono-{especie}-{forma}"), img, egui::TextureOptions::NEAREST))
            })
            .clone()
    }
}
