//! Datos del juego incrustados en el ejecutable (generados por
//! `herramientas/extraer_datos.py` a partir de la ROM y de la traducción).

use crate::tf;
use serde::Deserialize;
use std::collections::HashMap;

static JSON: &str = include_str!("../datos/juego.json");
static ICONOS: &[u8] = include_bytes!("../datos/iconos.bin");
/// Iconos de tipo (18) y de categoría (Estado, Físico, Especial): 32x16 RGBA.
/// Primero los 21 en español y luego los 21 en inglés.
static TIPOS: &[u8] = include_bytes!("../datos/tipos.bin");
pub const N_ICONOS_TIPO: usize = 21;
/// Fondos de caja (24): interior de 156x115 RGBA
static FONDOS: &[u8] = include_bytes!("../datos/fondos.bin");
pub const FONDO_W: usize = 156;
pub const FONDO_H: usize = 115;
/// Iconos de las Poké Balls (objetos 1-16): 32x32 RGBA
static BALLS: &[u8] = include_bytes!("../datos/balls.bin");

/// Píxeles RGBA (32x16) del icono de tipo `i` (0-17) o de categoría (18 + cat).
pub fn icono_tipo(i: usize, idioma: Idioma) -> Option<&'static [u8]> {
    let t = 32 * 16 * 4;
    let i = i + if idioma == Idioma::En { N_ICONOS_TIPO } else { 0 };
    TIPOS.get(i * t..(i + 1) * t)
}

pub fn fondo_caja(i: usize) -> Option<&'static [u8]> {
    let t = FONDO_W * FONDO_H * 4;
    FONDOS.get(i * t..(i + 1) * t)
}

/// Iconos de los objetos: por objeto, 512 bytes (32x32, 4 bits) + 16 colores
static OBJETOS: &[u8] = include_bytes!("../datos/objetos.bin");

/// Píxeles RGBA (32x32) del icono de un objeto.
pub fn icono_objeto(obj: u16) -> Option<Vec<u8>> {
    let t = 512 + 32;
    let e = OBJETOS.get(obj as usize * t..(obj as usize + 1) * t)?;
    let pal: Vec<u16> = (0..16).map(|k| u16::from_le_bytes([e[512 + 2 * k], e[513 + 2 * k]])).collect();
    if e[..512].iter().all(|&b| b == 0) {
        return None;
    }
    let mut out = vec![0u8; 32 * 32 * 4];
    for q in 0..1024 {
        let b = e[q / 2];
        let v = if q % 2 == 0 { b & 15 } else { b >> 4 } as usize;
        if v != 0 {
            let c = pal[v];
            let x = |s: u16| ((s & 31) as u32 * 255 / 31) as u8;
            out[q * 4..q * 4 + 4].copy_from_slice(&[x(c), x(c >> 5), x(c >> 10), 255]);
        }
    }
    Some(out)
}

/// Icono de la Ball `b` (1-16).
pub fn icono_ball(b: u8) -> Option<&'static [u8]> {
    let t = 32 * 32 * 4;
    let i = (b as usize).checked_sub(1)?;
    if i >= 16 {
        return None;
    }
    BALLS.get(i * t..(i + 1) * t)
}

/// Bytes de cada icono: 32x32 píxeles, 4 bits por píxel.
pub const TAM_ICONO: usize = 512;

#[derive(Deserialize, Clone)]
pub struct Nombres {
    pub especies: Vec<String>,
    pub movimientos: Vec<String>,
    pub habilidades: Vec<String>,
    pub objetos: Vec<String>,
    pub naturalezas: Vec<String>,
    pub tipos: Vec<String>,
    /// Lugares: códigos 0.., 30000 + i, 40001 + i y 60001 + i
    #[serde(default)]
    pub lugares: Vec<String>,
    #[serde(default)]
    pub lugares3: Vec<String>,
    #[serde(default)]
    pub lugares4: Vec<String>,
    #[serde(default)]
    pub lugares6: Vec<String>,
}

impl Nombres {
    /// Nombre de un lugar a partir de su código del PK5.
    pub fn lugar(&self, codigo: u16) -> String {
        let c = codigo as usize;
        let (lista, i) = match c {
            60001.. => (&self.lugares6, c - 60001),
            40001.. => (&self.lugares4, c - 40001),
            30000.. => (&self.lugares3, c - 30000),
            _ => (&self.lugares, c),
        };
        match lista.get(i) {
            Some(n) if !n.is_empty() && !n.starts_with('-') => n.clone(),
            _ => tf!("Lugar {codigo}", "Location {codigo}"),
        }
    }

