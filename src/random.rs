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
        Azar(semilla ^ 0x9E37_79B9_7F4A_7C15)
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
    /// Más probable si el movimiento es de su tipo (90 %), Normal (50 %), otro (25 %)
    PorTipo,
    Total,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoIniciales {
    SinCambios,
    Personalizados,
    Aleatorios,
    /// Básicos que evolucionan dos veces
    DosEvoluciones,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoEstaticos {
    SinCambios,
    /// Legendario por legendario y normal por normal
    LegPorLeg,
    Aleatorio,
    Similar,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModoIntercambios {
    SinCambios,
    SoloDados,
    Ambos,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dificultad {
    Normal,
    Dificil,
    Personalizada,
}

/// Tramos: 0 = antes de la 1.ª medalla ... 8 = Liga Pokémon y después.
pub const TRAMOS: usize = 9;
/// Valor de `Escalado::potencia` que significa «sin límite».
pub const POTENCIA_LIBRE: u8 = 255;

#[derive(Clone, Debug, PartialEq)]
pub struct Escalado {
    pub activo: bool,
    /// Suma máxima de estadísticas base en cada tramo
    pub ebs_max: [u16; TRAMOS],
    /// Suma mínima (para que dejen de salir Pokémon como Caterpie)
    pub ebs_min: [u16; TRAMOS],
    /// Desde este tramo solo salen Pokémon que ya no evolucionan
    pub final_desde: usize,
    /// Potencia máxima de los movimientos que se aprenden en cada tramo
    /// (por nivel). `POTENCIA_LIBRE` = sin límite.
    pub potencia: [u8; TRAMOS],
    pub a_salvajes: bool,
    pub a_entrenadores: bool,
}

impl Escalado {
    /// Copia los valores de un preajuste (tabla, evoluciones finales y potencia)
    /// sin tocar si está activo ni a qué se aplica.
    pub fn tomar_valores(&mut self, otro: &Escalado) {
        self.ebs_max = otro.ebs_max;
        self.ebs_min = otro.ebs_min;
        self.final_desde = otro.final_desde;
        self.potencia = otro.potencia;
    }

    /// Preajuste difícil: Pokémon más fuertes antes, evoluciones finales desde
    /// la 4.ª medalla y ataques algo más potentes al principio.
    pub fn dificil() -> Self {
        Escalado {
            ebs_max: [430, 470, 510, 560, 600, 650, 999, 999, 999],
            ebs_min: [0, 0, 300, 360, 400, 440, 470, 490, 500],
            final_desde: 4,
            potencia: [70, 80, 90, 100, 120, POTENCIA_LIBRE, POTENCIA_LIBRE, POTENCIA_LIBRE, POTENCIA_LIBRE],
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
            potencia: [60, 60, 75, 90, 100, 120, POTENCIA_LIBRE, POTENCIA_LIBRE, POTENCIA_LIBRE],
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
    /// Mínimo de ataques que hacen daño entre los 4 que conoce un Pokémon a
    /// cualquier nivel (0 = sin garantía)
    pub movs_dano_min: u8,
    /// Mínimo de ataques de su tipo (que hacen daño) entre los 4 últimos aprendidos
    pub movs_stab_min: u8,
    /// Probabilidad (0-100) de que un ataque de daño se cambie por uno de la
    /// categoría (física o especial) que le conviene según sus estadísticas;
    /// también en la compatibilidad de MT y tutores
    pub prob_categoria: u8,
    /// Añadir movimientos que faltan en Boundless (experimental)
    pub movs_nuevos_activo: bool,
    /// Cuáles (números de movimiento)
    pub movs_nuevos: Vec<u16>,
    pub mt_compat: ModoMt,
    // MT y tutores
    pub mt_movs: bool,
    /// Las MT con movimientos de campo (Destello, Excavar...) no cambian
    pub mt_mantener_campo: bool,
    /// Porcentaje mínimo de MT (y tutores) que hacen daño
    pub mt_pct_dano: u8,
    pub mt_sin_rotos: bool,
    /// Si aprende el movimiento de una MT por nivel, también por MT
    pub mt_compat_sanidad: bool,
    /// Las evoluciones aprenden las mismas MT que su preevolución
    pub mt_compat_evos: bool,
    /// Todos aprenden todas las MO
    pub mo_total: bool,
    pub tutor_movs: bool,
    pub tutor_mantener_campo: bool,
    pub tutor_pct_dano: u8,
    pub tutor_sin_rotos: bool,
    pub tutor_compat: ModoMt,
    pub tutor_compat_sanidad: bool,
    pub tutor_compat_evos: bool,
    // Objetos
    pub objetos_suelo: Modo3,
    pub obj_sin_malos: bool,
    /// Las MT del suelo se mezclan entre ellas (siguen siendo MT)
    pub obj_mezclar_mt: bool,
    /// También pueden salir megapiedras en los objetos del suelo (Boundless)
    pub obj_megapiedras: bool,
    /// Probabilidad (0-100) de que cada objeto aleatorio del suelo sea una megapiedra
    pub obj_mega_pct: u8,
    /// También pueden salir MT en los objetos del suelo (sin repetir)
    pub obj_mts: bool,
    /// Probabilidad (0-100) de que cada objeto aleatorio del suelo sea una MT
    pub obj_mt_pct: u8,
    /// Objetos que entregan los NPC (nunca los de la historia)
    pub objetos_npc: Modo3,
    /// Objetos que llevan los Pokémon salvajes
    pub objetos_salvajes: bool,
    /// Mochila activa contra entrenadores en modo Normal y Reto (Boundless)
    pub mochila_entrenadores: bool,
    /// Tiendas del segundo dependiente de los Centros Pokémon
    pub tiendas: bool,
    /// También las del segundo dependiente que vende MT (cambian por otras MT)
    pub tiendas_mt: bool,
    // Entrenadores
    pub entrenadores: bool,
    pub entr_similar: bool,
    pub entr_sin_legendarios: bool,
    /// Cambiar el número de Pokémon de los combates importantes
    pub entr_tam_importantes: bool,
    /// Número de Pokémon de cada combate importante (en el orden de `COMBATES`)
    pub entr_tam: [u8; N_COMBATES],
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
    // Iniciales, estáticos e intercambios
    pub iniciales: ModoIniciales,
    /// Especies elegidas a mano (índice interno de la especie)
    pub iniciales_pers: [u16; 3],
    pub estaticos: ModoEstaticos,
    pub est_nivel_pct: i32,
    pub intercambios: ModoIntercambios,
    pub inter_ivs: bool,
    pub inter_objetos: bool,
    /// Ni el que te dan ni el que piden puede ser legendario o singular
    pub inter_sin_legendarios: bool,
    /// El que piden, de fuerza parecida al original
    pub inter_similar: bool,
    pub dificultad: Dificultad,
}

impl Default for Opciones {
    fn default() -> Self {
        Opciones {
            estadisticas: Modo3::SinCambios,
            tipos: Modo3::SinCambios,
            tipos_seguir_evos: true,
            habilidades: false,
            habilidades_seguir_evos: false,
            sin_superguarda: true,
            ratio_captura_min: 0,
            movs_potencia: false,
            movs_precision: false,
            movs_pp: false,
            movs_tipo: false,
            aprendizaje: ModoMovs::SinCambios,
            prob_stab: 15,
            sin_movs_rotos: true,
            movs_dano_min: 1,
            movs_stab_min: 1,
            prob_categoria: 15,
            movs_nuevos_activo: false,
            movs_nuevos: crate::movs_nuevos::GRUPO_A.iter().map(|m| m.id).collect(),
            mt_compat: ModoMt::SinCambios,
            mt_movs: false,
            mt_mantener_campo: true,
            mt_pct_dano: 40,
            mt_sin_rotos: true,
            mt_compat_sanidad: true,
            mt_compat_evos: false,
            mo_total: false,
            tutor_movs: false,
            tutor_mantener_campo: true,
            tutor_pct_dano: 40,
            tutor_sin_rotos: true,
            tutor_compat: ModoMt::SinCambios,
            tutor_compat_sanidad: true,
            tutor_compat_evos: false,
            objetos_suelo: Modo3::SinCambios,
            obj_sin_malos: true,
            obj_mezclar_mt: false,
            obj_megapiedras: false,
            obj_mega_pct: 3,
            obj_mts: false,
            obj_mt_pct: 3,
            objetos_npc: Modo3::SinCambios,
            objetos_salvajes: false,
            mochila_entrenadores: false,
            tiendas: false,
            tiendas_mt: false,
            entrenadores: true,
            entr_similar: false,
            entr_sin_legendarios: true,
            entr_tam_importantes: true,
            entr_tam: tam_combates(Dificultad::Normal),
            entr_nivel_pct: 0,
            entr_objetos: false,
            entr_megas: true,
            salvajes: ModoSalvajes::Aleatorio,
            salv_similar: false,
            salv_sin_legendarios: true,
            salv_nivel_pct: 0,
            escalado: Escalado::default(),
            iniciales: ModoIniciales::DosEvoluciones,
            iniciales_pers: [495, 498, 501],
            estaticos: ModoEstaticos::SinCambios,
            est_nivel_pct: 0,
            intercambios: ModoIntercambios::SinCambios,
            inter_ivs: false,
            inter_objetos: false,
            inter_sin_legendarios: true,
            inter_similar: false,
            dificultad: Dificultad::Normal,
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
    /// Nombres de las especies (para elegir iniciales a mano)
    pub nombres_especies: Vec<String>,
    pub n_especies: usize,
    /// Iniciales originales (Snivy, Tepig y Oshawott en la ROM sin cambios)
    pub iniciales_orig: Option<[u16; 3]>,
    /// Especies elegibles (para calcular los iniciales sin leer la ROM)
    pool: Vec<Esp>,
    /// Especies básicas que evolucionan dos veces
    basicos_dos: Vec<u16>,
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

/// Un combate importante: nombre y entrenadores (todas sus versiones).
pub struct Combate {
    pub es: &'static str,
    pub en: &'static str,
    ids: &'static [usize],
}

const fn rival(r: usize) -> [usize; 3] {
    [r, r + 1, r + 2]
}
const R1: [usize; 3] = rival(0xa1);
const R2: [usize; 3] = rival(0xa6);
const R3: [usize; 3] = rival(0x24c);
const R4: [usize; 3] = rival(0x170);
const R5: [usize; 3] = rival(0x17a);
const R6: [usize; 3] = rival(0x2bd);
const R7: [usize; 3] = rival(0x31a);
const R8: [usize; 3] = rival(0x2ac);
const R9: [usize; 3] = rival(0x2b5);
const R10: [usize; 3] = rival(0x2b8);

pub const N_COMBATES: usize = 20;
/// Combates importantes en el orden de la historia (por nivel).
pub const COMBATES: [Combate; N_COMBATES] = [
    Combate { es: "Rival, 1.er combate (el del inicial)", en: "Rival, 1st battle (starter)", ids: &R1 },
    Combate { es: "Rival, 2.º combate", en: "Rival, 2nd battle", ids: &R2 },
    Combate { es: "Líder 1", en: "Leader 1", ids: &LIDERES[0] },
    Combate { es: "Líder 2", en: "Leader 2", ids: &LIDERES[1] },
    Combate { es: "Rival, 3.er combate", en: "Rival, 3rd battle", ids: &R3 },
    Combate { es: "Líder 3", en: "Leader 3", ids: &LIDERES[2] },
    Combate { es: "Líder 4", en: "Leader 4", ids: &LIDERES[3] },
    Combate { es: "Líder 5", en: "Leader 5", ids: &LIDERES[4] },
    Combate { es: "Rival, 4.º combate", en: "Rival, 4th battle", ids: &R4 },
    Combate { es: "Líder 6", en: "Leader 6", ids: &LIDERES[5] },
    Combate { es: "Rival, 5.º combate", en: "Rival, 5th battle", ids: &R5 },
    Combate { es: "Rival, 6.º combate", en: "Rival, 6th battle", ids: &R6 },
    Combate { es: "Líder 7", en: "Leader 7", ids: &LIDERES[6] },
    Combate { es: "Líder 8", en: "Leader 8", ids: &LIDERES[7] },
    Combate { es: "Rival, 7.º combate", en: "Rival, 7th battle", ids: &R7 },
    Combate { es: "Alto Mando", en: "Elite Four", ids: &ALTO_MANDO },
    Combate { es: "Campeón", en: "Champion", ids: &CAMPEON },
    Combate { es: "Rival, 8.º combate", en: "Rival, 8th battle", ids: &R8 },
    Combate { es: "Rival, 9.º combate", en: "Rival, 9th battle", ids: &R9 },
    Combate { es: "Rival, 10.º combate", en: "Rival, 10th battle", ids: &R10 },
];

/// Número de Pokémon de cada combate importante según la dificultad: el 1.er
/// combate con el rival con 1; hasta el 1.er gimnasio, 4 (5 en difícil); hasta
/// el 2.º, 5 (6 en difícil); después, 6.
pub fn tam_combates(d: Dificultad) -> [u8; N_COMBATES] {
    let mut v = [6u8; N_COMBATES];
    v[0] = 1;
    let (g1, g2) = if d == Dificultad::Dificil { (5, 6) } else { (4, 5) };
    v[1] = g1;
    v[2] = g1;
    v[3] = g2;
    v
}

/// Combate importante al que pertenece un entrenador.
fn combate_de(i: usize) -> Option<usize> {
    COMBATES.iter().position(|c| c.ids.contains(&i))
}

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
/// Movimientos de campo (no se cambian las MT que los tienen si se pide)
const MOVS_CAMPO: &[u16] = &[15, 19, 57, 70, 127, 291, 148, 91, 100, 230, 249];
/// Entradas de la tabla de MT del ARM9: MT01-92, MO01-06, MT93-95
const MT_TOTAL: usize = 101;

/// Objetos que son MT: 01-92, 93-95 y, en Boundless, 96 en adelante (los que
/// no existen en la versión no tienen nombre).
fn objetos_mt() -> impl Iterator<Item = u16> {
    (328..420u16).chain(618..621).chain(1024..1178)
}
fn es_obj_mt(o: u16) -> bool {
    (328..420).contains(&o) || (618..621).contains(&o) || (1024..1178).contains(&o)
}

/// Una MT de Boundless desde la 96.
struct MtExtra {
    /// Posición del movimiento en el ARM9
    pos: usize,
    objeto: u16,
    /// Fila de su compatibilidad en el archivo «TML1»
    fila: usize,
}

/// Tabla de las MT de Boundless desde la 96 (acaba con la MO07, que no se
/// incluye). Hasta la v1.0.9 cada entrada es {objeto, movimiento, bit | n.º << 8}
/// y desde la v1.1.0 {objeto, movimiento, n.º, bit}. Los bits empiezan en 101.
fn mts_extra(a9: &[u8], n_movs: usize) -> Vec<MtExtra> {
    let h = |p: usize| a9.get(p..p + 2).map(|b| u16::from_le_bytes([b[0], b[1]])).unwrap_or(0);
    for paso in [8usize, 6] {
        let bit = |p: usize| if paso == 8 { h(p + 6) } else { h(p + 4) & 0xFF };
        for p in (0..a9.len().saturating_sub(200)).step_by(2) {
            if h(p) != 1024 || h(p + paso) != 1025 {
                continue;
            }
            let v: Vec<MtExtra> = (0..154)
                .map(|k| (k, p + k * paso))
                .take_while(|&(k, q)| h(q) == 1024 + k as u16 && bit(q) == 101 + k as u16 && (1..n_movs).contains(&(h(q + 2) as usize)))
                .map(|(k, q)| MtExtra { pos: q + 2, objeto: h(q), fila: k })
                .collect();
            if v.len() >= 20 {
                return v;
            }
        }
    }
    Vec::new()
}

/// Archivo de a/0/2/5 con qué especies aprenden las MT desde la 96: «TML1», n.º
/// de especies y formas, bytes por fila y una fila de bits por MT (u16 los dos
/// números; las filas desde el byte 8).
const TML1: &[u8] = b"TML1";
/// Bytes de los datos de una especie; detrás se ponen los bits de «TML1»
/// mientras se aleatoriza la compatibilidad.
const TAM_PERSONAL: usize = 0x4C;
const FILAS_TML1: usize = 154;
const TAM_AMPLIADO: usize = TAM_PERSONAL + FILAS_TML1.div_ceil(8);

// ---------------------------------------------------------------------------
// Objetos que entregan los NPC
// ---------------------------------------------------------------------------
/// Objetos que no se quitan nunca a un NPC aunque tengan precio: Poké Ball (las
/// del principio), partes (72-75) y Escama Corazón (pagan movimientos), fósiles,
/// Repartir Experiencia, Huevo Suerte, Flecha Venenosa (la pide un entrenador) y
/// Orbe Pase.
const NPC_INTOCABLES: &[u16] = &[4, 72, 73, 74, 75, 93, 99, 100, 101, 102, 103, 104, 105, 216, 231, 245, 572, 573, 575];
/// Regalos que usan una rutina que también sirve para vender: (archivo, rutina,
/// objeto). Los demás de esas rutinas son compras y no se tocan.
const NPC_SUELTOS: &[(usize, u16, u16)] = &[(52, 2806, 31), (52, 2806, 32), (498, 2801, 33), (516, 2806, 7), (638, 2801, 109), (810, 2802, 277), (1048, 2806, 577), (1060, 2806, 577)];

struct RegaloNpc {
    archivo: usize,
    objeto: u16,
    /// Da más de una unidad
    varios: bool,
    /// Sitios del script con el objeto: donde se da y donde se mira si cabe
    posiciones: Vec<usize>,
}

/// Objetos que algún script quita (0xB6) o comprueba si se tienen (0xB8). El
/// Agua Fresca queda fuera: se compra en las máquinas.
fn objetos_pedidos(scripts: &[Vec<u8>]) -> std::collections::HashSet<u16> {
    let mut r = std::collections::HashSet::new();
    for s in scripts {
        for p in 0..s.len().saturating_sub(7) {
            if matches!(u16le(s, p), 0xB6 | 0xB8) && cantidad_valida(u16le(s, p + 4)) && es_variable(u16le(s, p + 6)) {
                r.insert(u16le(s, p + 2));
            }
        }
    }
    r.remove(&30);
    r
}
fn es_variable(v: u16) -> bool {
    (0x8000..0x8060).contains(&v)
}
fn cantidad_valida(v: u16) -> bool {
    (1..100).contains(&v) || es_variable(v)
}

/// Busca en los scripts (a/0/5/6) los regalos con un objeto fijo. El juego guarda
/// el objeto en la variable 0x8000 y la cantidad en la 0x8001 (órdenes 0x28 o
/// 0x2A) y llama a una rutina (0x1C): 2805, o 2800 con los mensajes en las
/// variables 0x8002-0x8005. El mismo objeto en el mismo script es un solo regalo.
fn regalos_npc(scripts: &[Vec<u8>]) -> Vec<RegaloNpc> {
    let mut r: Vec<RegaloNpc> = Vec::new();
    for (archivo, s) in scripts.iter().enumerate() {
        let inicio = r.len();
        let pone = |p: usize, var: u16| p + 6 <= s.len() && matches!(u16le(s, p), 0x28 | 0x2A) && u16le(s, p + 2) == var;
        for p in 0..s.len().saturating_sub(15) {
            if !pone(p, 0x8000) || !pone(p + 6, 0x8001) {
                continue;
            }
            let (objeto, cantidad) = (u16le(s, p + 4), u16le(s, p + 10));
            if !(1..0x4000).contains(&objeto) || !(1..100).contains(&cantidad) {
                continue;
            }
            let mut q = p + 12;
            let mensajes = (0x8002..=0x8005).all(|v| {
                let si = pone(q, v);
                q += 6;
                si
            });
            let rutina = if mensajes && q + 8 <= s.len() && u16le(s, q) == 0xCC && u16le(s, q + 4) == 0x1C {
                u16le(s, q + 6)
            } else if u16le(s, p + 12) == 0x1C {
                u16le(s, p + 14)
            } else {
                continue;
            };
            if !matches!((mensajes, rutina), (true, 2800) | (false, 2805)) && !NPC_SUELTOS.contains(&(archivo, rutina, objeto)) {
                continue;
            }
            match r[inicio..].iter_mut().find(|x| x.objeto == objeto) {
                Some(x) => {
                    x.varios |= cantidad > 1;
                    x.posiciones.push(p + 4);
                }
                None => r.push(RegaloNpc { archivo, objeto, varios: cantidad > 1, posiciones: vec![p + 4] }),
            }
        }
        // «¿Cabe en la Mochila?» (0xB7) del mismo objeto
        for x in r[inicio..].iter_mut() {
            for p in 0..s.len().saturating_sub(7) {
                if u16le(s, p) == 0xB7 && u16le(s, p + 2) == x.objeto && cantidad_valida(u16le(s, p + 4)) && es_variable(u16le(s, p + 6)) {
                    x.posiciones.push(p + 2);
                }
            }
        }
    }
    r
}

/// Nombre del lugar de cada archivo de scripts, según la tabla de zonas (a/0/1/2).
fn lugares_por_script(nds: &Nds, txt: &Narc) -> Option<HashMap<usize, String>> {
    let zonas = Narc::leer(nds.archivo("a/0/1/2").ok()?).ok()?;
    let nombres = textos(txt.archivos.get(109)?);
    let mut r = HashMap::new();
    for z in zonas.archivos.first()?.chunks_exact(48) {
        if let Some(n) = nombres.get((u16le(z, 26) & 0x3FF) as usize) {
            r.entry(u16le(z, 6) as usize).or_insert_with(|| n.clone());
        }
    }
    Some(r)
}

/// Tiendas del segundo dependiente (archivo de a/2/8/2, nombre en español e
/// inglés). Las de Gres, Mayólica, Loza y Chamota venden MT.
const TIENDAS_SEGUNDAS: &[(usize, &str, &str)] = &[
    (6, "Pueblo Terracota", "Accumula Town"),
    (7, "Ciudad Gres", "Striaton City"),
    (8, "Ciudad Esmalte", "Nacrene City"),
    (9, "Ciudad Porcelana", "Castelia City"),
    (10, "Ciudad Mayólica", "Nimbasa City"),
    (11, "Ciudad Fayenza", "Driftveil City"),
    (12, "Ciudad Loza", "Mistralton City"),
    (13, "Ciudad Teja", "Icirrus City"),
    (14, "Ciudad Caolín", "Opelucid City"),
    (15, "Calle Victoria", "Victory Road"),
    (16, "Liga Pokémon", "Pokémon League"),
    (17, "Pueblo Chamota", "Lacunosa Town"),
    (18, "Pueblo Arenisca", "Undella Town"),
    (19, "Ciudad Negra / Bosque Blanco", "Black City / White Forest"),
    (27, "Ciudad Engobe", "Aspertia City"),
    (28, "Ciudad Hormigón", "Virbank City"),
    (29, "Ciudad Marga", "Humilau City"),
    (30, "Pueblo Hiedra", "Floccesy Town"),
    (31, "Pueblo Ocre", "Lentimas Town"),
];
const TUTORES: usize = 60;

/// Busca la tabla de tutores del overlay 36: 60 entradas de 12 bytes
/// (movimiento, 0, coste en PB, orden en la lista).
fn buscar_tutores(ovl: &[u8], n_movs: usize) -> Option<usize> {
    let ok = |o: usize| -> bool {
        let m = u16le(ovl, o) as usize;
        m > 0 && m < n_movs && u16le(ovl, o + 2) == 0 && u32::from_le_bytes(ovl[o + 4..o + 8].try_into().unwrap()) <= 64 && u32::from_le_bytes(ovl[o + 8..o + 12].try_into().unwrap()) <= 20
    };
    let mut res = None;
    let mut o = 0;
    while o + TUTORES * 12 <= ovl.len() {
        if (0..TUTORES).all(|k| ok(o + k * 12)) && (o < 12 || !ok(o - 12)) {
            if res.is_some() {
                return None; // ambiguo
            }
            res = Some(o);
            o += TUTORES * 12;
            continue;
        }
        o += 4;
    }
    res
}

/// Byte y bit de la compatibilidad con el tutor `x` (orden de la tabla) en
/// los datos de la especie: el orden de los bits no es el de la tabla.
fn bit_tutor(x: usize) -> Option<(usize, u8)> {
    const EN_TABLA: [usize; 4] = [13, 15, 15, 17];
    const EN_PERSONAL_A_TABLA: [usize; 4] = [1, 3, 0, 2];
    let mut g = 0;
    let mut i = x;
    while g < 4 && i >= EN_TABLA[g] {
        i -= EN_TABLA[g];
        g += 1;
    }
    let mt = EN_PERSONAL_A_TABLA.iter().position(|&v| v == g)?;
    Some((0x3C + mt * 4 + i / 8, (i % 8) as u8))
}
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
    obj_datos: Narc,
    scripts: Narc,
    txt: Narc,
    scripts_cambiados: bool,
    txt_cambiado: bool,
    habilidades_n: Vec<String>,
    n_tipos: u8,
}

impl Datos5 {
    fn leer(nds: &Nds) -> Result<Datos5, String> {
        let (juego, _) = detectar(nds)?;
        let txt0 = Narc::leer(nds.archivo("a/0/0/2")?)?;
        let t = |i: usize| txt0.archivos.get(i).map(|d| textos(d)).unwrap_or_default();
        let n_tipos = match juego {
            Juego::Negro2 => 17,
            Juego::Boundless => 18,
        };
        Ok(Datos5 {
            juego,
            especies_n: t(90),
            movs_n: t(403),
            objetos_n: t(64),
            habilidades_n: t(374),
            personal: Narc::leer(nds.archivo("a/0/1/6")?)?,
            aprende: Narc::leer(nds.archivo("a/0/1/8")?)?,
            evol: Narc::leer(nds.archivo("a/0/1/9")?)?,
            movs: Narc::leer(nds.archivo("a/0/2/1")?)?,
            trd: Narc::leer(nds.archivo("a/0/9/1")?)?,
            trp: Narc::leer(nds.archivo("a/0/9/2")?)?,
            enc: Narc::leer(nds.archivo("a/1/2/7")?)?,
            obj_datos: Narc::leer(nds.archivo("a/0/2/4")?)?,
            scripts: Narc::leer(nds.archivo("a/0/5/6")?)?,
            txt: Narc::leer(nds.archivo("a/0/0/2")?)?,
            scripts_cambiados: false,
            txt_cambiado: false,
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
        if self.scripts_cambiados {
            nds.reemplazar("a/0/5/6", &self.scripts.escribir())?;
        }
        if self.txt_cambiado {
            nds.reemplazar("a/0/0/2", &self.txt.escribir())?;
        }
        Ok(())
    }
}

/// Categoría de ataque que le conviene a una especie: 1 física si su Ataque es
/// mayor que su Ataque Especial, 2 especial si es al revés, 0 si son iguales.
fn categoria_pref(p: &[u8]) -> u8 {
    if p.len() < 5 {
        return 0;
    }
    match p[1].cmp(&p[4]) {
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => 2,
        std::cmp::Ordering::Equal => 0,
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

pub fn leer_info(nds: &Nds, nacional: &[u16]) -> Result<InfoRom, String> {
    let (juego, espanol) = detectar(nds)?;
    let d = Datos5::leer(nds)?;
    let n_especies = num_especies(&d);
    let (hijos, padre) = evoluciones(&d, n_especies);
    let dex = |i: usize| -> u16 {
        match d.juego {
            Juego::Negro2 => i as u16,
            Juego::Boundless => nacional.get(i).copied().unwrap_or(0),
        }
    };
    let mut pool = Vec::new();
    let mut basicos_dos = Vec::new();
    for i in 1..=n_especies {
        let p = &d.personal.archivos[i];
        let valida = p.len() >= 0x2C && ebs(p) > 0 && dex(i) > 0 && !d.especies_n.get(i).map(|n| n.is_empty() || n.starts_with('-')).unwrap_or(true);
        if !valida {
            continue;
        }
        let legendario = LEGENDARIOS.contains(&dex(i));
        pool.push(Esp { idx: i as u16, ebs: ebs(p), legendario, final_: hijos[i].is_empty() });
        if !legendario && padre[i].is_none() && hijos[i].iter().any(|&h| !hijos[h as usize].is_empty()) {
            basicos_dos.push(i as u16);
        }
    }
    let pos: Vec<_> = INICIALES.iter().map(|e| localizar(&d.scripts, e).0).collect();
    let iniciales_orig = if pos.len() == 3 && pos.iter().all(|p| !p.is_empty() && p.iter().all(|x| x.is_some())) {
        let v: Vec<u16> = pos.iter().map(|p| { let (f, o) = p[0].unwrap(); u16le(&d.scripts.archivos[f], o) }).collect();
        Some([v[0], v[1], v[2]])
    } else {
        None
    };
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
        n_especies,
        nombres_especies: d.especies_n.clone(),
        iniciales_orig,
        pool,
        basicos_dos,
    })
}

fn num_especies(d: &Datos5) -> usize {
    let n_pers = d.personal.archivos.len();
    match d.juego {
        Juego::Negro2 => 649.min(d.especies_n.len().saturating_sub(1)).min(n_pers.saturating_sub(1)),
        Juego::Boundless => d.especies_n.len().saturating_sub(1).min(n_pers.saturating_sub(1)),
    }
}

/// Evoluciones: en qué evoluciona cada especie y de cuál viene.
fn evoluciones(d: &Datos5, n_especies: usize) -> (Vec<Vec<u16>>, Vec<Option<u16>>) {
    let n_pers = d.personal.archivos.len();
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
    (hijos, padre)
}

impl InfoRom {
    /// Los 3 iniciales que saldrán con estas opciones y esta semilla. Usa un
    /// azar propio de la semilla, así se pueden enseñar antes de aleatorizar.
    pub fn elegir_iniciales(&self, op: &Opciones, semilla: u64) -> Option<[u16; 3]> {
        let orig = self.iniciales_orig?;
        let valido = |e: u16| e > 0 && (e as usize) <= self.n_especies;
        let mut az = Azar::new(semilla ^ 0x5EED_1A1C_1A1E_0003);
        let por_idx: HashMap<u16, usize> = self.pool.iter().enumerate().map(|(k, e)| (e.idx, k)).collect();
        let ctx = Contexto { pool: self.pool.clone(), por_idx, op };
        let mut r = orig;
        for k in 0..3 {
            let mut e = orig[k];
            for _ in 0..50 {
                e = match op.iniciales {
                    ModoIniciales::SinCambios => orig[k],
                    ModoIniciales::Personalizados => op.iniciales_pers[k],
                    ModoIniciales::DosEvoluciones => az.de(&self.basicos_dos).copied().unwrap_or(orig[k]),
                    ModoIniciales::Aleatorios => ctx.elegir(&mut az, orig[k], 0, false, true, op.escalado.activo),
                };
                if matches!(op.iniciales, ModoIniciales::SinCambios | ModoIniciales::Personalizados) || !r[..k].contains(&e) {
                    break;
                }
            }
            r[k] = if valido(e) { e } else { orig[k] };
        }
        Some(r)
    }
}

#[derive(Clone, Debug)]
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
// Pokémon estáticos e iniciales (en los scripts a/0/5/6)
// ---------------------------------------------------------------------------
// Posiciones de Negro 2 (USA) con los 6 bytes de antes y la especie: en otras
// versiones o en Boundless los scripts se mueven, así que cada dato se busca
// por ese contexto dentro del mismo script. Nivel y forma: (índice de la
// especie de referencia, distancia en bytes).
struct Estatico {
    nombre: &'static str,
    especie: &'static [(usize, usize, [u8; 8])],
    nivel: &'static [(usize, isize)],
    forma: &'static [(usize, isize)],
}

#[rustfmt::skip]
const ESTATICOS: &[Estatico] = &[
    Estatico { nombre: "Cobalion", especie: &[(662, 0x1DE, [0x71, 0x01, 0x00, 0x00, 0xAB, 0x00, 0x7E, 0x02]), (662, 0x240, [0x00, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7E, 0x02]), (740, 0xCD, [0x00, 0x00, 0x65, 0x00, 0xAB, 0x00, 0x7E, 0x02]), (740, 0xFC, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0x7E, 0x02]), (740, 0x12C, [0x23, 0x80, 0x01, 0x00, 0x74, 0x01, 0x7E, 0x02]), (740, 0x14C, [0x24, 0x80, 0x01, 0x00, 0x74, 0x01, 0x7E, 0x02])], nivel: &[(4, 2), (5, 2)], forma: &[] },
    Estatico { nombre: "Virizion", especie: &[(730, 0x13A, [0x03, 0x00, 0x08, 0x00, 0xAB, 0x00, 0x80, 0x02]), (730, 0x15F, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0x80, 0x02]), (730, 0x19B, [0x23, 0x80, 0x01, 0x00, 0x74, 0x01, 0x80, 0x02]), (730, 0x1BB, [0x24, 0x80, 0x01, 0x00, 0x74, 0x01, 0x80, 0x02])], nivel: &[(2, 2), (3, 2)], forma: &[] },
    Estatico { nombre: "Terrakion", especie: &[(948, 0x45D, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0x7F, 0x02]), (948, 0x48D, [0x23, 0x80, 0x01, 0x00, 0x74, 0x01, 0x7F, 0x02]), (948, 0x4AD, [0x24, 0x80, 0x01, 0x00, 0x74, 0x01, 0x7F, 0x02])], nivel: &[(1, 2), (2, 2)], forma: &[] },
    Estatico { nombre: "Reshiram", especie: &[(426, 0x38A, [0x19, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x83, 0x02]), (426, 0x39B, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0x83, 0x02]), (556, 0x367, [0x00, 0x08, 0x00, 0x01, 0xAB, 0x00, 0x83, 0x02]), (556, 0x568, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x83, 0x02]), (556, 0x5E6, [0x19, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x83, 0x02]), (556, 0x6E1, [0x18, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x83, 0x02]), (1208, 0x3A4, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x83, 0x02]), (1208, 0xA6A, [0x00, 0x34, 0x00, 0x01, 0xAB, 0x00, 0x83, 0x02]), (1208, 0x717, [0x00, 0x22, 0x00, 0x02, 0xAB, 0x00, 0x83, 0x02])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Zekrom", especie: &[(426, 0x36B, [0x1F, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x84, 0x02]), (426, 0x37C, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0x84, 0x02]), (556, 0x350, [0x00, 0x07, 0x00, 0x01, 0xAB, 0x00, 0x84, 0x02]), (556, 0x551, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x84, 0x02]), (556, 0x5C7, [0x1F, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x84, 0x02]), (556, 0x6C3, [0x1E, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x84, 0x02]), (1208, 0x38D, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x84, 0x02]), (1208, 0xA53, [0x00, 0x33, 0x00, 0x01, 0xAB, 0x00, 0x84, 0x02]), (1208, 0x706, [0x00, 0x21, 0x00, 0x02, 0xAB, 0x00, 0x84, 0x02])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Kyurem", especie: &[(1112, 0x133, [0x03, 0x00, 0x0C, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1122, 0x2BA, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1122, 0x311, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1128, 0x37A, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1128, 0x3D1, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1208, 0x1B7, [0x01, 0x00, 0xB4, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1208, 0x1F8, [0x00, 0x01, 0x39, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1208, 0x723, [0x4B, 0x00, 0x39, 0x00, 0xAB, 0x00, 0x86, 0x02]), (1208, 0xF3D, [0xA6, 0x00, 0x47, 0x05, 0xAB, 0x00, 0x86, 0x02]), (1208, 0xF4E, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0x86, 0x02])], nivel: &[(9, 2)], forma: &[] },
    Estatico { nombre: "Kyurem-Black", especie: &[(1208, 0xD8B, [0x00, 0x1F, 0x00, 0x02, 0xAB, 0x00, 0x86, 0x02]), (1208, 0xD97, [0x4B, 0x00, 0x39, 0x00, 0x97, 0x02, 0x86, 0x02])], nivel: &[(1, 2)], forma: &[(0, 2), (1, 4)] },
    Estatico { nombre: "Kyurem-White", especie: &[(1208, 0xDB6, [0x00, 0x20, 0x00, 0x02, 0xAB, 0x00, 0x86, 0x02]), (1208, 0xDC2, [0x4B, 0x00, 0x39, 0x00, 0x97, 0x02, 0x86, 0x02])], nivel: &[(1, 2)], forma: &[(0, 2), (1, 4)] },
    Estatico { nombre: "Latias", especie: &[(304, 0xCC, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x14B, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x1BC, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x237, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x327, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x3E6, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x4A1, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x54A, [0x11, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x5BD, [0x19, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7C, 0x01]), (304, 0x5CE, [0x4B, 0x00, 0x3F, 0x00, 0x74, 0x01, 0x7C, 0x01])], nivel: &[(9, 2)], forma: &[] },
    Estatico { nombre: "Latios", especie: &[(304, 0xB5, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x134, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x1A5, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x220, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x310, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x3CF, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x48A, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x533, [0x17, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x59E, [0x1F, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x7D, 0x01]), (304, 0x5AF, [0x4B, 0x00, 0x3F, 0x00, 0x74, 0x01, 0x7D, 0x01])], nivel: &[(9, 2)], forma: &[] },
    Estatico { nombre: "Uxie", especie: &[(32, 0x247, [0x03, 0x00, 0x1E, 0x00, 0xAB, 0x00, 0xE0, 0x01]), (32, 0x2B0, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0xE0, 0x01]), (32, 0x2C1, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE0, 0x01]), (1034, 0x12A, [0x0F, 0x00, 0x01, 0x00, 0xAB, 0x00, 0xE0, 0x01])], nivel: &[(2, 2)], forma: &[] },
    Estatico { nombre: "Mesprit", especie: &[(684, 0x136, [0x03, 0x00, 0x1E, 0x00, 0xAB, 0x00, 0xE1, 0x01]), (684, 0x1C2, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0xE1, 0x01]), (684, 0x1D3, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE1, 0x01]), (1034, 0x169, [0x11, 0x00, 0x01, 0x00, 0xAB, 0x00, 0xE1, 0x01])], nivel: &[(2, 2)], forma: &[] },
    Estatico { nombre: "Azelf", especie: &[(950, 0xA1, [0x03, 0x00, 0x1E, 0x00, 0xAB, 0x00, 0xE2, 0x01]), (950, 0x10A, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0xE2, 0x01]), (950, 0x11B, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE2, 0x01]), (1034, 0x1BE, [0x11, 0x00, 0x01, 0x00, 0xAB, 0x00, 0xE2, 0x01])], nivel: &[(2, 2)], forma: &[] },
    Estatico { nombre: "Regirock", especie: &[(1222, 0x134, [0x00, 0x00, 0x65, 0x00, 0xAB, 0x00, 0x79, 0x01]), (1222, 0x145, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0x79, 0x01]), (1018, 0x32, [0x7A, 0x01, 0x20, 0x80, 0x14, 0x01, 0x79, 0x01])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Regice", especie: &[(1224, 0x134, [0x00, 0x00, 0x65, 0x00, 0xAB, 0x00, 0x7A, 0x01]), (1224, 0x145, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0x7A, 0x01]), (1018, 0x2C, [0xA6, 0x00, 0x47, 0x05, 0x14, 0x01, 0x7A, 0x01])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Registeel", especie: &[(1226, 0x134, [0x00, 0x00, 0x65, 0x00, 0xAB, 0x00, 0x7B, 0x01]), (1226, 0x145, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0x7B, 0x01]), (1018, 0x38, [0x79, 0x01, 0x21, 0x80, 0x14, 0x01, 0x7B, 0x01])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Regigigas", especie: &[(1018, 0x97, [0x4B, 0x00, 0x36, 0x00, 0xAB, 0x00, 0xE6, 0x01]), (1018, 0xA8, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE6, 0x01])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Cresselia", especie: &[(526, 0x48D, [0x03, 0x00, 0x1E, 0x00, 0xAB, 0x00, 0xE8, 0x01]), (526, 0x512, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0xE8, 0x01]), (526, 0x523, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE8, 0x01])], nivel: &[(2, 2)], forma: &[] },
    Estatico { nombre: "Heatran", especie: &[(1068, 0x193, [0x74, 0x40, 0x02, 0x00, 0xAB, 0x00, 0xE5, 0x01]), (1068, 0x1D6, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0xE5, 0x01]), (1068, 0x1E7, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE5, 0x01]), (1080, 0x193, [0x74, 0x40, 0x02, 0x00, 0xAB, 0x00, 0xE5, 0x01]), (1080, 0x1D6, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0xE5, 0x01]), (1080, 0x1E7, [0x4B, 0x00, 0x39, 0x00, 0x74, 0x01, 0xE5, 0x01])], nivel: &[(2, 2), (5, 2)], forma: &[] },
    Estatico { nombre: "Mandibuzz", especie: &[(652, 0x5C6, [0xA6, 0x00, 0x47, 0x05, 0xAB, 0x00, 0x76, 0x02]), (652, 0x5E9, [0x24, 0x80, 0x08, 0x00, 0x74, 0x01, 0x76, 0x02])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Braviary", especie: &[(1102, 0x592, [0xA6, 0x00, 0x47, 0x05, 0xAB, 0x00, 0x74, 0x02]), (1102, 0x5B5, [0x24, 0x80, 0x08, 0x00, 0x74, 0x01, 0x74, 0x02])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Volcarona", especie: &[(364, 0xE, [0xA6, 0x00, 0x47, 0x05, 0xAB, 0x00, 0x7D, 0x02]), (364, 0x32, [0x0E, 0x00, 0x00, 0x00, 0x74, 0x01, 0x7D, 0x02]), (364, 0x40, [0x08, 0x00, 0x00, 0x00, 0x74, 0x01, 0x7D, 0x02])], nivel: &[(1, 2), (2, 2)], forma: &[] },
    Estatico { nombre: "Crustle", especie: &[(1030, 0x290, [0x21, 0x80, 0x00, 0x00, 0xAB, 0x00, 0x2E, 0x02]), (1030, 0x2A1, [0x4B, 0x00, 0x3F, 0x00, 0x74, 0x01, 0x2E, 0x02])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Jellicent", especie: &[(480, 0xE1, [0x3D, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x51, 0x02]), (480, 0x10A, [0x25, 0x80, 0x20, 0x00, 0x74, 0x01, 0x51, 0x02]), (480, 0x131, [0x37, 0x00, 0x00, 0x00, 0xAB, 0x00, 0x51, 0x02]), (480, 0x15A, [0x26, 0x80, 0x40, 0x00, 0x74, 0x01, 0x51, 0x02])], nivel: &[(1, 2), (3, 2)], forma: &[] },
    Estatico { nombre: "Shiny Haxorus", especie: &[(1168, 0x2C, [0x47, 0x05, 0x74, 0x00, 0xAB, 0x00, 0x64, 0x02]), (1168, 0x4F, [0x20, 0x80, 0x80, 0x00, 0x97, 0x02, 0x64, 0x02])], nivel: &[(1, 2)], forma: &[] },
    Estatico { nombre: "Eevee", especie: &[(988, 0x382, [0x3F, 0x00, 0x0E, 0x01, 0x10, 0x80, 0x85, 0x00])], nivel: &[(0, 4)], forma: &[] },
    Estatico { nombre: "Deerling", especie: &[(664, 0x3B5, [0x00, 0x00, 0x0E, 0x01, 0x10, 0x80, 0x49, 0x02]), (664, 0x3E2, [0x00, 0x00, 0x0E, 0x01, 0x10, 0x80, 0x49, 0x02]), (664, 0x40F, [0x00, 0x00, 0x0E, 0x01, 0x10, 0x80, 0x49, 0x02]), (664, 0x43C, [0x00, 0x00, 0x0E, 0x01, 0x10, 0x80, 0x49, 0x02])], nivel: &[(0, 4), (1, 4), (2, 4), (3, 4)], forma: &[(0, 2), (1, 2), (2, 2), (3, 2)] },
    Estatico { nombre: "Shiny Gible", especie: &[(880, 0xAB4, [0x00, 0x00, 0x0E, 0x01, 0x29, 0x80, 0xBB, 0x01]), (880, 0xAC7, [0x00, 0x04, 0x00, 0x57, 0x00, 0x01, 0xBB, 0x01])], nivel: &[(0, 4)], forma: &[] },
    Estatico { nombre: "Shiny Dratini", especie: &[(880, 0xAD3, [0x00, 0x00, 0x0E, 0x01, 0x29, 0x80, 0x93, 0x00]), (880, 0xAE6, [0x00, 0x04, 0x00, 0x57, 0x00, 0x01, 0x93, 0x00])], nivel: &[(0, 4)], forma: &[] },
    Estatico { nombre: "Happiny (egg)", especie: &[(54, 0xDD, [0x00, 0x00, 0x0F, 0x01, 0x10, 0x80, 0xB8, 0x01])], nivel: &[], forma: &[] },
    Estatico { nombre: "Magikarp", especie: &[(526, 0x27E, [0x41, 0x00, 0x0C, 0x01, 0x10, 0x80, 0x81, 0x00])], nivel: &[(0, 4)], forma: &[] },
    Estatico { nombre: "Cranidos", especie: &[(1253, 0x5E0, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x98, 0x01])], nivel: &[(0, -522)], forma: &[] },
    Estatico { nombre: "Shieldon", especie: &[(1253, 0x5FF, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x9A, 0x01])], nivel: &[(0, -553)], forma: &[] },
    Estatico { nombre: "Omanyte", especie: &[(1253, 0x61E, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x8A, 0x00])], nivel: &[(0, -584)], forma: &[] },
    Estatico { nombre: "Kabuto", especie: &[(1253, 0x63D, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x8C, 0x00])], nivel: &[(0, -615)], forma: &[] },
    Estatico { nombre: "Aerodactyl", especie: &[(1253, 0x65C, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x8E, 0x00])], nivel: &[(0, -646)], forma: &[] },
    Estatico { nombre: "Anorith", especie: &[(1253, 0x67B, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x5B, 0x01])], nivel: &[(0, -677)], forma: &[] },
    Estatico { nombre: "Lileep", especie: &[(1253, 0x69A, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x59, 0x01])], nivel: &[(0, -708)], forma: &[] },
    Estatico { nombre: "Tirtouga", especie: &[(1253, 0x6B9, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x34, 0x02])], nivel: &[(0, -739)], forma: &[] },
    Estatico { nombre: "Archen", especie: &[(1253, 0x6D8, [0x00, 0x00, 0x28, 0x00, 0x23, 0x80, 0x36, 0x02])], nivel: &[(0, -770)], forma: &[] },
    Estatico { nombre: "Zorua", especie: &[(208, 0x5A6, [0x01, 0x00, 0xEA, 0x02, 0x10, 0x80, 0x3A, 0x02])], nivel: &[(0, 2)], forma: &[] },
    Estatico { nombre: "Foongus", especie: &[(1273, 0x45, [0x20, 0x80, 0x05, 0x00, 0x74, 0x01, 0x4E, 0x02])], nivel: &[], forma: &[] },
    Estatico { nombre: "Amoonguss", especie: &[(1273, 0xC7, [0x21, 0x80, 0x05, 0x00, 0x74, 0x01, 0x4F, 0x02])], nivel: &[], forma: &[] },
];

