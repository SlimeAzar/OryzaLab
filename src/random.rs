//! Randomizer para Pokémon Negro 2 (cualquier idioma) y Boundless Black 2
//! (en inglés o parcheado al español).
//!
//! Lee los datos del propio juego (a/0/1/6 especies, a/0/1/8 movimientos
//! que aprenden, a/0/1/9 evoluciones, a/0/2/1 movimientos, a/0/9/1 y
//! a/0/9/2 entrenadores, a/1/2/7 Pokémon salvajes y los textos de a/0/0/2),
//! los cambia según las opciones y escribe una ROM nueva.
//!
//! El escalado de dificultad divide la partida en 9 tramos según las
//! medallas: el tramo de un combate o de una zona sale de su nivel,
//! comparado con el nivel del Pokémon más fuerte de cada líder.

use crate::i18n::tx;
use crate::rom::{textos, Narc, Nds};
use crate::tf;
use std::collections::HashMap;

fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn put16(d: &mut [u8], o: usize, v: u16) {
    d[o..o + 2].copy_from_slice(&v.to_le_bytes());
}

// ---------------------------------------------------------------------------
// Generador aleatorio con semilla (para poder repetir una partida)
// ---------------------------------------------------------------------------
pub struct Azar(u64);
impl Azar {
    pub fn new(semilla: u64) -> Azar {
        Azar(semilla ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }
    pub fn sig(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn hasta(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.sig() % n as u64) as usize }
    }
    pub fn prob(&mut self, p: f64) -> bool {
        (self.sig() >> 11) as f64 / (1u64 << 53) as f64 <= p
    }
    fn de<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> {
        if v.is_empty() { None } else { Some(&v[self.hasta(v.len())]) }
    }
}