    /// Todos los lugares con nombre: (código, nombre), ordenados por nombre.
    pub fn lista_lugares(&self) -> Vec<(u16, String)> {
        let mut v = Vec::new();
        let mut meter = |lista: &Vec<String>, base: usize| {
            for (i, n) in lista.iter().enumerate() {
                if !n.is_empty() && !n.starts_with('-') && n.chars().any(|c| c.is_alphabetic()) && n.len() > 2 {
                    v.push(((base + i) as u16, n.clone()));
                }
            }
        };
        meter(&self.lugares, 0);
        meter(&self.lugares3, 30000);
        meter(&self.lugares4, 40001);
        meter(&self.lugares6, 60001);
        v.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        v
    }
}

/// Juegos de origen (byte 0x5F del PK5).
pub fn nombre_juego(v: u8, idioma: Idioma) -> &'static str {
    let es = idioma == Idioma::Es;
    match v {
        1 => if es { "Zafiro" } else { "Sapphire" },
        2 => if es { "Rubí" } else { "Ruby" },
        3 => if es { "Esmeralda" } else { "Emerald" },
        4 => if es { "Rojo Fuego" } else { "FireRed" },
        5 => if es { "Verde Hoja" } else { "LeafGreen" },
        7 => if es { "Oro HeartGold" } else { "HeartGold" },
        8 => if es { "Plata SoulSilver" } else { "SoulSilver" },
        10 => if es { "Diamante" } else { "Diamond" },
        11 => if es { "Perla" } else { "Pearl" },
        12 => if es { "Platino" } else { "Platinum" },
        15 => "Colosseum / XD",
        20 => if es { "Blanco" } else { "White" },
        21 => if es { "Negro" } else { "Black" },
        22 => if es { "Blanco 2" } else { "White 2" },
        23 => if es { "Negro 2" } else { "Black 2" },
        _ => "",
    }
}
pub const JUEGOS: [u8; 15] = [23, 22, 21, 20, 12, 11, 10, 8, 7, 3, 2, 1, 4, 5, 15];

/// Idiomas del PK5 (byte 0x17).
pub const IDIOMAS: [(u8, &str); 7] =
    [(1, "Japonés (JPN)"), (2, "Inglés (ENG)"), (3, "Francés (FRA)"), (4, "Italiano (ITA)"), (5, "Alemán (DEU)"), (7, "Español (ESP)"), (8, "Coreano (KOR)")];

/// Tipos de encuentro (byte 0x85; solo lo usan los Pokémon de 4.ª generación).
pub const ENCUENTROS: [(u8, &str); 11] = [
    (0, "Ninguno (regalo / huevo)"),
    (1, "Golpe Roca"),
    (2, "Hierba alta"),
    (4, "Dialga / Palkia"),
    (5, "Cueva / Sala Origen"),
    (7, "Surf / pesca"),
    (9, "Edificio / Piedra Enigma"),
    (10, "Pantano / Zona Safari"),
    (12, "Inicial / fósil / regalo (DP)"),
    (23, "Mundo Distorsión (Pt)"),
    (24, "Inicial / fósil / regalo (Pt)"),
];

/// Datos personales de una especie o forma (a/0/1/6).
#[derive(Deserialize, Clone, Debug)]
pub struct Personal {
    /// Estadísticas base: PS, Ataque, Defensa, Velocidad, At. Esp., Def. Esp.
    pub b: [u8; 6],
    /// Tipos
    pub t: [u8; 2],
    /// Ratio de sexo (0 = siempre macho, 254 = siempre hembra, 255 = sin sexo)
    pub g: u8,
    /// Amistad base
    pub a: u8,
    /// Ritmo de crecimiento (tabla de experiencia)
    pub c: u8,
    /// Habilidades: 1, 2 y oculta (ya con el byte alto de Boundless)
    pub h: [u16; 3],
    /// Índice de la primera forma alternativa
    pub fi: u16,
    /// Número de formas
    pub fc: u8,
    /// Desplazamiento de los iconos de las formas
    #[serde(default)]
    pub fs: u16,
}

#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Movimiento {
    pub tipo: u8,
    pub categoria: u8,
    pub potencia: u8,
    pub precision: u8,
    pub pp: u8,
}