const INICIALES: &[Estatico] = &[
    Estatico { nombre: "Inicial 1", especie: &[(854, 0x58B, [0x03, 0x00, 0x28, 0x00, 0x25, 0x80, 0xEF, 0x01]), (854, 0x590, [0x80, 0xEF, 0x01, 0x57, 0x00, 0x01, 0xEF, 0x01]), (854, 0x595, [0x01, 0xEF, 0x01, 0x57, 0x00, 0x02, 0xEF, 0x01])], nivel: &[], forma: &[] },
    Estatico { nombre: "Inicial 2", especie: &[(854, 0x5C0, [0x01, 0x00, 0x28, 0x00, 0x25, 0x80, 0xF2, 0x01]), (854, 0x5C5, [0x80, 0xF2, 0x01, 0x57, 0x00, 0x01, 0xF2, 0x01]), (854, 0x5CA, [0x01, 0xF2, 0x01, 0x57, 0x00, 0x02, 0xF2, 0x01])], nivel: &[], forma: &[] },
    Estatico { nombre: "Inicial 3", especie: &[(854, 0x5E2, [0x02, 0x00, 0x28, 0x00, 0x25, 0x80, 0xF5, 0x01]), (854, 0x5E7, [0x80, 0xF5, 0x01, 0x57, 0x00, 0x01, 0xF5, 0x01]), (854, 0x5EC, [0x01, 0xF5, 0x01, 0x57, 0x00, 0x02, 0xF5, 0x01])], nivel: &[], forma: &[] },
];