// ---------------------------------------------------------------------------
// Opciones
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo3 {
    SinCambios,
    Mezclar,
    Aleatorio,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoSalvajes {
    SinCambios,
    Aleatorio,
    UnoAUnoZona,
    UnoAUnoGlobal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoMovs {
    SinCambios,
    MismoTipo,
    Aleatorio,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoMt {
    SinCambios,
    Aleatoria,
    Total,
}

/// Tramos: 0 = antes de la 1.ª medalla ... 8 = Liga Pokémon y después.
pub const TRAMOS: usize = 9;

#[derive(Clone, Debug, PartialEq)]
pub struct Escalado {
    pub activo: bool,
    /// Suma máxima de estadísticas base en cada tramo
    pub ebs_max: [u16; TRAMOS],
    /// Suma mínima (para que dejen de salir Pokémon como Caterpie)
    pub ebs_min: [u16; TRAMOS],
    /// Desde este tramo solo salen Pokémon que ya no evolucionan
    pub final_desde: usize,
    /// Potencia máxima de los movimientos antes del tramo `potencia_hasta`
    pub potencia_max: u8,
    pub potencia_hasta: usize,
    pub a_salvajes: bool,
    pub a_entrenadores: bool,
}

impl Escalado {
    /// Preajuste difícil: Pokémon más fuertes antes, evoluciones finales desde
    /// la 4.ª medalla y ataques algo más potentes al principio.
    pub fn dificil() -> Self {
        Escalado {
            ebs_max: [430, 470, 510, 560, 600, 650, 999, 999, 999],
            ebs_min: [0, 0, 300, 360, 400, 440, 470, 490, 500],
            final_desde: 4,
            potencia_max: 70,
            potencia_hasta: 1,
            ..Escalado::default()
        }
    }
}

impl Default for Escalado {
    fn default() -> Self {
        Escalado {
            activo: true,
            ebs_max: [390, 430, 470, 510, 550, 590, 640, 700, 999],
            ebs_min: [0, 0, 0, 0, 330, 380, 420, 450, 480],
            final_desde: 5,
            potencia_max: 60,
            potencia_hasta: 2,
            a_salvajes: true,
            a_entrenadores: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Opciones {
    // Pokémon
    pub estadisticas: Modo3,
    pub tipos: Modo3,
    pub tipos_seguir_evos: bool,
    pub habilidades: bool,
    pub habilidades_seguir_evos: bool,
    pub sin_superguarda: bool,
    pub ratio_captura_min: u8,
    // Movimientos
    pub movs_potencia: bool,
    pub movs_precision: bool,
    pub movs_pp: bool,
    pub movs_tipo: bool,
    pub aprendizaje: ModoMovs,
    /// Probabilidad (0-100) de que un movimiento aleatorio sea del tipo del
    /// Pokémon (STAB) con el modo «mismo tipo»
    pub prob_stab: u8,
    pub sin_movs_rotos: bool,
    pub mt_compat: ModoMt,
    // Entrenadores
    pub entrenadores: bool,
    pub entr_similar: bool,
    pub entr_sin_legendarios: bool,
    pub entr_seis_importantes: bool,
    pub entr_nivel_pct: i32,
    /// Objetos competitivos para los combates importantes
    pub entr_objetos: bool,
    /// Quien lleva una megapiedra recibe otro Pokémon que megaevolucione
    pub entr_megas: bool,
    // Salvajes
    pub salvajes: ModoSalvajes,
    pub salv_similar: bool,
    pub salv_sin_legendarios: bool,
    pub salv_nivel_pct: i32,
    // Escalado
    pub escalado: Escalado,
}

impl Default for Opciones {
    fn default() -> Self {
        Opciones {
            estadisticas: Modo3::SinCambios,
            tipos: Modo3::SinCambios,
            tipos_seguir_evos: true,
            habilidades: false,
            habilidades_seguir_evos: true,
            sin_superguarda: true,
            ratio_captura_min: 0,
            movs_potencia: false,
            movs_precision: false,
            movs_pp: false,
            movs_tipo: false,
            aprendizaje: ModoMovs::SinCambios,
            prob_stab: 60,
            sin_movs_rotos: true,
            mt_compat: ModoMt::SinCambios,
            entrenadores: true,
            entr_similar: false,
            entr_sin_legendarios: true,
            entr_seis_importantes: true,
            entr_nivel_pct: 0,
            entr_objetos: false,
            entr_megas: true,
            salvajes: ModoSalvajes::Aleatorio,
            salv_similar: false,
            salv_sin_legendarios: true,
            salv_nivel_pct: 0,
            escalado: Escalado::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Juego cargado
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Juego {
    Negro2,
    Boundless,
}

/// Lo que se muestra de una ROM al cargarla (sin guardar la ROM en memoria).
#[derive(Clone, Debug)]
pub struct InfoRom {
    pub juego: Juego,
    pub codigo: String,
    pub espanol: bool,
    pub especies: usize,
    pub movimientos: usize,
    pub entrenadores: usize,
    pub zonas: usize,
    /// Nivel del Pokémon más fuerte de cada líder (1.º a 8.º)
    pub ases_lideres: [u8; 8],
}

impl InfoRom {
    pub fn nombre(&self) -> String {
        let j = match self.juego {
            Juego::Negro2 => tx("Pokémon Negro 2", "Pokémon Black 2"),
            Juego::Boundless => "Pokémon Boundless Black 2",
        };
        let i = if self.espanol { tx("español", "Spanish") } else { tx("inglés", "English") };
        format!("{j} ({i})")
    }
}

// Índices de entrenadores importantes (iguales en Negro 2 y en Boundless).
// Líderes: combate normal y modo desafío, del 1.º al 8.º.
const LIDERES: [[usize; 2]; 8] =
    [[0x9c, 0x2fc], [0x9d, 0x2fd], [0x9a, 0x2fe], [0x99, 0x2ff], [0x9e, 0x300], [0x9b, 0x301], [0x9f, 0x302], [0xa0, 0x303]];
const ALTO_MANDO: [usize; 16] = [0x26, 0x304, 0x8f, 0x309, 0x28, 0x305, 0x91, 0x30a, 0x29, 0x307, 0x92, 0x30c, 0x27, 0x306, 0x90, 0x30b];
const CAMPEON: [usize; 4] = [0x155, 0x308, 0x218, 0x30d];
// Rival (Matís / Hugh): cada combate tiene 3 versiones según el inicial
const RIVAL: [usize; 10] = [0xa1, 0xa6, 0x24c, 0x170, 0x17a, 0x2bd, 0x31a, 0x2ac, 0x2b5, 0x2b8];

fn importantes() -> Vec<usize> {
    let mut v: Vec<usize> = LIDERES.iter().flatten().copied().collect();
    v.extend(ALTO_MANDO);
    v.extend(CAMPEON);
    for r in RIVAL {
        v.extend([r, r + 1, r + 2]);
    }
    v
}

/// Legendarios, singulares y ultraentes (número de la Pokédex nacional).
const LEGENDARIOS: &[u16] = &[
    144, 145, 146, 150, 151, 243, 244, 245, 249, 250, 251, 377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 480, 481, 482, 483, 484, 485, 486,
    487, 488, 489, 490, 491, 492, 493, 494, 638, 639, 640, 641, 642, 643, 644, 645, 646, 647, 648, 649, 716, 717, 718, 719, 720, 721, 772, 773,
    785, 786, 787, 788, 789, 790, 791, 792, 793, 794, 795, 796, 797, 798, 799, 800, 801, 802, 803, 804, 805, 806, 807, 808, 809, 888, 889, 890,
    891, 892, 893, 894, 895, 896, 897, 898, 905, 1001, 1002, 1003, 1004, 1007, 1008, 1014, 1015, 1016, 1017, 1024, 1025,
];
/// Movimientos que rompen el principio de la partida (daño fijo, KO directo).
const MOVS_ROTOS: &[u16] = &[49, 82, 12, 32, 90, 329, 149, 162];
const SUPERGUARDA: u16 = 25;
const FORCEJEO: u16 = 165;

pub fn detectar(nds: &Nds) -> Result<(Juego, bool), String> {
    let cod = nds.codigo();
    let juego = if cod.starts_with("IRE") {
        Juego::Negro2
    } else if cod.starts_with("IMW") {
        Juego::Boundless
    } else if cod.starts_with("IRD") {
        return Err(tx("Es Pokémon Blanco 2: por ahora solo se admite Negro 2 (y Boundless Black 2).", "This is Pokémon White 2: for now only Black 2 (and Boundless Black 2) are supported.").into());
    } else {
        return Err(tf!("ROM no compatible (código {cod}). Usa Pokémon Negro 2 o Boundless Black 2.", "Unsupported ROM (code {cod}). Use Pokémon Black 2 or Boundless Black 2."));
    };
    // Idioma: por el nombre del movimiento 1 (Destructor / Pound)
    let txt = Narc::leer(nds.archivo("a/0/0/2")?)?;
    let movs = txt.archivos.get(403).map(|d| textos(d)).unwrap_or_default();
    let espanol = movs.get(1).map(|m| m.starts_with("Destructor")).unwrap_or(false);
    Ok((juego, espanol))
}

struct Datos5 {
    juego: Juego,
    especies_n: Vec<String>,
    movs_n: Vec<String>,
    objetos_n: Vec<String>,
    personal: Narc,
    aprende: Narc,
    evol: Narc,
    movs: Narc,
    trd: Narc,
    trp: Narc,
    enc: Narc,
    n_habilidades: usize,
    n_tipos: u8,
}

impl Datos5 {
    fn leer(nds: &Nds) -> Result<Datos5, String> {
        let (juego, _) = detectar(nds)?;
        let txt = Narc::leer(nds.archivo("a/0/0/2")?)?;
        let t = |i: usize| txt.archivos.get(i).map(|d| textos(d)).unwrap_or_default();
        let n_tipos = match juego {
            Juego::Negro2 => 17,
            Juego::Boundless => 18,
        };
        Ok(Datos5 {
            juego,
            especies_n: t(90),
            movs_n: t(403),
            objetos_n: t(64),
            n_habilidades: t(374).len(),
            personal: Narc::leer(nds.archivo("a/0/1/6")?)?,
            aprende: Narc::leer(nds.archivo("a/0/1/8")?)?,
            evol: Narc::leer(nds.archivo("a/0/1/9")?)?,
            movs: Narc::leer(nds.archivo("a/0/2/1")?)?,
            trd: Narc::leer(nds.archivo("a/0/9/1")?)?,
            trp: Narc::leer(nds.archivo("a/0/9/2")?)?,
            enc: Narc::leer(nds.archivo("a/1/2/7")?)?,
            n_tipos,
        })
    }

    fn escribir(&self, nds: &mut Nds) -> Result<(), String> {
        nds.reemplazar("a/0/1/6", &self.personal.escribir())?;
        nds.reemplazar("a/0/1/8", &self.aprende.escribir())?;
        nds.reemplazar("a/0/2/1", &self.movs.escribir())?;
        nds.reemplazar("a/0/9/1", &self.trd.escribir())?;
        nds.reemplazar("a/0/9/2", &self.trp.escribir())?;
        nds.reemplazar("a/1/2/7", &self.enc.escribir())?;
        Ok(())
    }
}

fn ebs(p: &[u8]) -> u16 {
    p[0..6].iter().map(|&x| x as u16).sum()
}

/// Nivel máximo de cada entrenador y su equipo: (especie, nivel) por Pokémon.
fn equipo(trd: &[u8], trp: &[u8]) -> Vec<(usize, u16, u16)> {
    if trd.len() < 4 {
        return Vec::new();
    }
    let flags = trd[0];
    let n = trd[3] as usize;
    let tam = 8 + if flags & 2 != 0 { 2 } else { 0 } + if flags & 1 != 0 { 8 } else { 0 };
    (0..n).filter(|j| (j + 1) * tam <= trp.len()).map(|j| (j * tam, u16le(trp, j * tam + 2), u16le(trp, j * tam + 4))).collect()
}

pub fn leer_info(nds: &Nds) -> Result<InfoRom, String> {
    let (juego, espanol) = detectar(nds)?;
    let d = Datos5::leer(nds)?;
    let mut ases = [0u8; 8];
    for (i, l) in LIDERES.iter().enumerate() {
        let (a, b) = (d.trd.archivos.get(l[0]), d.trp.archivos.get(l[0]));
        if let (Some(a), Some(b)) = (a, b) {
            ases[i] = equipo(a, b).iter().map(|e| e.1).max().unwrap_or(0) as u8;
        }
    }
    Ok(InfoRom {
        juego,
        codigo: nds.codigo(),
        espanol,
        especies: d.especies_n.len(),
        movimientos: d.movs.archivos.len(),
        entrenadores: d.trd.archivos.len(),
        zonas: d.enc.archivos.len(),
        ases_lideres: ases,
    })
}

#[derive(Clone)]
struct Esp {
    idx: u16,
    ebs: u16,
    legendario: bool,
    /// Ya no evoluciona
    final_: bool,
}

/// Tramo de dificultad de un nivel: cuántos líderes tienen su as por debajo.
fn tramo(nivel: u16, ases: &[u8; 8], hay_liga: bool) -> usize {
    let t = ases.iter().filter(|&&a| a > 0 && (a as u16) < nivel).count();
    if t >= 8 && hay_liga { 8 } else { t.min(8) }
}

struct Contexto<'a> {
    pool: Vec<Esp>,
    por_idx: HashMap<u16, usize>,
    op: &'a Opciones,
}

impl Contexto<'_> {
    /// Elige un sustituto para `orig` en el tramo `t`.
    fn elegir(&self, az: &mut Azar, orig: u16, t: usize, similar: bool, sin_leg: bool, escalar: bool) -> u16 {
        self.elegir_en(az, orig, t, similar, sin_leg, escalar, None)
    }

    /// Como `elegir`, pero solo entre `permitidos` (si se indica).
    #[allow(clippy::too_many_arguments)]
    fn elegir_en(&self, az: &mut Azar, orig: u16, t: usize, similar: bool, sin_leg: bool, escalar: bool, permitidos: Option<&[u16]>) -> u16 {
        let esc = &self.op.escalado;
        let ebs_orig = self.por_idx.get(&orig).map(|&i| self.pool[i].ebs).unwrap_or(0);
        let leg_orig = self.por_idx.get(&orig).map(|&i| self.pool[i].legendario).unwrap_or(false);
        // Se van quitando condiciones si no queda ningún candidato
        for relajo in 0..4 {
            let mut cand: Vec<u16> = Vec::new();
            for e in &self.pool {
                if permitidos.is_some_and(|p| !p.contains(&e.idx)) {
                    continue;
                }
                if sin_leg && e.legendario && !leg_orig {
                    continue;
                }
                if escalar && esc.activo {
                    if relajo < 3 && e.ebs > esc.ebs_max[t] {
                        continue;
                    }
                    if relajo < 1 && e.ebs < esc.ebs_min[t] {
                        continue;
                    }
                    if relajo < 2 && t >= esc.final_desde && !e.final_ {
                        continue;
                    }
                }
                if similar && ebs_orig > 0 && relajo < 3 {
                    let margen = ebs_orig as i32 / 10 + 20 * relajo as i32;
                    if (e.ebs as i32 - ebs_orig as i32).abs() > margen {
                        continue;
                    }
                }
                cand.push(e.idx);
            }
            if let Some(&c) = az.de(&cand) {
                return c;
            }
        }
        if let Some(p) = permitidos {
            if let Some(&c) = az.de(p) {
                return c;
            }
        }
        az.de(&self.pool).map(|e| e.idx).unwrap_or(orig)
    }
}

// ---------------------------------------------------------------------------
// Tabla de tipos y objetos competitivos
// ---------------------------------------------------------------------------
// Tipos (orden interno): Normal, Lucha, Volador, Veneno, Tierra, Roca, Bicho,
// Fantasma, Acero, Fuego, Agua, Planta, Eléctrico, Psíquico, Hielo, Dragón,
// Siniestro y Hada (solo en Boundless).
const T_VOLADOR: u8 = 2;
const T_VENENO: u8 = 3;
const T_TIERRA: u8 = 4;

/// Multiplicador de daño de un ataque de tipo `a` contra el tipo `d`.
fn eficacia(a: u8, d: u8) -> f32 {
    // (atacante, [súper eficaz], [poco eficaz], [inmune])
    const TABLA: [(&[u8], &[u8], &[u8]); 18] = [
        (&[], &[5, 8], &[7]),
        (&[0, 5, 8, 14, 16], &[2, 3, 6, 13, 17], &[7]),
        (&[1, 6, 11], &[5, 8, 12], &[]),
        (&[11, 17], &[3, 4, 5, 7], &[8]),
        (&[3, 5, 8, 9, 12], &[6, 11], &[2]),
        (&[2, 6, 9, 14], &[1, 4, 8], &[]),
        (&[11, 13, 16], &[1, 2, 3, 7, 8, 9, 17], &[]),
        (&[7, 13], &[16], &[0]),
        (&[5, 14, 17], &[8, 9, 10, 12], &[]),
        (&[6, 8, 11, 14], &[5, 9, 10, 15], &[]),
        (&[4, 5, 9], &[10, 11, 15], &[]),
        (&[4, 5, 10], &[2, 3, 6, 8, 9, 11, 15], &[]),
        (&[2, 10], &[11, 12, 15], &[4]),
        (&[1, 3], &[8, 13], &[16]),
        (&[2, 4, 11, 15], &[8, 9, 10, 14], &[]),
        (&[15], &[8], &[17]),
        (&[7, 13], &[1, 16, 17], &[]),
        (&[1, 15, 16], &[3, 8, 9], &[]),
    ];
    let Some((sup, poco, inm)) = TABLA.get(a as usize) else { return 1.0 };
    if inm.contains(&d) {
        0.0
    } else if sup.contains(&d) {
        2.0
    } else if poco.contains(&d) {
        0.5
    } else {
        1.0
    }
}

fn debilidad(a: u8, tipos: [u8; 2]) -> f32 {
    let m = eficacia(a, tipos[0]);
    if tipos[1] == tipos[0] { m } else { m * eficacia(a, tipos[1]) }
}

// IDs de objetos (iguales en Negro 2 y Boundless, en cualquier idioma)
const BAYA_ZIDRA: u16 = 158;
/// Bayas que reducen un ataque súper eficaz, por tipo (0 = no hay)
const BAYAS_RESISTENCIA: [u16; 18] = [200, 189, 192, 190, 191, 195, 194, 196, 199, 184, 185, 187, 186, 193, 188, 197, 198, 0];
const CINTA_ELECCION: u16 = 220;
const RESTOS: u16 = 234;
const CINTA_EXPERTO: u16 = 268;
const VIDASFERA: u16 = 270;
const BANDA_FOCUS: u16 = 275;
const LODO_NEGRO: u16 = 281;
const PANUELO_ELECCION: u16 = 287;
const GAFAS_ELECCION: u16 = 297;
const MINERAL_EVOLUTIVO: u16 = 538;
const CASCO_DENTADO: u16 = 540;
const GLOBO_HELIO: u16 = 541;
/// Solo en Boundless
const CHALECO_ASALTO: u16 = 813;

/// Lo que hace falta saber de un Pokémon para darle un objeto.
struct PerfilObj {
    stats: [u8; 6],
    tipos: [u8; 2],
    final_: bool,
    fisicos: usize,
    especiales: usize,
    estado: usize,
}

/// Elige un objeto competitivo que convenga al Pokémon (sin repetir en el equipo).
fn objeto_competitivo(az: &mut Azar, p: &PerfilObj, n_tipos: u8, existe: &dyn Fn(u16) -> bool, usados: &[u16]) -> Option<u16> {
    let libre = |o: u16| o != 0 && existe(o) && !usados.contains(&o);
    // 1. Debilidad x4: baya que la reduce
    let mut bayas: Vec<u16> = (0..n_tipos).filter(|&a| debilidad(a, p.tipos) >= 4.0).map(|a| BAYAS_RESISTENCIA[a as usize]).filter(|&o| libre(o)).collect();
    bayas.dedup();
    if let Some(&o) = az.de(&bayas) {
        return Some(o);
    }
    // 2. Sin evolucionar del todo: Mineral Evolutivo
    if !p.final_ && libre(MINERAL_EVOLUTIVO) {
        return Some(MINERAL_EVOLUTIVO);
    }
    let [ps, at, df, ve, ae, de] = p.stats.map(|x| x as u32);
    let fisico = if p.fisicos + p.especiales > 0 { p.fisicos > p.especiales } else { at >= ae };
    let mixto = p.fisicos > 0 && p.especiales > 0 && p.fisicos.abs_diff(p.especiales) <= 1;
    let solo_ataques = p.estado == 0 && p.fisicos + p.especiales >= 3;
    let ataque = if fisico { at } else { ae };
    let aguante = ps + df + de;
    let mut cand: Vec<u16> = Vec::new();
    if aguante < 220 && ve >= 80 {
        // Frágil y rápido
        cand.push(BANDA_FOCUS);
    }
    if ataque * 3 >= aguante || ataque >= 100 {
        // Ofensivo
        if solo_ataques && !mixto {
            cand.push(if fisico { CINTA_ELECCION } else { GAFAS_ELECCION });
            if (60..=100).contains(&ve) {
                cand.push(PANUELO_ELECCION);
            }
        }
        cand.extend([VIDASFERA, CINTA_EXPERTO]);
    } else {
        // Defensivo
        cand.push(if p.tipos.contains(&T_VENENO) { LODO_NEGRO } else { RESTOS });
        if df >= de && fisico {
            cand.push(CASCO_DENTADO);
        }
        if solo_ataques && de >= 80 {
            cand.push(CHALECO_ASALTO);
        }
    }
    if debilidad(T_TIERRA, p.tipos) >= 2.0 && !p.tipos.contains(&T_VOLADOR) {
        cand.push(GLOBO_HELIO);
    }
    let cand: Vec<u16> = cand.into_iter().filter(|&o| libre(o)).collect();
    if let Some(&o) = az.de(&cand) {
        return Some(o);
    }
    [BAYA_ZIDRA, RESTOS, VIDASFERA, CINTA_EXPERTO, BANDA_FOCUS, CASCO_DENTADO, PANUELO_ELECCION, GLOBO_HELIO].into_iter().find(|&o| libre(o))
}

fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' => 'a',
            'é' | 'è' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Megapiedras de Boundless (objetos 639-717) y la especie que megaevoluciona
/// con cada una, deducida comparando nombres (Gengarita → Gengar).
fn megapiedras(objetos: &[String], especies: &[String], n_especies: usize) -> HashMap<u16, u16> {
    let mut r = HashMap::new();
    let nombres: Vec<String> = especies.iter().take(n_especies + 1).map(|n| normalizar(n)).collect();
    for id in 639..=717usize {
        let Some(nom) = objetos.get(id) else { break };
        let mut b = nom.trim().to_string();
        if b.ends_with(" X") || b.ends_with(" Y") {
            b.truncate(b.len() - 2);
        }
        let mut b = normalizar(&b);
        if !(b.ends_with("ite") || b.ends_with("ita")) {
            continue;
        }
        b.truncate(b.len() - 3);
        let mut mejor: Option<(usize, usize, usize)> = None; // (prefijo, -diferencia, especie)
        for (i, n) in nombres.iter().enumerate().skip(1) {
            let pre = b.chars().zip(n.chars()).take_while(|(x, y)| x == y).count();
            if pre < 4 || pre + 2 < b.chars().count().min(n.chars().count()) {
                continue;
            }
            let dif = usize::MAX - b.len().abs_diff(n.len());
            if mejor.is_none_or(|(p, d, _)| (pre, dif) > (p, d)) {
                mejor = Some((pre, dif, i));
            }
        }
        // Megas que necesitan una forma concreta (Floette Flor Eterna, Zygarde)
        if let Some((_, _, i)) = mejor.filter(|m| !["floette", "zygarde"].contains(&nombres[m.2].as_str())) {
            r.insert(id as u16, i as u16);
        }
    }
    r
}

/// Aleatoriza la ROM (ya cargada) y devuelve el registro de cambios.
pub fn aleatorizar(nds: &mut Nds, op: &Opciones, semilla: u64, nacional: &[u16]) -> Result<String, String> {
    let mut d = Datos5::leer(nds)?;
    let mut az = Azar::new(semilla);
    let mut log = String::new();
    let info = leer_info(nds)?;
    log += &format!("OryzaLab Randomizer\n{}: {}\n{}: {semilla}\n\n", tx("Juego", "Game"), info.nombre(), tx("Semilla", "Seed"));

    let n_pers = d.personal.archivos.len();
    let n_especies = match d.juego {
        Juego::Negro2 => 649.min(d.especies_n.len().saturating_sub(1)),
        Juego::Boundless => d.especies_n.len().saturating_sub(1).min(n_pers - 1),
    };
    let dex = |i: usize| -> u16 {
        match d.juego {
            Juego::Negro2 => i as u16,
            Juego::Boundless => nacional.get(i).copied().unwrap_or(0),
        }
    };

    // Evoluciones: quién evoluciona y en qué
    let mut hijos: Vec<Vec<u16>> = vec![Vec::new(); n_pers];
    let mut padre: Vec<Option<u16>> = vec![None; n_pers];
    for i in 1..=n_especies {
        if let Some(e) = d.evol.archivos.get(i) {
            for k in 0..7 {
                if k * 6 + 6 > e.len() {
                    break;
                }
                let destino = u16le(e, k * 6 + 4) as usize;
                if destino > 0 && destino <= n_especies && destino != i {
                    hijos[i].push(destino as u16);
                    if padre[destino].is_none() {
                        padre[destino] = Some(i as u16);
                    }
                }
            }
        }
    }
    let valida = |i: usize, d: &Datos5| -> bool {
        let p = &d.personal.archivos[i];
        p.len() >= 0x2C && ebs(p) > 0 && dex(i) > 0 && !d.especies_n.get(i).map(|n| n.is_empty() || n.starts_with('-')).unwrap_or(true)
    };
    // Orden: primero las especies sin preevolución, después sus evoluciones
    let mut orden: Vec<usize> = Vec::new();
    {
        let mut visto = vec![false; n_pers];
        let mut pila: Vec<usize> = (1..=n_especies).filter(|&i| padre[i].is_none()).rev().collect();
        while let Some(i) = pila.pop() {
            if visto[i] {
                continue;
            }
            visto[i] = true;
            orden.push(i);
            for &h in hijos[i].iter().rev() {
                pila.push(h as usize);
            }
        }
        for i in 1..=n_especies {
            if !visto[i] {
                orden.push(i);
            }
        }
    }

    // --- Estadísticas base ---
    if op.estadisticas != Modo3::SinCambios {
        for &i in &orden {
            if !valida(i, &d) {
                continue;
            }
            let p = &mut d.personal.archivos[i];
            let mut b: Vec<u8> = p[0..6].to_vec();
            match op.estadisticas {
                Modo3::Mezclar => {
                    for k in (1..6).rev() {
                        let j = az.hasta(k + 1);
                        b.swap(k, j);
                    }
                }
                Modo3::Aleatorio => {
                    let total = ebs(p) as u32;
                    let pesos: Vec<u32> = (0..6).map(|_| 20 + az.hasta(100) as u32).collect();
                    let suma: u32 = pesos.iter().sum();
                    let mut resto = total as i32;
                    for k in 0..6 {
                        let v = ((total * pesos[k]) / suma).clamp(10, 255);
                        b[k] = v as u8;
                        resto -= v as i32;
                    }
                    let mut k = 0;
                    while resto != 0 && k < 600 {
                        let j = az.hasta(6);
                        if resto > 0 && b[j] < 255 {
                            b[j] += 1;
                            resto -= 1;
                        } else if resto < 0 && b[j] > 10 {
                            b[j] -= 1;
                            resto += 1;
                        }
                        k += 1;
                    }
                }
                Modo3::SinCambios => {}
            }
            p[0..6].copy_from_slice(&b);
        }
    }

    // --- Tipos ---
    if op.tipos != Modo3::SinCambios {
        let nt = d.n_tipos as usize;
        for &i in &orden {
            if !valida(i, &d) {
                continue;
            }
            let heredado = if op.tipos_seguir_evos { padre[i].map(|pa| (d.personal.archivos[pa as usize][6], d.personal.archivos[pa as usize][7])) } else { None };
            let (t1, t2) = match heredado {
                Some((a, b)) => {
                    if a == b && az.prob(0.35) {
                        let mut n = az.hasta(nt) as u8;
                        if n == a {
                            n = ((n as usize + 1) % nt) as u8;
                        }
                        (a, n)
                    } else {
                        (a, b)
                    }
                }
                None => {
                    let a = az.hasta(nt) as u8;
                    let b = if az.prob(0.5) { az.hasta(nt) as u8 } else { a };
                    (a, b)
                }
            };
            d.personal.archivos[i][6] = t1;
            d.personal.archivos[i][7] = t2;
        }
    }

    // --- Habilidades ---
    if op.habilidades {
        let max_hab = match d.juego {
            Juego::Negro2 => 164.min(d.n_habilidades.saturating_sub(1)),
            Juego::Boundless => d.n_habilidades.saturating_sub(1),
        } as u16;
        let elegir_hab = |az: &mut Azar| loop {
            let h = 1 + az.hasta(max_hab as usize) as u16;
            if !(op.sin_superguarda && h == SUPERGUARDA) {
                break h;
            }
        };
        let leer_hab = |p: &[u8]| -> [u16; 3] {
            let mut h = [p[0x18] as u16, p[0x19] as u16, p[0x1A] as u16];
            if p.len() >= 0x3C && p[0x39..0x3C] == [0x42, 0x32, 0x01] {
                for k in 0..3 {
                    h[k] |= (p[0x35 + k] as u16) << 8;
                }
            }
            h
        };
        for &i in &orden {
            if !valida(i, &d) {
                continue;
            }
            let nuevas = match (op.habilidades_seguir_evos, padre[i]) {
                (true, Some(pa)) => leer_hab(&d.personal.archivos[pa as usize]),
                _ => {
                    let a = elegir_hab(&mut az);
                    let b = if az.prob(0.5) { elegir_hab(&mut az) } else { a };
                    [a, b, elegir_hab(&mut az)]
                }
            };
            let p = &mut d.personal.archivos[i];
            for k in 0..3 {
                p[0x18 + k] = nuevas[k] as u8;
            }
            if d.juego == Juego::Boundless && p.len() >= 0x3C {
                if nuevas.iter().any(|&h| h > 255) || p[0x39..0x3C] == [0x42, 0x32, 0x01] {
                    for k in 0..3 {
                        p[0x35 + k] = (nuevas[k] >> 8) as u8;
                    }
                    p[0x39..0x3C].copy_from_slice(&[0x42, 0x32, 0x01]);
                }
            }
        }
    }

    // --- Ratio de captura mínimo ---
    if op.ratio_captura_min > 0 {
        for i in 1..=n_especies {
            if valida(i, &d) {
                let p = &mut d.personal.archivos[i];
                p[8] = p[8].max(op.ratio_captura_min);
            }
        }
    }

    // --- Compatibilidad con MT/MO (bits en 0x28..0x35) ---
    if op.mt_compat != ModoMt::SinCambios {
        for i in 1..=n_especies {
            if !valida(i, &d) {
                continue;
            }
            let p = &mut d.personal.archivos[i];
            for k in 0..13 {
                let b = match op.mt_compat {
                    ModoMt::Total => 0xFF,
                    _ => (az.sig() & 0xFF) as u8,
                };
                p[0x28 + k] = if k == 12 { b & 0x1F } else { b };
            }
        }
    }

    // --- Datos de los movimientos ---
    let n_movs = d.movs.archivos.len().min(d.movs_n.len());
    let mov_valido = |m: usize, d: &Datos5| -> bool {
        m > 0 && m < n_movs && m as u16 != FORCEJEO && d.movs.archivos[m].len() >= 6 && !d.movs_n[m].is_empty() && !d.movs_n[m].starts_with('-')
    };
    for m in 1..n_movs {
        if !mov_valido(m, &d) {
            continue;
        }
        let x = &mut d.movs.archivos[m];
        let daña = x[3] > 1;
        if op.movs_potencia && daña {
            x[3] = (20 + az.hasta(24) * 5) as u8; // 20..135
        }
        if op.movs_precision && daña && x[4] <= 100 {
            x[4] = [70, 75, 80, 85, 90, 95, 100, 100, 100][az.hasta(9)];
        }
        if op.movs_pp && x[5] > 1 {
            x[5] = (5 + az.hasta(8) * 5) as u8;
        }
        if op.movs_tipo && daña {
            x[0] = az.hasta(d.n_tipos as usize) as u8;
        }
    }
    // Movimientos por tipo y potencia (después de cambiar sus datos)
    let movs_info: Vec<(u8, u8)> = (0..n_movs).map(|m| (d.movs.archivos[m].first().copied().unwrap_or(0), d.movs.archivos[m].get(3).copied().unwrap_or(0))).collect();
    let validos: Vec<u16> = (1..n_movs).filter(|&m| mov_valido(m, &d)).map(|m| m as u16).collect();
    let roto = |m: u16| op.sin_movs_rotos && MOVS_ROTOS.contains(&m);

    // Escalado: nivel hasta el que se limita la potencia
    let esc = &op.escalado;
    let hay_liga = true;
    let nivel_potencia: u16 = if esc.activo && esc.potencia_hasta > 0 {
        info.ases_lideres.get(esc.potencia_hasta - 1).copied().unwrap_or(0) as u16
    } else {
        0
    };

    // --- Movimientos que aprende cada especie (a/0/1/8) ---
    let mut cambiados_potencia = 0usize;
    for i in 1..d.aprende.archivos.len().min(n_pers) {
        if i > n_especies && op.aprendizaje == ModoMovs::SinCambios && nivel_potencia == 0 {
            continue;
        }
        let tipos_esp = d.personal.archivos.get(i).filter(|p| p.len() >= 8).map(|p| [p[6], p[7]]).unwrap_or([0, 0]);
        let a = &mut d.aprende.archivos[i];
        let mut k = 0;
        while k + 4 <= a.len() {
            let mov = u16le(a, k);
            let nivel = u16le(a, k + 2);
            if mov == 0xFFFF {
                break;
            }
            let mut nuevo = mov;
            if op.aprendizaje != ModoMovs::SinCambios {
                let mismo = op.aprendizaje == ModoMovs::MismoTipo && az.prob(op.prob_stab.min(100) as f64 / 100.0);
                let cand: Vec<u16> = validos
                    .iter()
                    .copied()
                    .filter(|&m| !roto(m) && (!mismo || tipos_esp.contains(&movs_info[m as usize].0)))
                    .collect();
                if let Some(&m) = az.de(&cand) {
                    nuevo = m;
                }
            }
            // Potencia limitada antes del tramo indicado
            let pot = movs_info.get(nuevo as usize).map(|x| x.1).unwrap_or(0);
            if nivel_potencia > 0 && nivel <= nivel_potencia && (pot > esc.potencia_max || roto(nuevo)) {
                let base: Vec<u16> = validos
                    .iter()
                    .copied()
                    .filter(|&m| {
                        let (t, p) = movs_info[m as usize];
                        p > 1 && p <= esc.potencia_max && !roto(m) && tipos_esp.contains(&t)
                    })
                    .collect();
                let cand = if base.is_empty() {
                    validos.iter().copied().filter(|&m| {
                        let p = movs_info[m as usize].1;
                        p > 1 && p <= esc.potencia_max && !roto(m)
                    }).collect()
                } else {
                    base
                };
                if let Some(&m) = az.de(&cand) {
                    nuevo = m;
                    cambiados_potencia += 1;
                }
            }
            put16(a, k, nuevo);
            k += 4;
        }
    }

    // --- Lista de especies para elegir ---
    let mut pool = Vec::new();
    for i in 1..=n_especies {
        if !valida(i, &d) {
            continue;
        }
        pool.push(Esp {
            idx: i as u16,
            ebs: ebs(&d.personal.archivos[i]),
            legendario: LEGENDARIOS.contains(&dex(i)),
            final_: hijos[i].is_empty(),
        });
    }
    let por_idx: HashMap<u16, usize> = pool.iter().enumerate().map(|(k, e)| (e.idx, k)).collect();
    let ctx = Contexto { pool, por_idx, op };
    let nombre = |i: u16| d.especies_n.get(i as usize).cloned().unwrap_or_else(|| format!("#{i}"));

    // Movimientos de un Pokémon de entrenador: los 4 últimos que aprende
    let movs_a_nivel = |aprende: &Narc, esp: u16, nivel: u16| -> [u16; 4] {
        let mut v: Vec<u16> = Vec::new();
        if let Some(a) = aprende.archivos.get(esp as usize) {
            let mut k = 0;
            while k + 4 <= a.len() {
                let m = u16le(a, k);
                if m == 0xFFFF || u16le(a, k + 2) > nivel {
                    break;
                }
                if !v.contains(&m) {
                    v.push(m);
                }
                k += 4;
            }
        }
        let mut r = [0u16; 4];
        let ini = v.len().saturating_sub(4);
        for (j, m) in v[ini..].iter().enumerate() {
            r[j] = *m;
        }
        r
    };

    // --- Pokémon salvajes ---
    let mut zonas_cambiadas = 0;
    if op.salvajes != ModoSalvajes::SinCambios || op.salv_nivel_pct != 0 {
        let mut global: HashMap<u16, u16> = HashMap::new();
        const CUANTOS: [usize; 7] = [12, 12, 12, 5, 5, 5, 5];
        for f in 0..d.enc.archivos.len() {
            let arch = &mut d.enc.archivos[f];
            let temporadas = arch.len() / 232;
            let mut por_zona: HashMap<(u16, usize), u16> = HashMap::new();
            for s in 0..temporadas {
                let base = s * 232;
                // Cada hueco usa su propio nivel: en una misma zona puede haber
                // hierba de nivel 5 y pesca de nivel 55
                let mut off = base + 8;
                for &c in &CUANTOS {
                    for h in 0..c {
                        let o = off + h * 4;
                        let esp = u16le(arch, o) & 0x7FF;
                        if esp == 0 {
                            continue;
                        }
                        let t = tramo(arch[o + 3] as u16, &info.ases_lideres, hay_liga);
                        if op.salv_nivel_pct != 0 {
                            for b in [o + 2, o + 3] {
                                let v = (arch[b] as i32 * (100 + op.salv_nivel_pct) / 100).clamp(1, 100);
                                arch[b] = v as u8;
                            }
                        }
                        let escalar = esc.a_salvajes;
                        let nuevo = match op.salvajes {
                            ModoSalvajes::SinCambios => continue,
                            ModoSalvajes::Aleatorio => ctx.elegir(&mut az, esp, t, op.salv_similar, op.salv_sin_legendarios, escalar),
                            ModoSalvajes::UnoAUnoZona => {
                                if let Some(&n) = por_zona.get(&(esp, t)) {
                                    n
                                } else {
                                    let n = ctx.elegir(&mut az, esp, t, op.salv_similar, op.salv_sin_legendarios, escalar);
                                    por_zona.insert((esp, t), n);
                                    n
                                }
                            }
                            ModoSalvajes::UnoAUnoGlobal => *global.entry(esp).or_insert_with(|| ctx.elegir(&mut az, esp, t, op.salv_similar, op.salv_sin_legendarios, false)),
                        };
                        put16(arch, o, nuevo & 0x7FF);
                    }
                    off += c * 4;
                }
            }
            zonas_cambiadas += 1;
        }
    }

    // --- Entrenadores ---
    let imp = importantes();
    let mut log_entr = String::new();
    let n_entr = d.trd.archivos.len().min(d.trp.archivos.len());
    // Megapiedras (solo Boundless) y especies que pueden megaevolucionar
    let megas = if d.juego == Juego::Boundless { megapiedras(&d.objetos_n, &d.especies_n, n_especies) } else { HashMap::new() };
    let mut piedras_de: HashMap<u16, Vec<u16>> = HashMap::new();
    for (&piedra, &esp) in &megas {
        piedras_de.entry(esp).or_default().push(piedra);
    }
    for v in piedras_de.values_mut() {
        v.sort();
    }
    let mut con_mega: Vec<u16> = piedras_de.keys().copied().filter(|e| ctx.por_idx.contains_key(e)).collect();
    con_mega.sort();
    let n_objetos = d.objetos_n.len();
    let objetos_n = d.objetos_n.clone();
    let juego = d.juego;
    let existe = move |o: u16| -> bool {
        (o as usize) < n_objetos
            && !objetos_n[o as usize].is_empty()
            && !objetos_n[o as usize].starts_with('?')
            && (o != CHALECO_ASALTO || juego == Juego::Boundless)
    };
    let nombre_obj = |o: u16| d.objetos_n.get(o as usize).cloned().unwrap_or_else(|| format!("#{o}"));
    let mut megas_cambiadas = 0usize;
    for i in 1..n_entr {
        let trd = d.trd.archivos[i].clone();
        if trd.len() < 4 || trd[3] == 0 {
            continue;
        }
        let es_imp = imp.contains(&i);
        let mut flags = trd[0];
        let tam0 = 8 + if flags & 2 != 0 { 2 } else { 0 } + if flags & 1 != 0 { 8 } else { 0 };
        let mut trp = d.trp.archivos[i].clone();
        let n = (trd[3] as usize).min(trp.len() / tam0);
        if n == 0 {
            continue;
        }
        trp.truncate(n * tam0);
        // Para dar objetos hace falta el hueco del objeto en cada Pokémon
        if op.entr_objetos && es_imp && flags & 2 == 0 {
            let mut nuevo = Vec::with_capacity(n * (tam0 + 2));
            for j in 0..n {
                let e = &trp[j * tam0..(j + 1) * tam0];
                nuevo.extend_from_slice(&e[..8]);
                nuevo.extend_from_slice(&[0, 0]);
                nuevo.extend_from_slice(&e[8..]);
            }
            trp = nuevo;
            flags |= 2;
            d.trd.archivos[i][0] = flags;
        }
        let tam = 8 + if flags & 2 != 0 { 2 } else { 0 } + if flags & 1 != 0 { 8 } else { 0 };
        let oo = 8; // posición del objeto (si lo hay)
        let mo = 8 + if flags & 2 != 0 { 2 } else { 0 }; // posición de los movimientos
        let nivel_max = (0..n).map(|j| u16le(&trp, j * tam + 2)).max().unwrap_or(1);
        let t = tramo(nivel_max, &info.ases_lideres, hay_liga);
        // Elige sin repetir especie en el mismo equipo (varios intentos)
        let mut en_equipo: Vec<u16> = Vec::new();
        let sin_repetir = |az: &mut Azar, en_equipo: &mut Vec<u16>, f: &mut dyn FnMut(&mut Azar) -> u16| -> u16 {
            let mut e = f(az);
            for _ in 0..8 {
                if !en_equipo.contains(&e) {
                    break;
                }
                e = f(az);
            }
            en_equipo.push(e);
            e
        };
        // 6 Pokémon para los combates importantes
        let mut n_final = n;
        let mut nuevas: Vec<u16> = Vec::new();
        if op.entr_seis_importantes && es_imp && n < 6 {
            let plantilla = trp[(n - 1) * tam..n * tam].to_vec();
            for _ in n..6 {
                let mut e = plantilla.clone();
                put16(&mut e, 2, nivel_max);
                // especie nueva acorde al tramo
                let orig = u16le(&plantilla, 4);
                let esp = if op.entrenadores {
                    orig // se elige abajo junto con el resto
                } else {
                    let originales: Vec<u16> = (0..n).map(|j| u16le(&trp, j * tam + 4)).chain(nuevas.iter().copied()).collect();
                    let mut v = originales.clone();
                    sin_repetir(&mut az, &mut v, &mut |az| ctx.elegir(az, orig, t, true, op.entr_sin_legendarios, esc.a_entrenadores))
                };
                nuevas.push(esp);
                put16(&mut e, 4, esp);
                put16(&mut e, 6, 0);
                if flags & 2 != 0 {
                    put16(&mut e, oo, 0); // sin repetir su objeto (p. ej. una megapiedra)
                }
                trp.extend_from_slice(&e);
            }
            n_final = 6;
        }
        for j in 0..n_final {
            let o = j * tam;
            if op.entr_nivel_pct != 0 {
                let v = (u16le(&trp, o + 2) as i32 * (100 + op.entr_nivel_pct) / 100).clamp(1, 100);
                put16(&mut trp, o + 2, v as u16);
            }
            let cambia = op.entrenadores || (j >= n);
            if op.entrenadores {
                let esp = u16le(&trp, o + 4);
                let piedra = if flags & 2 != 0 { u16le(&trp, o + oo) } else { 0 };
                let similar = op.entr_similar || j >= n;
                let nuevo = if op.entr_megas && megas.contains_key(&piedra) && !con_mega.is_empty() {
                    // Lleva megapiedra: otro Pokémon que también megaevolucione
                    let e = sin_repetir(&mut az, &mut en_equipo, &mut |az| {
                        ctx.elegir_en(az, esp, t, similar, op.entr_sin_legendarios, esc.a_entrenadores, Some(&con_mega))
                    });
                    if let Some(ps) = piedras_de.get(&e) {
                        put16(&mut trp, o + oo, ps[az.hasta(ps.len())]);
                        megas_cambiadas += 1;
                    }
                    e
                } else {
                    sin_repetir(&mut az, &mut en_equipo, &mut |az| ctx.elegir(az, esp, t, similar, op.entr_sin_legendarios, esc.a_entrenadores))
                };
                put16(&mut trp, o + 4, nuevo);
                put16(&mut trp, o + 6, 0);
                trp[o + 1] &= 0x0F; // primera habilidad de la especie
            }
            if cambia && flags & 1 != 0 {
                let ms = movs_a_nivel(&d.aprende, u16le(&trp, o + 4), u16le(&trp, o + 2));
                for (k, m) in ms.iter().enumerate() {
                    put16(&mut trp, o + mo + k * 2, *m);
                }
            }
        }
        // Objetos competitivos (sin tocar las megapiedras)
        if op.entr_objetos && es_imp && flags & 2 != 0 {
            let mut usados: Vec<u16> = (0..n_final).map(|j| u16le(&trp, j * tam + oo)).filter(|o| megas.contains_key(o)).collect();
            for j in 0..n_final {
                let o = j * tam;
                if megas.contains_key(&u16le(&trp, o + oo)) {
                    continue;
                }
                let esp = u16le(&trp, o + 4);
                let Some(p) = d.personal.archivos.get(esp as usize).filter(|p| p.len() >= 8) else { continue };
                let movs: [u16; 4] = if flags & 1 != 0 {
                    [0, 1, 2, 3].map(|k| u16le(&trp, o + mo + k * 2))
                } else {
                    movs_a_nivel(&d.aprende, esp, u16le(&trp, o + 2))
                };
                let (mut fisicos, mut especiales, mut estado) = (0, 0, 0);
                for m in movs.into_iter().filter(|&m| m != 0) {
                    let Some(x) = d.movs.archivos.get(m as usize).filter(|x| x.len() >= 4) else { continue };
                    match (x[2], x[3] > 1) {
                        (1, true) => fisicos += 1,
                        (2, true) => especiales += 1,
                        _ => estado += 1,
                    }
                }
                let perfil = PerfilObj {
                    stats: [p[0], p[1], p[2], p[3], p[4], p[5]],
                    tipos: [p[6], p[7]],
                    final_: hijos.get(esp as usize).is_none_or(|h| h.is_empty()),
                    fisicos,
                    especiales,
                    estado,
                };
                if let Some(obj) = objeto_competitivo(&mut az, &perfil, d.n_tipos, &existe, &usados) {
                    put16(&mut trp, o + oo, obj);
                    usados.push(obj);
                }
            }
        }
        if n_final != n {
            d.trd.archivos[i][3] = n_final as u8;
        }
        if es_imp {
            let eq: Vec<String> = (0..n_final)
                .map(|j| {
                    let o = j * tam;
                    let obj = if flags & 2 != 0 { u16le(&trp, o + oo) } else { 0 };
                    let extra = if obj != 0 { format!(" @ {}", nombre_obj(obj)) } else { String::new() };
                    format!("{} {}{extra}", nombre(u16le(&trp, o + 4)), u16le(&trp, o + 2))
                })
                .collect();
            log_entr += &format!("  #{i:03X} [{}]: {}\n", tf!("tramo {t}", "stage {t}"), eq.join(", "));
        }
        d.trp.archivos[i] = trp;
    }

    d.escribir(nds)?;
    nds.finalizar();

    // Registro
    log += &format!("{}\n", tx("== Escalado de dificultad ==", "== Difficulty scaling =="));
    if esc.activo {
        log += &tf!("Nivel del as de cada líder: {:?}\n", "Level of each leader's ace: {:?}\n", info.ases_lideres);
        for t in 0..TRAMOS {
            log += &tf!(
                "  Tramo {t}: estadísticas base {}..{}{}\n",
                "  Stage {t}: base stat total {}..{}{}\n",
                esc.ebs_min[t],
                esc.ebs_max[t],
                if t >= esc.final_desde { tx(", solo evoluciones finales", ", fully evolved only") } else { "" }
            );
        }
        if nivel_potencia > 0 {
            log += &tf!(
                "Potencia máxima {} hasta el nivel {nivel_potencia} ({cambiados_potencia} movimientos cambiados)\n",
                "Max power {} up to level {nivel_potencia} ({cambiados_potencia} moves changed)\n",
                esc.potencia_max
            );
        }
    } else {
        log += tx("Desactivado\n", "Off\n");
    }
    log += &tf!("\n== Zonas de Pokémon salvajes cambiadas: {zonas_cambiadas} ==\n", "\n== Wild Pokémon areas changed: {zonas_cambiadas} ==\n");
    if !megas.is_empty() {
        log += &tf!("\n== Megaevoluciones de entrenadores cambiadas: {megas_cambiadas} ==\n", "\n== Trainer Mega Evolutions changed: {megas_cambiadas} ==\n");
        let mut v: Vec<(&u16, &u16)> = megas.iter().collect();
        v.sort();
        let l: Vec<String> = v.iter().map(|(p, e)| format!("{} = {}", nombre_obj(**p), nombre(**e))).collect();
        log += &format!("  {}\n", l.join(", "));
    }
    log += &format!("\n{}\n{log_entr}", tx("== Combates importantes ==", "== Important battles =="));
    Ok(log)
}