#[derive(Deserialize)]
struct Bruto {
    nombres: HashMap<String, Nombres>,
    personal: Vec<Option<Personal>>,
    movs: Vec<[u8; 5]>,
    bolsillo: Vec<u8>,
    exp: Vec<Vec<u32>>,
    iconos: usize,
    #[serde(default)]
    paletas: Vec<u8>,
    #[serde(default)]
    formas_icono: Vec<[u16; 3]>,
    #[serde(default)]
    showdown: Option<NombresShowdown>,
    #[serde(default)]
    nacional: Vec<u16>,
    #[serde(default)]
    huevos: Vec<Huevo>,
}

/// Especie que puede salir de un huevo (primera etapa de su familia).
#[derive(Deserialize, Clone)]
pub struct Huevo {
    #[serde(rename = "e")]
    pub especie: u16,
    /// Legendario, singular, ultraente o paradoja
    #[serde(rename = "l")]
    pub legendario: bool,
    /// Movimientos de nivel 1 y movimientos huevo
    #[serde(rename = "n")]
    pub nivel1: Vec<u16>,
    #[serde(rename = "h")]
    pub movs: Vec<u16>,
}

/// Nombres oficiales completos en inglés (los del juego van recortados).
#[derive(Deserialize, Clone, Default)]
pub struct NombresShowdown {
    pub especies: Vec<String>,
    pub movimientos: Vec<String>,
    pub habilidades: Vec<String>,
    pub objetos: Vec<String>,
    pub naturalezas: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Idioma {
    Es,
    En,
}

pub struct Datos {
    pub es: Nombres,
    pub en: Nombres,
    pub personal: Vec<Option<Personal>>,
    pub movs: Vec<Movimiento>,
    /// Bolsillo de cada objeto: 0 objetos, 1 medicinas, 2 MT/MO, 3 bayas, 4 clave
    pub bolsillo: Vec<u8>,
    pub exp: Vec<Vec<u32>>,
    pub n_iconos: usize,
    /// Paleta (0-2) de cada icono, si se conoce
    pub paletas: Vec<u8>,
    /// Formas añadidas por Boundless: (especie, forma) -> número de icono
    pub formas_icono: HashMap<(u16, u8), usize>,
    /// Nombres completos en inglés para Showdown
    pub sd: NombresShowdown,
    /// Número de la Pokédex nacional de cada especie (0 si no tiene)
    pub nacional: Vec<u16>,
    /// Especies que pueden salir de un huevo
    pub huevos: Vec<Huevo>,
}

impl Datos {
    pub fn cargar() -> Datos {
        let b: Bruto = serde_json::from_str(JSON).expect("datos/juego.json no es válido");
        let mut nombres = b.nombres;
        let en = nombres.remove("en").expect("faltan nombres en inglés");
        let es = nombres.remove("es").unwrap_or_else(|| en.clone());
        let mut d = Datos {
            es,
            en,
            personal: b.personal,
            movs: b
                .movs
                .iter()
                .map(|m| Movimiento { tipo: m[0], categoria: m[1], potencia: m[2], precision: m[3], pp: m[4] })
                .collect(),
            bolsillo: b.bolsillo,
            exp: b.exp,
            n_iconos: b.iconos,
            paletas: b.paletas,
            formas_icono: b.formas_icono.iter().map(|f| ((f[0], f[1] as u8), f[2] as usize)).collect(),
            sd: b.showdown.unwrap_or_default(),
            nacional: b.nacional,
            huevos: b.huevos,
        };
        d.anadir_movs_nuevos();
        d
    }

    /// Los movimientos que el randomizer puede añadir a Boundless ocupan
    /// huecos vacíos («-----»): se ponen sus nombres y datos para poder
    /// elegirlos en el editor. Solo funcionan en una ROM aleatorizada con la
    /// opción de movimientos nuevos, así que el editor solo los ofrece si se
    /// activa su opción.
    fn anadir_movs_nuevos(&mut self) {
        let vacio = |s: Option<&String>| s.map(|s| s.is_empty() || s.starts_with('-')).unwrap_or(false);
        for m in crate::movs_nuevos::GRUPO_A {
            let i = m.id as usize;
            if !vacio(self.en.movimientos.get(i)) {
                continue;
            }
            if vacio(self.es.movimientos.get(i)) {
                self.es.movimientos[i] = m.es.to_string();
            }
            self.en.movimientos[i] = m.en.to_string();
            if let (Some(b), true) = (self.movs.get(crate::movs_nuevos::base(m) as usize).copied(), i < self.movs.len()) {
                let r = crate::movs_nuevos::resumen(m, [b.tipo, b.categoria, b.potencia, b.precision, b.pp]);
                self.movs[i] = Movimiento { tipo: r[0], categoria: r[1], potencia: r[2], precision: r[3], pp: r[4] };
            }
        }
    }

