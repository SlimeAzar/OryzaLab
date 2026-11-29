//! Piezas de interfaz reutilizables: tema, combos con búsqueda, iconos...

use boundless::datos::Datos;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, TextureHandle, Vec2};
use std::collections::HashMap;

pub const ACENTO: Color32 = Color32::from_rgb(124, 108, 255);
pub const ACENTO_SUAVE: Color32 = Color32::from_rgb(52, 47, 92);
pub const FONDO: Color32 = Color32::from_rgb(18, 19, 26);
pub const PANEL: Color32 = Color32::from_rgb(25, 27, 36);
pub const TARJETA: Color32 = Color32::from_rgb(33, 36, 48);
pub const TARJETA_HOVER: Color32 = Color32::from_rgb(42, 46, 61);
pub const TEXTO_SUAVE: Color32 = Color32::from_rgb(150, 156, 178);
pub const OK: Color32 = Color32::from_rgb(92, 214, 150);
pub const AVISO: Color32 = Color32::from_rgb(255, 196, 92);
pub const ERROR: Color32 = Color32::from_rgb(255, 110, 120);
pub const ORO: Color32 = Color32::from_rgb(255, 214, 90);

pub fn aplicar_tema(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = TARJETA;
    v.extreme_bg_color = FONDO;
    v.faint_bg_color = Color32::from_rgb(29, 31, 42);
    v.code_bg_color = FONDO;
    v.selection.bg_fill = ACENTO_SUAVE;
    v.selection.stroke = Stroke::new(1.0, ACENTO);
    v.hyperlink_color = ACENTO;
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(50, 54, 72));
    let r = CornerRadius::same(8);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = r;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(44, 48, 64));
    v.widgets.inactive.bg_fill = TARJETA;
    v.widgets.inactive.weak_bg_fill = TARJETA;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(52, 56, 74));
    v.widgets.hovered.bg_fill = TARJETA_HOVER;
    v.widgets.hovered.weak_bg_fill = TARJETA_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACENTO);
    v.widgets.active.bg_fill = ACENTO_SUAVE;
    v.widgets.active.weak_bg_fill = ACENTO_SUAVE;
    v.widgets.open.weak_bg_fill = ACENTO_SUAVE;
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 7.0);
        s.spacing.button_padding = Vec2::new(10.0, 5.0);
        s.spacing.interact_size.y = 26.0;
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        s.text_styles.insert(TextStyle::Body, FontId::new(14.5, Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(14.5, Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(11.5, Proportional));
        s.text_styles.insert(TextStyle::Heading, FontId::new(22.0, Proportional));
    });
}

/// Colores de los 18 tipos (orden del juego).
pub fn color_tipo(t: u8) -> Color32 {
    const C: [(u8, u8, u8); 18] = [
        (168, 167, 122), (194, 46, 40), (169, 143, 243), (163, 62, 161), (226, 191, 101), (182, 161, 54),
        (166, 185, 26), (115, 87, 151), (183, 183, 206), (238, 129, 48), (99, 144, 240), (122, 199, 76),
        (247, 208, 44), (249, 85, 135), (150, 217, 214), (111, 53, 252), (112, 87, 70), (214, 133, 173),
    ];
    let (r, g, b) = C.get(t as usize).copied().unwrap_or((120, 120, 120));
    Color32::from_rgb(r, g, b)
}

pub fn insignia_tipo(ui: &mut egui::Ui, nombre: &str, t: u8) {
    let c = color_tipo(t);
    egui::Frame::new()
        .fill(c)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(nombre.to_uppercase()).color(Color32::from_rgb(20, 20, 26)).strong().size(11.0));
        });
}

pub fn titulo_seccion(ui: &mut egui::Ui, t: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(t.to_uppercase()).size(11.5).strong().color(TEXTO_SUAVE));
}

pub fn tarjeta<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(TARJETA)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .stroke(Stroke::new(1.0, Color32::from_rgb(42, 46, 62)))
        .show(ui, add)
        .inner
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

/// Lista desplegable con buscador. `opciones` = (id, texto). Devuelve true si cambia.
pub fn combo_busqueda(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    valor: &mut u16,
    lista: &[String],
    ancho: f32,
    incluir: &dyn Fn(usize) -> bool,
) -> bool {
    let mut cambiado = false;
    let id = ui.make_persistent_id(id);
    let fid = id.with("filtro");
    let actual = Datos::nombre(lista, *valor as usize);
    let r = egui::ComboBox::from_id_salt(id)
        .width(ancho)
        .height(340.0)
        .selected_text(actual)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            let primera = ui.data(|d| d.get_temp::<String>(fid)).is_none();
            let mut f: String = ui.data(|d| d.get_temp(fid)).unwrap_or_default();
            let te = ui.add(egui::TextEdit::singleline(&mut f).hint_text("🔍 Buscar por nombre o número…").desired_width(ancho.max(220.0)));
            if primera {
                te.request_focus();
            }
            ui.data_mut(|d| d.insert_temp(fid, f.clone()));
            let nf = normalizar(f.trim());
            let num: Option<usize> = nf.trim_start_matches('#').parse().ok();
            let filas: Vec<usize> = (0..lista.len())
                .filter(|&i| incluir(i) || i == *valor as usize)
                .filter(|&i| {
                    nf.is_empty() || num == Some(i) || normalizar(&lista[i]).contains(&nf)
                })
                .collect();
            let alto = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
            egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show_rows(ui, alto, filas.len(), |ui, rango| {
                for &i in &filas[rango] {
                    let texto = format!("{}   #{}", Datos::nombre(lista, i), i);
                    if ui.selectable_label(i == *valor as usize, texto).clicked() {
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

// ----------------------------------------------------------------------
// Iconos: se usa la forma real del icono de la ROM (32x32, 4 bits). La
// tabla de paletas no se ha localizado, así que se pinta en un tono del
// tipo principal con el sombreado medio de las tres paletas del juego.
// ----------------------------------------------------------------------
const PALETAS: [[u16; 16]; 3] = [
    [0x1e69, 0x7fff, 0x17de, 0x52df, 0x5ef7, 0x7f14, 0x165e, 0x2297, 0x4ddd, 0x4ead, 0x7df1, 0x3a10, 0x219a, 0x652c, 0x2d8c, 0x2108],
    [0x662b, 0x7fff, 0x57de, 0x179e, 0x27d2, 0x375a, 0x5ef7, 0x7a5e, 0x2733, 0x2e97, 0x4ddd, 0x266f, 0x39ce, 0x153c, 0x2d8c, 0x2108],
    [0x426c, 0x7fff, 0x17de, 0x471d, 0x5af7, 0x7ab4, 0x6698, 0x16b8, 0x299e, 0x65f2, 0x2e16, 0x3def, 0x65ce, 0x4cb7, 0x2d8c, 0x2108],
];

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
                let px = datos.icono(especie)?;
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
                        let c = if v == 15 {
                            Color32::from_rgb(16, 16, 22)
                        } else {
                            let l = luminancia(v);
                            let m = |c: u8| -> u8 {
                                let base = c as f32 * (0.30 + 0.85 * l);
                                (base + (255.0 - base) * (l - 0.75).max(0.0) * 2.4).min(255.0) as u8
                            };
                            Color32::from_rgb(m(tc.r()), m(tc.g()), m(tc.b()))
                        };
                        img[(x, y)] = c;
                    }
                }
                Some(ctx.load_texture(format!("icono-{especie}-{forma}"), img, egui::TextureOptions::NEAREST))
            })
            .clone()
    }
}
