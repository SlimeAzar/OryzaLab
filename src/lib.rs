//! Núcleo del editor de partidas de Pokémon Boundless Black 2.

pub mod i18n;
pub mod datos;
pub mod pk5;
pub mod sav;
pub mod rom;
pub mod random;
pub mod movs_nuevos;
pub mod huevos;

/// Versión de OryzaLab (la misma en Windows y en Android).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

use datos::{Datos, Idioma};
use pk5::Pk5;
use sav::Entrenador;
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

thread_local! {
    static SEMILLA: Cell<u64> = Cell::new(
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9E37_79B9_7F4A_7C15) | 1,
    );
}

/// Número aleatorio de 32 bits (xorshift; no hace falta nada mejor).
pub fn aleatorio() -> u32 {
    SEMILLA.with(|s| {
        let mut x = s.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.set(x);
        (x >> 16) as u32
    })
}

/// Fecha de hoy como (año - 2000, mes, día).
pub fn fecha_hoy() -> [u8; 3] {
    let dias = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) as i64;
    // Algoritmo civil_from_days (H. Hinnant)
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    [(y - 2000).clamp(0, 99) as u8, m as u8, d as u8]
}

/// Crea un Pokémon nuevo del entrenador de la partida.
/// `plantilla` (p. ej. el primero del equipo) aporta el lugar de captura y el
/// juego de origen para que sean valores que el juego ya conoce.
pub fn nuevo_pokemon(
    datos: &Datos,
    idioma: Idioma,
    ent: &Entrenador,
    especie: u16,
    nivel: u8,
    plantilla: Option<&Pk5>,
) -> Pk5 {
    let mut p = Pk5::default();
    p.set_pid(aleatorio());
    p.set_especie(especie);
    p.set_tid(ent.tid);
    p.set_sid(ent.sid);
    p.set_exp(datos.exp_para_nivel(especie, nivel));
    let per = datos.personal(especie, 0).cloned();
    p.set_amistad(per.as_ref().map(|x| x.a).unwrap_or(70));
    p.set_habilidad(per.as_ref().map(|x| x.h[0]).unwrap_or(0));
    p.set_idioma(if ent.idioma != 0 { ent.idioma } else { 2 });
    // IVs aleatorios
    for i in 0..6 {
        p.set_iv(i, (aleatorio() % 32) as u8);
    }
    p.set_naturaleza((aleatorio() % 25) as u8);
    let s = p.sexo_por_pid(datos);
    p.set_sexo(s);
    p.set_mote(&Datos::nombre(&datos.n(idioma).especies, especie as usize));
    p.set_nombre_eo(&ent.nombre);
    p.set_eo_mujer(ent.mujer);
    p.set_version(plantilla.map(|t| t.version()).unwrap_or(if ent.version != 0 { ent.version } else { 23 }));
    p.set_fecha_encuentro(fecha_hoy());
    p.set_lugar_encuentro(plantilla.map(|t| t.lugar_encuentro()).unwrap_or(0));
    p.set_ball(4); // Poké Ball
    p.set_nivel_encuentro(nivel);
    // Movimientos: los dos primeros de prueba (Placaje y Gruñido) si no hay otros
    p.set_movimiento(0, 33);
    p.set_movimiento(1, 45);
    for i in 0..4 {
        let pp = p.pp_maximos(datos, i);
        p.set_pp(i, pp);
    }
    // Copia el resto de la parte de equipo (correo vacío...) de la plantilla
    if let Some(t) = plantilla {
        p.d[0x9C..].copy_from_slice(&t.d[0x9C..]);
    }
    p.actualizar_equipo(datos);
    p
}