    pub fn n(&self, idioma: Idioma) -> &Nombres {
        match idioma {
            Idioma::Es => &self.es,
            Idioma::En => &self.en,
        }
    }

    pub fn num_especies(&self) -> usize {
        self.en.especies.len()
    }

    /// Nombre de una lista con número de respaldo si el ID no existe.
    pub fn nombre(lista: &[String], id: usize) -> String {
        match lista.get(id) {
            Some(s) if !s.is_empty() => s.clone(),
            _ => format!("#{id}"),
        }
    }

    /// Datos personales de una especie con su forma.
    pub fn personal(&self, especie: u16, forma: u8) -> Option<&Personal> {
        let base = self.personal.get(especie as usize)?.as_ref()?;
        if forma > 0 && base.fi != 0 && forma < base.fc.max(1) {
            if let Some(Some(p)) = self.personal.get(base.fi as usize + forma as usize - 1) {
                return Some(p);
            }
        }
        Some(base)
    }

    pub fn crecimiento(&self, especie: u16) -> usize {
        self.personal(especie, 0).map(|p| p.c as usize).unwrap_or(0).min(self.exp.len().saturating_sub(1))
    }

    pub fn exp_para_nivel(&self, especie: u16, nivel: u8) -> u32 {
        let t = &self.exp[self.crecimiento(especie)];
        t[(nivel.clamp(1, 100)) as usize]
    }

    pub fn nivel_por_exp(&self, especie: u16, exp: u32) -> u8 {
        let t = &self.exp[self.crecimiento(especie)];
        let mut n = 1u8;
        for lv in 1..=100usize {
            if exp >= t[lv] {
                n = lv as u8;
            } else {
                break;
            }
        }
        n
    }

    pub fn movimiento(&self, id: u16) -> Option<Movimiento> {
        self.movs.get(id as usize).copied()
    }

    /// Número de icono (a/0/0/7) de una especie y forma.
    /// Hasta la especie 684 coincide con el número de especie; luego vienen
    /// los iconos de las formas originales (desde el 685) y, a partir de
    /// Froakie (710), las especies nuevas de Boundless con 41 de desfase.
    pub fn indice_icono(&self, especie: u16, forma: u8) -> Option<usize> {
        let s = especie as usize;
        let base = match s {
            1..=684 => s,
            710.. => s + 41,
            _ => return None,
        };
        if forma > 0 {
            // Formas de Boundless (megas, regionales...): tabla en 0x02204E08
            if let Some(&i) = self.formas_icono.get(&(especie, forma)) {
                return Some(i);
            }
            if s == 201 {
                return Some(685 + forma as usize - 1);
            }
            if let Some(Some(p)) = self.personal.get(s) {
                if p.fs != 0 && forma < p.fc {
                    return Some(685 + p.fs as usize + forma as usize - 1);
                }
            }
        }
        Some(base)
    }

    /// Píxeles del icono (32x32, 4 bits) de un número de icono, si existe.
    pub fn icono(&self, indice: usize) -> Option<&'static [u8]> {
        let i = indice;
        if i == 0 || i >= self.n_iconos {
            return None;
        }
        let s = &ICONOS[i * TAM_ICONO..(i + 1) * TAM_ICONO];
        if s.iter().all(|&b| b == 0) {
            None
        } else {
            Some(s)
        }
    }

    pub fn paleta_icono(&self, indice: usize) -> Option<u8> {
        self.paletas.get(indice).copied().filter(|&p| p < 3)
    }

    pub fn bolsillo_de(&self, objeto: u16) -> u8 {
        self.bolsillo.get(objeto as usize).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod pruebas_movs_nuevos {
    use super::*;

    #[test]
    fn pikaturbo_en_el_editor() {
        let d = Datos::cargar();
        assert_eq!(d.es.movimientos[729], "Pikaturbo");
        assert_eq!(d.en.movimientos[729], "Zippy Zap");
        let m = d.movimiento(729).unwrap();
        assert_eq!((m.tipo, m.potencia, m.pp), (12, 50, 15));
    }
}
