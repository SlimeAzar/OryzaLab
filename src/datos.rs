//! Datos del juego incrustados en el ejecutable (generados por
//! `herramientas/extraer_datos.py` a partir de la ROM y de la traducción).

use serde::Deserialize;
use std::collections::HashMap;

static JSON: &str = include_str!("../datos/juego.json");
static ICONOS: &[u8] = include_bytes!("../datos/iconos.bin");
/// Iconos de tipo (18) y de categoría (Estado, Físico, Especial): 32x16 RGBA
static TIPOS: &[u8] = include_bytes!("../datos/tipos.bin");
pub const N_ICONOS_TIPO: usize = 21;

/// Píxeles RGBA (32x16) del icono de tipo `i` (0-17) o de categoría (18 + cat).
pub fn icono_tipo(i: usize) -> Option<&'static [u8]> {
    let t = 32 * 16 * 4;
    TIPOS.get(i * t..(i + 1) * t)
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
}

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
}

impl Datos {
    pub fn cargar() -> Datos {
        let b: Bruto = serde_json::from_str(JSON).expect("datos/juego.json no es válido");
        let mut nombres = b.nombres;
        let en = nombres.remove("en").expect("faltan nombres en inglés");
        let es = nombres.remove("es").unwrap_or_else(|| en.clone());
        Datos {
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