/// Posiciones reales de una entrada en esta ROM: (archivo, posición) de cada
/// especie encontrada, y de nivel y forma.
#[allow(clippy::type_complexity)]
fn localizar(sc: &Narc, e: &Estatico) -> (Vec<Option<(usize, usize)>>, Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let especies: Vec<Option<(usize, usize)>> = e
        .especie
        .iter()
        .map(|&(f, o, ctx)| {
            let d = sc.archivos.get(f)?;
            if d.get(o - 6..o + 2) == Some(&ctx[..]) {
                return Some((f, o));
            }
            let mut hits = d.windows(8).enumerate().filter(|(_, w)| *w == ctx).map(|(i, _)| i + 6);
            let h = hits.next()?;
            if hits.next().is_some() { None } else { Some((f, h)) }
        })
        .collect();
    let rel = |l: &[(usize, isize)]| -> Vec<(usize, usize)> {
        l.iter()
            .filter_map(|&(k, delta)| {
                let (f, o) = especies.get(k).copied().flatten()?;
                let p = (o as isize + delta) as usize;
                (p + 2 <= sc.archivos[f].len()).then_some((f, p))
            })
            .collect()
    };
    let nivel = rel(e.nivel);
    let forma = rel(e.forma);
    (especies, nivel, forma)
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
    let info = leer_info(nds, nacional)?;
    log += &format!("OryzaLab Randomizer\n{}: {}\n{}: {semilla}\n\n", tx("Juego", "Game"), info.nombre(), tx("Semilla", "Seed"));

    // --- Movimientos nuevos (experimental): antes de repartir movimientos,
    // para que entren en el reparto como cualquier otro ---
    let mut movs_anadidos: Vec<(u16, String)> = Vec::new();
    if op.movs_nuevos_activo && d.juego == Juego::Boundless && !op.movs_nuevos.is_empty() {
        let (_, espanol) = detectar(nds)?;
        let (hechos, cambio) = crate::movs_nuevos::aplicar(&mut *nds, &mut d.movs, &mut d.txt, &mut d.movs_n, &op.movs_nuevos, espanol)?;
        if cambio {
            d.txt_cambiado = true;
        }
        movs_anadidos = op.movs_nuevos.iter().copied().filter(|&m| hechos.iter().any(|h| d.movs_n.get(m as usize) == Some(h))).map(|m| (m, d.movs_n[m as usize].clone())).collect();
    }

    let n_pers = d.personal.archivos.len();
    let n_especies = num_especies(&d);
    let juego_d = d.juego;
    let dex = move |i: usize| -> u16 {
        match juego_d {
            Juego::Negro2 => i as u16,
            Juego::Boundless => nacional.get(i).copied().unwrap_or(0),
        }
    };

    // Evoluciones: quién evoluciona y en qué
    let (hijos, padre) = evoluciones(&d, n_especies);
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
            Juego::Negro2 => 164.min(d.habilidades_n.len().saturating_sub(1)),
            Juego::Boundless => d.habilidades_n.len().saturating_sub(1),
        } as u16;
        // Boundless tiene huecos sin habilidad («--»): salen en blanco en el juego
        let con_nombre: Vec<u16> = (1..=max_hab)
            .filter(|&h| {
                let n = d.habilidades_n[h as usize].trim();
                !n.is_empty() && !n.starts_with('-') && !(op.sin_superguarda && h == SUPERGUARDA)
            })
            .collect();
        if con_nombre.is_empty() {
            return Err(tx("No se pudo leer la lista de habilidades de la ROM.", "Couldn't read the ROM's ability list.").into());
        }
        let elegir_hab = |az: &mut Azar| loop {
            let h = 1 + az.hasta(max_hab as usize) as u16;
            if op.sin_superguarda && h == SUPERGUARDA {
                continue;
            }
            if con_nombre.contains(&h) {
                break h;
            }
            // Un hueco se cambia con un sorteo aparte, sin gastar números del
            // principal: así la misma semilla sigue dando el resto de la ROM igual
            let mut aparte = Azar(az.0 ^ 0x4841_4249_4C49_4441);
            break con_nombre[aparte.hasta(con_nombre.len())];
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
    // Categoría de cada movimiento (1 físico, 2 especial) y la que le conviene a
    // una especie según su Ataque y Ataque Especial (0 = ninguna)
    let cat_mov: Vec<u8> = (0..n_movs).map(|m| d.movs.archivos[m].get(2).copied().unwrap_or(0)).collect();
    let dana = |m: u16| movs_info.get(m as usize).map(|x| x.1 > 0).unwrap_or(false);
    let prob_cat = op.prob_categoria.min(100) as f64 / 100.0;
    // Elige al azar entre `cand`; si sale un ataque de daño de la otra
    // categoría, con `prob_cat` se cambia por uno de la que le conviene
    let elegir_mov = |az: &mut Azar, cand: &[u16], pref: u8| -> Option<u16> {
        let m = *az.de(cand)?;
        if pref != 0 && prob_cat > 0.0 && dana(m) && cat_mov[m as usize] != pref && az.prob(prob_cat) {
            let otros: Vec<u16> = cand.iter().copied().filter(|&x| dana(x) && cat_mov[x as usize] == pref).collect();
            if let Some(&x) = az.de(&otros) {
                return Some(x);
            }
        }
        Some(m)
    };

    // Escalado: nivel hasta el que se limita la potencia
    let esc = &op.escalado;
    let hay_liga = true;
    let hay_limite = esc.activo && esc.potencia.iter().any(|&p| p < POTENCIA_LIBRE);
    // Límite de potencia para un movimiento aprendido a cierto nivel
    let limite = |nivel: u16| -> u8 { if hay_limite { esc.potencia[tramo(nivel, &info.ases_lideres, hay_liga)] } else { POTENCIA_LIBRE } };

    // --- Movimientos que aprende cada especie (a/0/1/8) ---
    let mut cambiados_potencia = 0usize;
    let mut cambiados_dano = 0usize;
    let mut cambiados_stab = 0usize;
    for i in 1..d.aprende.archivos.len().min(n_pers) {
        if i > n_especies && op.aprendizaje == ModoMovs::SinCambios && !hay_limite && op.movs_dano_min == 0 && op.movs_stab_min == 0 {
            continue;
        }
        let tipos_esp = d.personal.archivos.get(i).filter(|p| p.len() >= 8).map(|p| [p[6], p[7]]).unwrap_or([0, 0]);
        let pref = d.personal.archivos.get(i).map(|p| categoria_pref(p)).unwrap_or(0);
        let a = &mut d.aprende.archivos[i];
        let mut k = 0;
        // Movimientos ya aprendidos (sin repetir, en orden)
        let mut conocidos: Vec<u16> = Vec::new();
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
                if let Some(m) = elegir_mov(&mut az, &cand, pref) {
                    nuevo = m;
                }
            }
            // Potencia limitada según el tramo (medallas) del nivel
            let pot = movs_info.get(nuevo as usize).map(|x| x.1).unwrap_or(0);
            let lim = limite(nivel);
            if lim < POTENCIA_LIBRE && (pot > lim || roto(nuevo)) {
                // De su tipo solo con la misma probabilidad de STAB que el reparto
                let stab = az.prob(op.prob_stab.min(100) as f64 / 100.0);
                let base: Vec<u16> = validos
                    .iter()
                    .copied()
                    .filter(|&m| {
                        let (t, p) = movs_info[m as usize];
                        p > 1 && p <= lim && !roto(m) && (!stab || tipos_esp.contains(&t))
                    })
                    .collect();
                let cand = if base.is_empty() {
                    validos.iter().copied().filter(|&m| {
                        let p = movs_info[m as usize].1;
                        p > 1 && p <= lim && !roto(m)
                    }).collect()
                } else {
                    base
                };
                if let Some(m) = elegir_mov(&mut az, &cand, pref) {
                    nuevo = m;
                    cambiados_potencia += 1;
                }
            }
            // Ataques que hacen daño garantizados entre los 4 últimos aprendidos
            if op.movs_dano_min > 0 && !conocidos.contains(&nuevo) {
                let previos: Vec<u16> = conocidos[conocidos.len().saturating_sub(3)..].to_vec();
                let ventana = previos.len() + 1;
                let hay = previos.iter().filter(|&&m| dana(m)).count() + dana(nuevo) as usize;
                if hay < (op.movs_dano_min as usize).min(ventana) && !dana(nuevo) {
                    let lim = limite(nivel);
                    let ok = |m: u16| {
                        let p = movs_info[m as usize].1;
                        p > 1 && p <= lim && !roto(m) && !previos.contains(&m)
                    };
                    let stab = az.prob(op.prob_stab.min(100) as f64 / 100.0);
                    let base: Vec<u16> = validos.iter().copied().filter(|&m| ok(m) && (!stab || tipos_esp.contains(&movs_info[m as usize].0))).collect();
                    let cand: Vec<u16> = if base.is_empty() { validos.iter().copied().filter(|&m| ok(m)).collect() } else { base };
                    if let Some(m) = elegir_mov(&mut az, &cand, pref) {
                        nuevo = m;
                        cambiados_dano += 1;
                    }
                }
            }
            // Ataques de su tipo garantizados entre los 4 últimos aprendidos
            if op.movs_stab_min > 0 && !conocidos.contains(&nuevo) {
                let es_stab = |m: u16| dana(m) && tipos_esp.contains(&movs_info[m as usize].0);
                let previos: Vec<u16> = conocidos[conocidos.len().saturating_sub(3)..].to_vec();
                let ventana = previos.len() + 1;
                let hay = previos.iter().filter(|&&m| es_stab(m)).count() + es_stab(nuevo) as usize;
                if hay < (op.movs_stab_min as usize).min(ventana) && !es_stab(nuevo) {
                    let lim = limite(nivel);
                    let cand: Vec<u16> = validos
                        .iter()
                        .copied()
                        .filter(|&m| {
                            let (t, p) = movs_info[m as usize];
                            p > 1 && p <= lim && !roto(m) && !previos.contains(&m) && tipos_esp.contains(&t)
                        })
                        .collect();
                    if let Some(m) = elegir_mov(&mut az, &cand, pref) {
                        nuevo = m;
                        cambiados_stab += 1;
                    }
                }
            }
            if !conocidos.contains(&nuevo) {
                conocidos.push(nuevo);
            }
            put16(a, k, nuevo);
            k += 4;
        }
    }

    // --- MT (tabla en el ARM9) ---
    let mut log_mt = String::new();
    let mut arm9: Option<Vec<u8>> = None;
    let mut mt_movs: Vec<u16> = Vec::new(); // MT01-95 (sin las MO)
    let mut mo_movs: Vec<u16> = Vec::new();
    let mut pos_mt = None;
    let mut extra: Vec<MtExtra> = Vec::new(); // MT96 en adelante
    let mut bolsa = Narc::leer(nds.archivo("a/0/2/5")?)?;
    let tml1 = bolsa.archivos.iter().position(|f| {
        f.starts_with(TML1) && f.len() >= 8 && u16le(f, 4) as usize >= n_pers && f.len() >= 8 + FILAS_TML1 * u16le(f, 6) as usize
    });
    if op.mt_movs || op.mt_compat != ModoMt::SinCambios || op.tutor_movs || op.tutor_compat != ModoMt::SinCambios {
        let a9 = nds.arm9()?;
        if let Some(p) = a9.windows(4).position(|w| w == [0x87, 0x03, 0x88, 0x03]).map(|p| p + 4) {
            if p + MT_TOTAL * 2 <= a9.len() {
                for k in 0..MT_TOTAL {
                    let m = u16le(&a9, p + k * 2);
                    if (92..98).contains(&k) {
                        mo_movs.push(m);
                    } else {
                        mt_movs.push(m);
                    }
                }
                pos_mt = Some(p);
                if tml1.is_some() {
                    extra = mts_extra(&a9, n_movs);
                    mt_movs.extend(extra.iter().map(|e| u16le(&a9, e.pos)));
                }
            }
        }
        arm9 = Some(a9);
    }
    // Movimientos aleatorios para una lista (MT o tutores): sin repetir, sin
    // las MO y con un mínimo de movimientos de daño
    let elegir_lista = |az: &mut Azar, actuales: &[u16], fijos: &[bool], evitar: &[u16], pct: u8, sin_rotos: bool| -> Vec<u16> {
        let mut usados: Vec<u16> = evitar.to_vec();
        usados.extend(actuales.iter().zip(fijos).filter(|(_, &f)| f).map(|(&m, _)| m));
        let libres = actuales.iter().zip(fijos).filter(|(_, &f)| !f).count();
        let min_dano = (libres * pct.min(100) as usize).div_ceil(100);
        let mut dano = 0usize;
        let mut r = Vec::with_capacity(actuales.len());
        let mut quedan = libres;
        for (k, &m) in actuales.iter().enumerate() {
            if fijos[k] {
                r.push(m);
                continue;
            }
            let forzar = min_dano.saturating_sub(dano) >= quedan;
            let cand: Vec<u16> = validos
                .iter()
                .copied()
                .filter(|&x| !(sin_rotos && MOVS_ROTOS.contains(&x)) && !usados.contains(&x) && (!forzar || movs_info[x as usize].1 > 1))
                .collect();
            let x = az.de(&cand).copied().unwrap_or(m);
            if movs_info.get(x as usize).is_some_and(|i| i.1 > 1) {
                dano += 1;
            }
            usados.push(x);
            r.push(x);
            quedan -= 1;
        }
        r
    };
    let mut mt_cambiadas = false;
    if op.mt_movs && !mt_movs.is_empty() {
        let fijos: Vec<bool> = mt_movs.iter().map(|m| op.mt_mantener_campo && MOVS_CAMPO.contains(m)).collect();
        let nuevos = elegir_lista(&mut az, &mt_movs, &fijos, &mo_movs, op.mt_pct_dano, op.mt_sin_rotos);
        mt_cambiadas = nuevos != mt_movs;
        mt_movs = nuevos;
    }
    // Probabilidad de que una especie aprenda un movimiento por MT o tutor
    let compat = |az: &mut Azar, modo: ModoMt, tipos: [u8; 2], pref: u8, mov: u16| -> Option<bool> {
        let base = match modo {
            ModoMt::SinCambios => return None,
            ModoMt::Total => return Some(true),
            ModoMt::Aleatoria => 0.5,
            ModoMt::PorTipo => {
                let t = movs_info.get(mov as usize).map(|i| i.0).unwrap_or(0);
                if tipos.contains(&t) { 0.9 } else if t == 0 { 0.5 } else { 0.25 }
            }
        };
        // Un poco más fácil si es un ataque de la categoría que le conviene, y un
        // poco menos si es de la otra
        let pr = if pref != 0 && dana(mov) {
            if cat_mov.get(mov as usize) == Some(&pref) { base + (1.0 - base) * prob_cat } else { base * (1.0 - prob_cat) }
        } else {
            base
        };
        Some(az.prob(pr))
    };
    // Orden para seguir las evoluciones: preevoluciones antes; luego las formas
    let mut orden_compat: Vec<usize> = orden.clone();
    orden_compat.extend(n_especies + 1..n_pers);
    // Aplica compatibilidad a una lista de movimientos; `bit` da (byte, bit)
    // de cada movimiento en los datos de la especie
    #[allow(clippy::too_many_arguments)]
    fn aplicar_compat(
        d: &mut Datos5,
        az: &mut Azar,
        orden: &[usize],
        padre: &[Option<u16>],
        movs: &[u16],
        bit: &dyn Fn(usize) -> Option<(usize, u8)>,
        modo: ModoMt,
        sanidad: bool,
        evos: bool,
        compat: &dyn Fn(&mut Azar, ModoMt, [u8; 2], u8, u16) -> Option<bool>,
    ) {
        for &i in orden {
            let Some(p) = d.personal.archivos.get(i) else { continue };
            // El archivo 709 no es una especie: reúne los datos de todas
            if !(TAM_PERSONAL..=TAM_AMPLIADO).contains(&p.len()) || ebs(p) == 0 {
                continue;
            }
            let tipos = [p[6], p[7]];
            let pref = categoria_pref(p);
            // Lo que aprende por nivel
            let mut por_nivel: Vec<u16> = Vec::new();
            if let Some(a) = d.aprende.archivos.get(i) {
                let mut k = 0;
                while k + 4 <= a.len() && u16le(a, k) != 0xFFFF {
                    por_nivel.push(u16le(a, k));
                    k += 4;
                }
            }
            let pa = padre.get(i).copied().flatten().map(|x| x as usize);
            for (k, &m) in movs.iter().enumerate() {
                let Some((o, b)) = bit(k) else { continue };
                let mut v = compat(az, modo, tipos, pref, m);
                if evos && modo != ModoMt::SinCambios {
                    if let Some(pp) = pa.and_then(|x| d.personal.archivos.get(x)).filter(|x| x.len() > o) {
                        v = Some(pp[o] & (1 << b) != 0 || v.unwrap_or(false) && az.prob(0.3));
                    }
                }
                if sanidad && por_nivel.contains(&m) {
                    v = Some(true);
                }
                if let Some(v) = v {
                    let p = &mut d.personal.archivos[i];
                    if v { p[o] |= 1 << b } else { p[o] &= !(1 << b) }
                }
            }
        }
    }
    if !mt_movs.is_empty() && (op.mt_compat != ModoMt::SinCambios || (op.mt_compat_sanidad && mt_cambiadas) || op.mo_total) {
        // bit k para MT01-92; las MT93-95 van detrás de las 6 MO; las demás, en
        // «TML1» (se pasan aquí al final de los datos de cada especie)
        if let Some(t) = tml1 {
            let t = &bolsa.archivos[t];
            let ancho = u16le(t, 6) as usize;
            for (i, p) in d.personal.archivos.iter_mut().enumerate().take(n_pers).filter(|(_, p)| p.len() == TAM_PERSONAL) {
                p.resize(TAM_AMPLIADO, 0);
                for fila in 0..FILAS_TML1 {
                    p[TAM_PERSONAL + fila / 8] |= (t[8 + fila * ancho + i / 8] >> (i % 8) & 1) << (fila % 8);
                }
            }
        }
        let bit_mt = |k: usize| -> Option<(usize, u8)> {
            if k >= 95 {
                let f = extra.get(k - 95)?.fila;
                return Some((TAM_PERSONAL + f / 8, (f % 8) as u8));
            }
            let b = if k < 92 { k } else { k + 6 };
            Some((0x28 + b / 8, (b % 8) as u8))
        };
        aplicar_compat(&mut d, &mut az, &orden_compat, &padre, &mt_movs, &bit_mt, op.mt_compat, op.mt_compat_sanidad, op.mt_compat_evos, &compat);
        if op.mo_total || op.mt_compat == ModoMt::Total {
            for i in 1..n_pers {
                let p = &mut d.personal.archivos[i];
                if (TAM_PERSONAL..=TAM_AMPLIADO).contains(&p.len()) && ebs(p) > 0 {
                    for b in 92..98 {
                        p[0x28 + b / 8] |= 1 << (b % 8);
                    }
                    // MO07: la última fila de «TML1»
                    if p.len() == TAM_AMPLIADO {
                        p[TAM_PERSONAL + (FILAS_TML1 - 1) / 8] |= 1 << ((FILAS_TML1 - 1) % 8);
                    }
                }
            }
        }
        if let Some(t) = tml1 {
            let t = &mut bolsa.archivos[t];
            let ancho = u16le(t, 6) as usize;
            for (i, p) in d.personal.archivos.iter_mut().enumerate().take(n_pers).filter(|(_, p)| p.len() == TAM_AMPLIADO) {
                for fila in 0..FILAS_TML1 {
                    let b = &mut t[8 + fila * ancho + i / 8];
                    *b = *b & !(1 << (i % 8)) | (p[TAM_PERSONAL + fila / 8] >> (fila % 8) & 1) << (i % 8);
                }
                p.truncate(TAM_PERSONAL);
            }
            nds.reemplazar("a/0/2/5", &bolsa.escribir())?;
        }
    }
    if mt_cambiadas {
        if let (Some(a9), Some(p)) = (arm9.as_mut(), pos_mt) {
            let mut k2 = 0;
            for k in 0..MT_TOTAL {
                if (92..98).contains(&k) {
                    continue;
                }
                put16(a9, p + k * 2, mt_movs[k2]);
                k2 += 1;
            }
            for (e, &m) in extra.iter().zip(&mt_movs[k2..]) {
                put16(a9, e.pos, m);
            }
        }
        // Descripción de cada MT = descripción de su movimiento nueva
        if let (Some(desc_obj), Some(desc_mov)) = (
            d.txt.archivos.get(63).and_then(|f| crate::rom::textos_crudos(f)),
            d.txt.archivos.get(402).and_then(|f| crate::rom::textos_crudos(f)),
        ) {
            let mut desc = desc_obj;
            for (k, &m) in mt_movs.iter().enumerate() {
                let obj = match k {
                    0..=91 => 328 + k,
                    92..=94 => 618 + k - 92,
                    _ => extra[k - 95].objeto as usize,
                };
                if let (Some(dm), true) = (desc_mov.get(m as usize), obj < desc.len()) {
                    desc[obj] = dm.clone();
                }
            }
            let nuevo = crate::rom::escribir_textos(&d.txt.archivos[63], &desc);
            d.txt.archivos[63] = nuevo;
            d.txt_cambiado = true;
        }
        // Menú de la tienda que vende MT con su movimiento: «TM68 Giga Impact  20,000»
        if let Some(mut historia) = nds.archivo("a/0/0/3").ok().and_then(|x| Narc::leer(x).ok()) {
            if let Some(mut menu) = historia.archivos.get(TEXTO_MENU_MT).and_then(|f| crate::rom::textos_crudos(f)) {
                let mut n = 0;
                for c in menu.iter_mut() {
                    n += nombre_mt_menu(c, &mt_movs, &d.movs_n) as usize;
                }
                if n > 0 {
                    historia.archivos[TEXTO_MENU_MT] = crate::rom::escribir_textos(&historia.archivos[TEXTO_MENU_MT], &menu);
                    nds.reemplazar("a/0/0/3", &historia.escribir())?;
                }
            }
        }
        for (k, &m) in mt_movs.iter().enumerate() {
            log_mt += &format!("  {} {:02}: {}\n", tx("MT", "TM"), k + 1, d.movs_n.get(m as usize).map(|s| s.as_str()).unwrap_or("?"));
        }
    }

    // --- Tutores (overlay 36) ---
    let mut log_tutor = String::new();
    if op.tutor_movs || op.tutor_compat != ModoMt::SinCambios {
        if let Ok(mut ovl) = nds.overlay(36) {
            if let Some(base) = buscar_tutores(&ovl, n_movs) {
                let actuales: Vec<u16> = (0..TUTORES).map(|k| u16le(&ovl, base + k * 12)).collect();
                let mut nuevos = actuales.clone();
                if op.tutor_movs {
                    let fijos: Vec<bool> = actuales.iter().map(|m| op.tutor_mantener_campo && MOVS_CAMPO.contains(m)).collect();
                    let mut evitar = mt_movs.clone();
                    evitar.extend(&mo_movs);
                    nuevos = elegir_lista(&mut az, &actuales, &fijos, &evitar, op.tutor_pct_dano, op.tutor_sin_rotos);
                    for (k, &m) in nuevos.iter().enumerate() {
                        put16(&mut ovl, base + k * 12, m);
                        log_tutor += &format!("  {} {:02}: {}\n", tx("Tutor", "Tutor"), k + 1, d.movs_n.get(m as usize).map(|s| s.as_str()).unwrap_or("?"));
                    }
                    if nuevos != actuales {
                        nds.escribir_overlay(36, &ovl)?;
                    }
                }
                if op.tutor_compat != ModoMt::SinCambios || (op.tutor_compat_sanidad && nuevos != actuales) {
                    aplicar_compat(&mut d, &mut az, &orden_compat, &padre, &nuevos, &bit_tutor, op.tutor_compat, op.tutor_compat_sanidad, op.tutor_compat_evos, &compat);
                }
            } else {
                log_tutor += tx("  (No se encontró la tabla de tutores)\n", "  (Move tutor table not found)\n");
            }
        }
    }
    if mt_cambiadas {
        if let Some(a9) = &arm9 {
            nds.escribir_arm9(a9)?;
        }
    }

    // --- Objetos ---
    let n_obj = d.objetos_n.len().min(d.obj_datos.archivos.len());
    let bolsillo = |o: u16| -> u8 { d.obj_datos.archivos.get(o as usize).filter(|x| x.len() >= 10).map(|x| ((u16le(x, 8) >> 7) & 0xF) as u8).unwrap_or(9) };
    let precio = |o: u16| -> u16 { d.obj_datos.archivos.get(o as usize).filter(|x| x.len() >= 2).map(|x| u16le(x, 0)).unwrap_or(0) };
    let es_megapiedra = |o: u16| d.juego == Juego::Boundless && (639..=717).contains(&o);
    let malo = |o: u16| (72..=75).contains(&o) || (95..=98).contains(&o) || (137..=148).contains(&o) || (159..=183).contains(&o) || o == 575;
    let reparto: Vec<u16> = (1..n_obj as u16)
        .filter(|&o| {
            let n = &d.objetos_n[o as usize];
            matches!(bolsillo(o), 0 | 1 | 3) && precio(o) > 0 && !n.is_empty() && !n.starts_with('?') && !es_megapiedra(o) && !(op.obj_sin_malos && malo(o))
        })
        .collect();
    let mut log_obj = String::new();
    if op.objetos_suelo != Modo3::SinCambios || op.obj_mezclar_mt {
        // Huecos: (archivo, posición del objeto) de los objetos visibles y ocultos
        let mut huecos: Vec<(usize, usize)> = Vec::new();
        for (f, (cmd, var)) in [(1240usize, (0x28u16, 0x800Cu16)), (1241, (0x2A, 0x8000))] {
            let Some(sc) = d.scripts.archivos.get(f) else { continue };
            let mut off = 0;
            while off + 4 <= sc.len() {
                if u16le(sc, off) == 0xFD13 {
                    break;
                }
                let rel = i32::from_le_bytes([sc[off], sc[off + 1], sc[off + 2], sc[off + 3]]) as isize + off as isize + 4;
                off += 4;
                if rel < 0 || rel as usize + 8 > sc.len() {
                    break;
                }
                let r = rel as usize;
                if u16le(sc, r + 2) == cmd && u16le(sc, r + 4) == var {
                    huecos.push((f, r + 6));
                }
            }
        }
        let actual = |h: &(usize, usize), d: &Datos5| u16le(&d.scripts.archivos[h.0], h.1);
        let es_mt = es_obj_mt;
        // Se cambian los objetos normales; MT, objetos clave, megapiedras y Orbes Pase se quedan
        let normales: Vec<usize> = (0..huecos.len())
            .filter(|&k| {
                let o = actual(&huecos[k], &d);
                !es_mt(o) && !es_megapiedra(o) && o != 575 && matches!(bolsillo(o), 0 | 1 | 3) && (o as usize) < n_obj
            })
            .collect();
        let mts: Vec<usize> = (0..huecos.len()).filter(|&k| es_mt(actual(&huecos[k], &d))).collect();
        // Con megapiedras: se añaden a los objetos posibles y, al mezclar, sus
        // huecos también entran en la mezcla
        let con_megas = op.obj_megapiedras && d.juego == Juego::Boundless;
        let normales: Vec<usize> = if con_megas && op.objetos_suelo == Modo3::Mezclar {
            let mut v = normales;
            v.extend((0..huecos.len()).filter(|&k| es_megapiedra(actual(&huecos[k], &d))));
            v.sort_unstable();
            v
        } else {
            normales
        };
        let lista_megas: Vec<u16> = if con_megas {
            (639..=717u16).filter(|&o| (o as usize) < n_obj && !d.objetos_n[o as usize].is_empty() && !d.objetos_n[o as usize].starts_with('?')).collect()
        } else {
            Vec::new()
        };
        let mut nuevos: Vec<(usize, u16)> = Vec::new();
        match op.objetos_suelo {
            Modo3::Mezclar => {
                let mut v: Vec<u16> = normales.iter().map(|&k| actual(&huecos[k], &d)).collect();
                for k in (1..v.len()).rev() {
                    let j = az.hasta(k + 1);
                    v.swap(k, j);
                }
                nuevos.extend(normales.iter().copied().zip(v));
            }
            Modo3::Aleatorio => {
                // Megapiedras y MT sin repetir: ni entre ellas ni con las que ya
                // hay en el suelo (que se quedan, o solo se mezclan entre ellas)
                let presentes: std::collections::HashSet<u16> = huecos.iter().map(|h| actual(h, &d)).collect();
                let valido = |o: u16| (o as usize) < n_obj && !d.objetos_n[o as usize].is_empty() && !d.objetos_n[o as usize].starts_with('?');
                let mut megas_disp: Vec<u16> = lista_megas.iter().copied().filter(|o| !presentes.contains(o)).collect();
                let mut mts_disp: Vec<u16> = if op.obj_mts {
                    objetos_mt().filter(|&o| valido(o) && !presentes.contains(&o)).collect()
                } else {
                    Vec::new()
                };
                let (mut n_megas, mut n_mts) = (0, 0);
                for &k in &normales {
                    let o = if !megas_disp.is_empty() && az.prob(op.obj_mega_pct.min(100) as f64 / 100.0) {
                        n_megas += 1;
                        Some(megas_disp.swap_remove(az.hasta(megas_disp.len())))
                    } else if !mts_disp.is_empty() && az.prob(op.obj_mt_pct.min(100) as f64 / 100.0) {
                        n_mts += 1;
                        Some(mts_disp.swap_remove(az.hasta(mts_disp.len())))
                    } else {
                        az.de(&reparto).copied()
                    };
                    if let Some(o) = o {
                        nuevos.push((k, o));
                    }
                }
                if con_megas {
                    log_obj += &tf!("  Megapiedras nuevas en el suelo: {n_megas}
", "  New megastones on the ground: {n_megas}
");
                }
                if op.obj_mts {
                    log_obj += &tf!("  MT nuevas en el suelo: {n_mts}
", "  New TMs on the ground: {n_mts}
");
                }
            }
            Modo3::SinCambios => {}
        }
        if op.obj_mezclar_mt {
            let mut v: Vec<u16> = mts.iter().map(|&k| actual(&huecos[k], &d)).collect();
            for k in (1..v.len()).rev() {
                let j = az.hasta(k + 1);
                v.swap(k, j);
            }
            nuevos.extend(mts.iter().copied().zip(v));
        }
        for (k, o) in &nuevos {
            let (f, pos) = huecos[*k];
            put16(&mut d.scripts.archivos[f], pos, *o);
        }
        if !nuevos.is_empty() {
            d.scripts_cambiados = true;
        }
        log_obj += &tf!(
            "  {} objetos en el suelo ({} visibles u ocultos cambiados, {} MT)\n",
            "  {} field items ({} visible or hidden changed, {} TMs)\n",
            huecos.len(),
            nuevos.len(),
            mts.len()
        );
    }
    // --- Objetos que entregan los NPC ---
    if op.objetos_npc != Modo3::SinCambios {
        // Sorteo aparte: activar esta opción no cambia el resto de la ROM
        let mut aparte = Azar(az.0 ^ 0x4F42_4A5F_4E50_4331);
        let pedidos = objetos_pedidos(&d.scripts.archivos);
        let se_cambia = |o: u16| {
            (o as usize) < n_obj
                && matches!(bolsillo(o), 0 | 1 | 3)
                && precio(o) > 0
                && !es_megapiedra(o)
                && !es_obj_mt(o)
                && !NPC_INTOCABLES.contains(&o)
                && !pedidos.contains(&o)
        };
        let mut regalos: Vec<RegaloNpc> = regalos_npc(&d.scripts.archivos);
        let total = regalos.len();
        regalos.retain(|r| se_cambia(r.objeto));
        // Los lotes (5 bayas, 10 Balls...) solo se cambian por cosas baratas que se gastan
        let sueltos: Vec<u16> = reparto.iter().copied().filter(|&o| o != 575).collect();
        let lotes: Vec<u16> = sueltos.iter().copied().filter(|&o| (matches!(bolsillo(o), 1 | 3) || (1..=15).contains(&o)) && precio(o) <= 120).collect();
        let (de_lote, de_uno): (Vec<usize>, Vec<usize>) = (0..regalos.len()).partition(|&k| regalos[k].varios);
        let mut nuevos = vec![0u16; regalos.len()];
        for (cuales, posibles) in [(de_uno, &sueltos), (de_lote, &lotes)] {
            if op.objetos_npc == Modo3::Mezclar {
                let mut v: Vec<u16> = cuales.iter().map(|&k| regalos[k].objeto).collect();
                for k in (1..v.len()).rev() {
                    v.swap(k, aparte.hasta(k + 1));
                }
                for (&k, o) in cuales.iter().zip(v) {
                    nuevos[k] = o;
                }
            } else {
                for &k in &cuales {
                    nuevos[k] = aparte.de(posibles).copied().unwrap_or(regalos[k].objeto);
                }
            }
        }
        let lugares = lugares_por_script(nds, &d.txt).unwrap_or_default();
        let nom = |o: u16| d.objetos_n.get(o as usize).cloned().unwrap_or_else(|| format!("#{o}"));
        for (r, &o) in regalos.iter().zip(&nuevos) {
            for &pos in &r.posiciones {
                put16(&mut d.scripts.archivos[r.archivo], pos, o);
            }
            let lugar = lugares.get(&r.archivo).map(|x| x.as_str()).unwrap_or("?");
            log_obj += &format!("  {} {lugar}: {} -> {}\n", tx("NPC en", "NPC in"), nom(r.objeto), nom(o));
        }
        d.scripts_cambiados |= !regalos.is_empty();
        log_obj += &tf!(
            "  Objetos de NPC cambiados: {} (se quedan igual {}: objetos clave, MT, megapiedras y los que pide algún evento)\n",
            "  NPC items changed: {} (left as they were {}: key items, TMs, megastones and those some event asks for)\n",
            regalos.len(),
            total - regalos.len()
        );
    }
    if op.objetos_salvajes && !reparto.is_empty() {
        let mut cambiados = 0;
        for i in 1..=n_especies {
            if !valida(i, &d) || d.personal.archivos[i].len() < 0x12 {
                continue;
            }
            for o in [0x0C, 0x0E, 0x10] {
                if u16le(&d.personal.archivos[i], o) != 0 {
                    let x = *az.de(&reparto).unwrap();
                    put16(&mut d.personal.archivos[i], o, x);
                    cambiados += 1;
                }
            }
        }
        log_obj += &tf!("  Objetos de Pokémon salvajes cambiados: {cambiados}\n", "  Wild Pokémon held items changed: {cambiados}\n");
    }

    // --- Tiendas del segundo dependiente de los Centros Pokémon (a/2/8/2) ---
    // Cada archivo es una lista de objetos (u16). El dependiente principal
    // (0-5) y las tiendas especiales (20-26) no cambian.
    if op.tiendas || op.tiendas_mt {
        let mut tnarc = Narc::leer(nds.archivo("a/2/8/2")?)?;
        let es_mt = es_obj_mt;
        let valido = |o: u16| (o as usize) < n_obj && !d.objetos_n[o as usize].is_empty() && !d.objetos_n[o as usize].starts_with('?');
        // Sin Cartas (Boundless les quitó el nombre), Master Ball ni Caramelos Raros
        let surtido: Vec<u16> = reparto.iter().copied().filter(|&o| !(137..=148).contains(&o) && o != 1 && o != 50).collect();
        let mut mts_disp: Vec<u16> = objetos_mt().filter(|&o| valido(o)).collect();
        let mut cambiadas = 0;
        for &(f, es, en) in TIENDAS_SEGUNDAS {
            let Some(a) = tnarc.archivos.get_mut(f) else { continue };
            let n = a.len() / 2;
            if n == 0 || a.len() % 2 != 0 {
                continue;
            }
            let de_mt = (0..n).all(|k| es_mt(u16le(a, k * 2)));
            let nuevos: Vec<u16> = if de_mt {
                if !op.tiendas_mt || mts_disp.len() < n {
                    continue;
                }
                let mut v: Vec<u16> = (0..n).map(|_| mts_disp.swap_remove(az.hasta(mts_disp.len()))).collect();
                v.sort_unstable();
                v
            } else {
                if !op.tiendas || surtido.len() < n {
                    continue;
                }
                let mut disp = surtido.clone();
                let mut v: Vec<u16> = (0..n).map(|_| disp.swap_remove(az.hasta(disp.len()))).collect();
                v.sort_unstable();
                v
            };
            for (k, o) in nuevos.iter().enumerate() {
                put16(a, k * 2, *o);
            }
            let lista: Vec<String> = nuevos.iter().map(|&o| d.objetos_n.get(o as usize).cloned().unwrap_or_else(|| format!("#{o}"))).collect();
            log_obj += &format!("  {}: {}\n", tx(es, en), lista.join(", "));
            cambiadas += 1;
        }
        if cambiadas > 0 {
            nds.reemplazar("a/2/8/2", &tnarc.escribir())?;
        }
        log_obj += &tf!("  Tiendas del segundo dependiente cambiadas: {cambiadas}\n", "  Second clerk shops changed: {cambiadas}\n");
    }
    if op.mochila_entrenadores && d.juego == Juego::Boundless {
        log_obj += if mochila_entrenadores(nds)? {
            tx("  Mochila activa contra entrenadores en cualquier modo\n", "  Bag enabled in Trainer battles on any mode\n")
        } else {
            tx("  (No se pudo activar la Mochila contra entrenadores: versión de Boundless desconocida)\n", "  (Couldn't enable the Bag in Trainer battles: unknown Boundless version)\n")
        };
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
        let mut n = (trd[3] as usize).min(trp.len() / tam0);
        if n == 0 {
            continue;
        }
        trp.truncate(n * tam0);
        // Número de Pokémon elegido para este combate importante: si tiene más,
        // se quitan los primeros (el más fuerte suele ir el último)
        let objetivo = if op.entr_tam_importantes { combate_de(i).map(|k| op.entr_tam[k].clamp(1, 6) as usize) } else { None };
        if let Some(obj) = objetivo.filter(|&o| o < n) {
            trp.drain(..(n - obj) * tam0);
            n = obj;
        }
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
        // Más Pokémon si el combate importante tiene menos de los elegidos
        let mut n_final = n;
        let mut nuevas: Vec<u16> = Vec::new();
        let objetivo = objetivo.unwrap_or(n);
        if objetivo > n {
            let plantilla = trp[(n - 1) * tam..n * tam].to_vec();
            for _ in n..objetivo {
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
            n_final = objetivo;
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
        if n_final != trd[3] as usize {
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

    // --- Iniciales ---
    let mut log_ini = String::new();
    if op.iniciales != ModoIniciales::SinCambios {
        let pos: Vec<_> = INICIALES.iter().map(|e| localizar(&d.scripts, e).0).collect();
        if pos.iter().all(|p| !p.is_empty() && p.iter().all(|x| x.is_some())) {
            let nuevos: Vec<u16> = info.elegir_iniciales(op, semilla).map(|v| v.to_vec()).unwrap_or_default();
            let nuevos = if nuevos.len() == 3 { nuevos } else { (0..3).map(|k| u16le(&d.scripts.archivos[pos[k][0].unwrap().0], pos[k][0].unwrap().1)).collect() };
            let viejos: Vec<u16> = (0..3).map(|k| u16le(&d.scripts.archivos[pos[k][0].unwrap().0], pos[k][0].unwrap().1)).collect();
            for k in 0..3 {
                for &(f, o) in pos[k].iter().flatten() {
                    put16(&mut d.scripts.archivos[f], o, nuevos[k]);
                }
                log_ini += &format!("  {} -> {}\n", nombre(viejos[k]), nombre(nuevos[k]));
            }
            d.scripts_cambiados = true;
            // Que no se rompa la escena del Pokédex con otros iniciales (como UPR-ZX)
            if let Some(f) = d.scripts.archivos.get_mut(854) {
                let magia = [0x28, 0x00, 0xA1, 0x40, 0x04, 0x00];
                let hits: Vec<usize> = f.windows(6).enumerate().filter(|(_, w)| *w == magia).map(|(i, _)| i).collect();
                if hits.len() == 1 && !nds.codigo().ends_with('J') {
                    let fin = f.len();
                    f.extend_from_slice(&[0x28, 0x00, 0xA1, 0x40, 0x04, 0x00, 0xDE, 0x00, 0x00, 0x00, 0xFD, 0x01, 0x05, 0x00]);
                    let o = hits[0];
                    f[o] = 0x1E;
                    f[o + 1] = 0;
                    let rel = (fin as i32 - (o as i32 + 6)).to_le_bytes();
                    f[o + 2..o + 6].copy_from_slice(&rel);
                }
            }
            // Imágenes de la pantalla de elección
            if let (Ok(a), Ok(b)) = (nds.archivo("a/2/0/2"), nds.archivo("a/0/0/4")) {
                if let (Ok(mut ini), Ok(graf)) = (Narc::leer(a), Narc::leer(b)) {
                    let mut cambiadas = 0;
                    // En Boundless las especies nuevas (desde Froakie, 710) no siguen
                    // el número de especie: van en un segundo bloque de 20 archivos por
                    // especie, después de las formas y de una tira de paletas sueltas
                    let es_paleta = |j: usize| graf.archivos.get(j).map(|p| p.len() == 72 && p.starts_with(b"RLCN")).unwrap_or(false);
                    let segundo_bloque: Option<usize> = if d.juego == Juego::Boundless {
                        let mut j = 0;
                        let mut res = None;
                        while j < graf.archivos.len() {
                            if es_paleta(j) {
                                let ini_tira = j;
                                while es_paleta(j) {
                                    j += 1;
                                }
                                if j - ini_tira >= 8 {
                                    res = Some(j);
                                    break;
                                }
                            } else {
                                j += 1;
                            }
                        }
                        res
                    } else {
                        None
                    };
                    let base_graf = |e: usize| -> Option<usize> {
                        match segundo_bloque {
                            Some(b) if e >= 710 => Some(b + (e - 710) * 20),
                            Some(_) if e > 684 => None,
                            _ => Some(e * 20),
                        }
                    };
                    for (k, &e) in nuevos.iter().enumerate() {
                        let e = e as usize;
                        // Si no se puede leer, se queda la imagen original
                        let base = base_graf(e).filter(|&b| es_paleta(b + 18));
                        let pal = base.and_then(|b| graf.archivos.get(b + 18));
                        let pic = base.and_then(|b| graf.archivos.get(b)).and_then(|x| crate::rom::lz_descomprimir(x)).filter(|p| p.len() == ini.archivos.get(12 + k).map(|x| x.len()).unwrap_or(0));
                        if let (Some(pal), Some(pic), true) = (pal, pic, ini.archivos.len() >= 15) {
                            ini.archivos[k * 2] = pal.clone();
                            ini.archivos[12 + k] = pic;
                            cambiadas += 1;
                        } else {
                            log_ini += &tf!("  (Sin imagen nueva para {} en la pantalla de elección)
", "  (No new picture for {} on the selection screen)
", nombre(nuevos[k]));
                        }
                    }
                    if cambiadas > 0 {
                        nds.reemplazar("a/2/0/2", &ini.escribir())?;
                    }
                }
            }
            // Gritos
            if let Ok(mut ovl) = nds.overlay(316) {
                let pre = [0x08, 0x0A, 0x07, 0x00, 0x00, 0x08, 0x00, 0x00];
                if let Some(p) = ovl.windows(8).position(|w| w == pre).map(|p| p + 8) {
                    if (0..3).all(|k| viejos.contains(&u16le(&ovl, p + k * 2))) {
                        for k in 0..3 {
                            put16(&mut ovl, p + k * 2, nuevos[k]);
                        }
                        nds.escribir_overlay(316, &ovl)?;
                    }
                }
            }
            // Textos de la elección: «Pokémon de tipo Planta / Snivy»
            if let Some(story) = nds.archivo("a/0/0/3").ok().and_then(|x| Narc::leer(x).ok()) {
                let tipos_n = d.txt.archivos.get(398).map(|x| textos(x)).unwrap_or_default();
                let mut story = story;
                if let Some(mut cr) = story.archivos.get(169).and_then(|f| crate::rom::textos_crudos(f)) {
                    let mut cambiado = false;
                    for k in 0..3 {
                        let ent = 37 - k;
                        let Some(c) = cr.get_mut(ent) else { continue };
                        let tv = d.personal.archivos[viejos[k] as usize][6] as usize;
                        let tn = d.personal.archivos[nuevos[k] as usize][6] as usize;
                        let (nv, nn) = (nombre(viejos[k]), nombre(nuevos[k]));
                        // El nombre suele ir en una variable; si está escrito, también se cambia
                        cambiado |= reemplazar_crudo(c, &nv, &nn);
                        if let (Some(a), Some(b)) = (tipos_n.get(tv), tipos_n.get(tn)) {
                            cambiado |= reemplazar_crudo(c, a, b);
                        }
                    }
                    if cambiado {
                        story.archivos[169] = crate::rom::escribir_textos(&story.archivos[169], &cr);
                        nds.reemplazar("a/0/0/3", &story.escribir())?;
                    }
                }
            }
        } else {
            log_ini += tx("  (No se encontraron los iniciales en los scripts)\n", "  (Starters not found in the scripts)\n");
        }
    }

    // --- Pokémon estáticos (legendarios, regalos, fósiles...) ---
    let mut log_est = String::new();
    if op.estaticos != ModoEstaticos::SinCambios || op.est_nivel_pct != 0 {
        let mut usados: Vec<u16> = Vec::new();
        for e in ESTATICOS {
            let (esp, niv, forma) = localizar(&d.scripts, e);
            let pos: Vec<(usize, usize)> = esp.iter().flatten().copied().collect();
            // Si solo se encuentra el grito (orden 0x00AB) y no el combate o el
            // regalo, se deja como está
            let real = e.especie.iter().zip(&esp).any(|(x, p)| p.is_some() && x.2[4..6] != [0xAB, 0x00]);
            let Some(&(f0, o0)) = pos.first().filter(|_| real) else {
                log_est += &tf!("  {}: no está en esta ROM\n", "  {}: not in this ROM\n", e.nombre);
                continue;
            };
            let orig = u16le(&d.scripts.archivos[f0], o0);
            let leg = LEGENDARIOS.contains(&dex(orig as usize));
            let mut nuevo = orig;
            if op.estaticos != ModoEstaticos::SinCambios {
                for _ in 0..20 {
                    nuevo = match op.estaticos {
                        ModoEstaticos::LegPorLeg => {
                            let v: Vec<u16> = ctx.pool.iter().filter(|x| x.legendario == leg).map(|x| x.idx).collect();
                            az.de(&v).copied().unwrap_or(orig)
                        }
                        ModoEstaticos::Similar => ctx.elegir(&mut az, orig, TRAMOS - 1, true, !leg, false),
                        _ => ctx.elegir(&mut az, orig, TRAMOS - 1, false, false, false),
                    };
                    if !usados.contains(&nuevo) {
                        break;
                    }
                }
                usados.push(nuevo);
                for &(f, o) in &pos {
                    put16(&mut d.scripts.archivos[f], o, nuevo);
                }
                for &(f, o) in &forma {
                    put16(&mut d.scripts.archivos[f], o, 0);
                }
            }
            let mut nv = 0;
            for &(f, o) in &niv {
                let v = u16le(&d.scripts.archivos[f], o);
                if (1..=100).contains(&v) {
                    let n = (v as i32 * (100 + op.est_nivel_pct) / 100).clamp(1, 100) as u16;
                    put16(&mut d.scripts.archivos[f], o, n);
                    nv = n;
                }
            }
            d.scripts_cambiados = true;
            let nivel_txt = if nv > 0 { format!(" ({} {nv})", tx("nv.", "Lv.")) } else { String::new() };
            log_est += &format!("  {} -> {}{nivel_txt}\n", nombre(orig), nombre(nuevo));
        }
    }

    // --- Intercambios ---
    let mut log_inter = String::new();
    if op.intercambios != ModoIntercambios::SinCambios || op.inter_ivs || op.inter_objetos {
        if let Some(mut tr) = nds.archivo("a/1/6/3").ok().and_then(|x| Narc::leer(x).ok()) {
            let u32at = |x: &[u8], o: usize| u32::from_le_bytes([x[o], x[o + 1], x[o + 2], x[o + 3]]);
            for (k, t) in tr.archivos.iter_mut().enumerate() {
                if t.len() < 0x60 || (d.juego == Juego::Negro2 && k == 25) {
                    continue;
                }
                let dado = u32at(t, 4) as u16;
                let pedido = u32at(t, 0x5C) as u16;
                if dado == 0 || dado as usize > n_especies {
                    continue;
                }
                let mut nd = dado;
                let mut np = pedido;
                if op.intercambios != ModoIntercambios::SinCambios {
                    nd = ctx.elegir(&mut az, dado, 0, false, op.inter_sin_legendarios, false);
                    t[4..8].copy_from_slice(&(nd as u32).to_le_bytes());
                    t[8..12].copy_from_slice(&0u32.to_le_bytes());
                    if op.intercambios == ModoIntercambios::Ambos && pedido > 0 && (pedido as usize) <= n_especies {
                        np = ctx.elegir(&mut az, pedido, 0, op.inter_similar, op.inter_sin_legendarios, false);
                        t[0x5C..0x60].copy_from_slice(&(np as u32).to_le_bytes());
                    }
                }
                if op.inter_ivs {
                    for iv in 0..6 {
                        t[0x10 + iv * 4..0x14 + iv * 4].copy_from_slice(&(az.hasta(32) as u32).to_le_bytes());
                    }
                }
                if op.inter_objetos {
                    if let Some(&o) = az.de(&reparto) {
                        t[0x4C..0x50].copy_from_slice(&(o as u32).to_le_bytes());
                    }
                }
                log_inter += &tf!("  {} por {}\n", "  {} for {}\n", nombre(nd), nombre(np));
            }
            nds.reemplazar("a/1/6/3", &tr.escribir())?;
        }
    }

    d.escribir(nds)?;
    nds.finalizar();

    // Registro
    if op.movs_dano_min > 0 {
        log += &tf!(
            "Ataques de daño garantizados (al menos {} de 4): {cambiados_dano} movimientos cambiados

",
            "Guaranteed damaging moves (at least {} of 4): {cambiados_dano} moves changed

",
            op.movs_dano_min
        );
    }
    if op.movs_stab_min > 0 {
        log += &tf!(
            "Ataques de su tipo garantizados (al menos {} de 4): {cambiados_stab} movimientos cambiados\n\n",
            "Guaranteed same-type moves (at least {} of 4): {cambiados_stab} moves changed\n\n",
            op.movs_stab_min
        );
    }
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
        if hay_limite {
            let v: Vec<String> = esc.potencia.iter().map(|&p| if p >= POTENCIA_LIBRE { "-".to_string() } else { p.to_string() }).collect();
            log += &tf!(
                "Potencia máxima por tramo: {} ({cambiados_potencia} movimientos cambiados)
",
                "Max power per stage: {} ({cambiados_potencia} moves changed)
",
                v.join(", ")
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
    for (t, l) in [
        (tx("== Iniciales ==", "== Starters =="), &log_ini),
        (tx("== Pokémon estáticos ==", "== Static Pokémon =="), &log_est),
        (tx("== Intercambios ==", "== In-game trades =="), &log_inter),
    ] {
        if !l.is_empty() {
            log += &format!("\n{t}\n{l}");
        }
    }
    if !movs_anadidos.is_empty() {
        // Cuántos Pokémon aprenden cada movimiento nuevo por nivel
        let mut cuenta = vec![0usize; movs_anadidos.len()];
        for f in &d.aprende.archivos {
            let mut o = 0;
            while o + 4 <= f.len() {
                let m = u16le(f, o);
                if m == 0xFFFF {
                    break;
                }
                if let Some(k) = movs_anadidos.iter().position(|x| x.0 == m) {
                    cuenta[k] += 1;
                }
                o += 4;
            }
        }
        log += &format!("\n{}\n", tf!("== Movimientos añadidos (experimental): {} ==", "== Added moves (experimental): {} ==", movs_anadidos.len()));
        for (k, (m, n)) in movs_anadidos.iter().enumerate() {
            let mt = log_mt.lines().filter(|l| l.ends_with(&format!(": {n}"))).count() + log_tutor.lines().filter(|l| l.ends_with(&format!(": {n}"))).count();
            log += &tf!("  {m} {n}: {} por nivel, {mt} MT/tutor\n", "  {m} {n}: {} by level-up, {mt} TM/tutor\n", cuenta[k]);
        }
    }
    if !log_mt.is_empty() {
        log += &format!("\n{}\n{log_mt}", tx("== MT ==", "== TMs =="));
    }
    if !log_tutor.is_empty() {
        log += &format!("\n{}\n{log_tutor}", tx("== Tutores de movimientos ==", "== Move tutors =="));
    }
    if !log_obj.is_empty() {
        log += &format!("\n{}\n{log_obj}", tx("== Objetos ==", "== Items =="));
    }
    log += &format!("\n{}\n{log_entr}", tx("== Combates importantes ==", "== Important battles =="));
    Ok(log)
}

/// Boundless oscurece la Mochila contra entrenadores salvo en modo Fácil: el
/// botón (overlay 168) llama a una función suya que, además de la comprobación
/// de Negro 2, mira la dificultad de la partida. Se vuelve a llamar a la
/// función original de Negro 2 (ov167 0x0219DB28), que solo la bloquea en el
/// Metro Batalla y en combates por conexión. Devuelve false si el código no es
/// el esperado (no se toca nada).
fn mochila_entrenadores(nds: &mut Nds) -> Result<bool, String> {
    const OV: u32 = 168;
    const POS: usize = 0x28B6;
    const RAM_OV: u32 = 0x021D_DA60;
    const ORIGINAL: u32 = 0x0219_DB28;
    const ANTES: [u8; 6] = [0x08, 0x58, 0x00, 0x28, 0x02, 0xD0];
    const DESPUES: [u8; 6] = [0x02, 0x1C, 0x10, 0x1C, 0x08, 0xBD];
    let mut ov = nds.overlay(OV)?;
    if ov.len() < POS + 10 || ov[POS - 6..POS] != ANTES || ov[POS + 4..POS + 10] != DESPUES {
        return Ok(false);
    }
    // BL de Thumb desde la posición del botón hasta la función original
    let off = (ORIGINAL as i64 - (RAM_OV as i64 + POS as i64 + 4)) >> 1;
    let h = 0xF000u16 | ((off >> 11) as u16 & 0x7FF);
    let l = 0xF800u16 | (off as u16 & 0x7FF);
    let h0 = u16le(&ov, POS);
    let l0 = u16le(&ov, POS + 2);
    if h0 & 0xF800 != 0xF000 || l0 & 0xF800 != 0xF800 {
        return Ok(false);
    }
    if (h0, l0) != (h, l) {
        put16(&mut ov, POS, h);
        put16(&mut ov, POS + 2, l);
        nds.escribir_overlay(OV, &ov)?;
    }
    Ok(true)
}

/// Archivo de a/0/0/3 con el menú de la tienda que vende MT con su movimiento.
const TEXTO_MENU_MT: usize = 692;

/// «TM68 Giga Impact  20,000»: cambia el nombre por el del movimiento que lleva
/// ahora la MT. `false` si la línea no tiene esa forma.
fn nombre_mt_menu(c: &mut Vec<u16>, mt_movs: &[u16], nombres: &[String]) -> bool {
    let t: Vec<char> = c.iter().map(|&x| char::from_u32(x as u32).unwrap_or('\u{FFFD}')).collect();
    if !(t.starts_with(&['T', 'M']) || t.starts_with(&['M', 'T'])) {
        return false;
    }
    let Some(ini) = t.iter().position(|&x| x == ' ').map(|p| p + 1) else { return false };
    let Ok(num) = t[2..ini - 1].iter().collect::<String>().parse::<usize>() else { return false };
    let Some(fin) = t.windows(2).position(|w| w == [' ', ' ']).filter(|&f| f > ini) else { return false };
    let Some(nuevo) = num.checked_sub(1).and_then(|k| mt_movs.get(k)).and_then(|&m| nombres.get(m as usize)) else { return false };
    c.splice(ini..fin, nuevo.encode_utf16());
    true
}

/// Cambia en una cadena cruda (u16) la primera aparición de `viejo` por `nuevo`.
fn reemplazar_crudo(c: &mut Vec<u16>, viejo: &str, nuevo: &str) -> bool {
    let v: Vec<u16> = viejo.encode_utf16().collect();
    let n: Vec<u16> = nuevo.encode_utf16().collect();
    if v.is_empty() {
        return false;
    }
    match c.windows(v.len()).position(|w| w == v.as_slice()) {
        Some(p) => {
            c.splice(p..p + v.len(), n);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn semillas_seguidas_distintas() {
        let v: std::collections::HashSet<u64> = (0..1000).map(|s| Azar::new(s).sig()).collect();
        assert_eq!(v.len(), 1000);
    }
}
