//! Huevos aleatorios para llenar huecos de las cajas.

use crate::aleatorio;
use crate::datos::{Datos, Idioma};
use crate::pk5::Pk5;
use crate::sav::Entrenador;

/// Lugar «Pareja guardería»: el que pone el juego en los huevos de la guardería.
const LUGAR_GUARDERIA: u16 = 60002;
/// En un huevo, la amistad son los ciclos que faltan para que se abra.
const CICLOS: u8 = 1;

#[derive(Clone, Debug)]
pub struct OpcionesHuevos {
    pub legendarios: bool,
    /// Probabilidad de que salga shiny (0-100)
    pub shiny: u8,
    /// Cuántos IV valen 31 como mínimo (0-6)
    pub iv_perfectos: u8,
    pub movs_huevo: bool,
    pub habilidad_oculta: bool,
}

impl Default for OpcionesHuevos {
    fn default() -> Self {
        OpcionesHuevos { legendarios: false, shiny: 5, iv_perfectos: 0, movs_huevo: true, habilidad_oculta: true }
    }
}

fn azar(n: usize) -> usize {
    aleatorio() as usize % n.max(1)
}

/// Saca y devuelve un elemento al azar.
fn sacar<T>(v: &mut Vec<T>) -> Option<T> {
    if v.is_empty() {
        None
    } else {
        Some(v.swap_remove(azar(v.len())))
    }
}

/// Crea `cuantos` huevos a punto de abrirse. Las especies no se repiten hasta
/// que hayan salido todas.
pub fn crear(datos: &Datos, idioma: Idioma, ent: &Entrenador, op: &OpcionesHuevos, cuantos: usize) -> Vec<Pk5> {
    let todas: Vec<usize> = (0..datos.huevos.len()).filter(|&i| op.legendarios || !datos.huevos[i].legendario).collect();
    if todas.is_empty() {
        return Vec::new();
    }
    let mut quedan = Vec::new();
    (0..cuantos)
        .map(|_| {
            if quedan.is_empty() {
                quedan = todas.clone();
            }
            let i = sacar(&mut quedan).unwrap_or(todas[0]);
            uno(datos, idioma, ent, op, i)
        })
        .collect()
}

fn uno(datos: &Datos, idioma: Idioma, ent: &Entrenador, op: &OpcionesHuevos, cual: usize) -> Pk5 {
    let h = &datos.huevos[cual];
    let mut p = Pk5::default();
    p.set_especie(h.especie);
    p.set_tid(ent.tid);
    p.set_sid(ent.sid);
    p.set_exp(datos.exp_para_nivel(h.especie, 1));
    p.set_amistad(CICLOS);
    p.set_idioma(if ent.idioma != 0 { ent.idioma } else { 2 });

    // Habilidad: ranura 0 o 1 (bit 16 del PID) o la oculta
    let hab = datos.personal(h.especie, 0).map(|x| x.h).unwrap_or([0; 3]);
    let sirve = |id: u16| id != 0 && datos.en.habilidades.get(id as usize).is_some_and(|n| !n.is_empty() && !n.starts_with('-'));
    let mut ranura = azar(2);
    if !sirve(hab[ranura]) {
        ranura = 1 - ranura;
    }
    if !sirve(hab[ranura]) {
        ranura = 0;
    }
    let oculta = op.habilidad_oculta && sirve(hab[2]) && azar(5) == 0;
    p.set_habilidad(if oculta { hab[2] } else { hab[ranura] });
    p.set_habilidad_oculta(oculta);

    // PID: shiny o no según lo pedido, y con el bit 16 de su habilidad
    let shiny = azar(100) < op.shiny as usize;
    loop {
        p.set_pid(aleatorio());
        p.set_shiny(shiny);
        if p.es_shiny() == shiny && (p.pid() >> 16) & 1 == ranura as u32 {
            break;
        }
    }
    p.set_sexo(p.sexo_por_pid(datos));
    p.set_naturaleza(azar(25) as u8);
    for i in 0..6 {
        p.set_iv(i, azar(32) as u8);
    }
    let mut cuales: Vec<usize> = (0..6).collect();
    for _ in 0..op.iv_perfectos.min(6) {
        if let Some(i) = sacar(&mut cuales) {
            p.set_iv(i, 31);
        }
    }

    // Movimientos de nivel 1 y, al final, de uno a tres movimientos huevo
    let mut movs: Vec<u16> = h.nivel1.clone();
    if op.movs_huevo {
        let mut extra: Vec<u16> = h.movs.iter().copied().filter(|m| !movs.contains(m)).collect();
        for _ in 0..1 + azar(3) {
            movs.extend(sacar(&mut extra));
        }
    }
    let sobran = movs.len().saturating_sub(4);
    for (i, &m) in movs[sobran..].iter().enumerate() {
        p.set_movimiento(i, m);
        let pp = p.pp_maximos(datos, i);
        p.set_pp(i, pp);
    }

    p.set_huevo(true);
    p.set_mote(if idioma == Idioma::Es { "Huevo" } else { "Egg" });
    p.set_tiene_mote(true);
    p.set_nombre_eo(&ent.nombre);
    p.set_eo_mujer(ent.mujer);
    p.set_version(if ent.version != 0 { ent.version } else { 23 });
    p.set_ball(4);
    p.set_lugar_huevo(LUGAR_GUARDERIA);
    p.set_fecha_huevo(crate::fecha_hoy());
    p.actualizar_equipo(datos);
    p
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn entrenador() -> Entrenador {
        Entrenador { nombre: "Prueba".into(), tid: 52224, sid: 14722, idioma: 7, version: 23, ..Default::default() }
    }

    #[test]
    fn huevos_validos() {
        let d = Datos::cargar();
        assert!(d.huevos.len() > 450);
        let op = OpcionesHuevos { legendarios: true, shiny: 50, iv_perfectos: 3, ..Default::default() };
        let v = crear(&d, Idioma::Es, &entrenador(), &op, d.huevos.len() * 4);
        let (mut shiny, mut ocultas) = (0, 0);
        for p in &v {
            let h = d.huevos.iter().find(|h| h.especie == p.especie()).unwrap();
            let per = d.personal(p.especie(), 0).unwrap();
            assert!(p.es_huevo() && p.nivel(&d) == 1 && p.amistad() == CICLOS);
            assert_eq!(p.sexo(), p.sexo_por_pid(&d));
            assert!((0..6).filter(|&i| p.iv(i) == 31).count() >= 3);
            assert!(!d.es.habilidades[p.habilidad() as usize].starts_with('-'), "{}", p.especie());
            assert_eq!(p.habilidad(), if p.habilidad_oculta() { per.h[2] } else { per.h[((p.pid() >> 16) & 1) as usize] });
            assert!(p.movimiento(0) != 0);
            for i in 0..4 {
                let m = p.movimiento(i);
                assert!(m == 0 || (h.nivel1.contains(&m) || h.movs.contains(&m)) && p.pp(i) > 0);
                assert!(m == 0 || (0..i).all(|j| p.movimiento(j) != m));
            }
            let (q, ok) = Pk5::descifrar(&p.cifrar(false));
            assert!(ok && q.d[..136][8..] == p.d[..136][8..]);
            shiny += p.es_shiny() as usize;
            ocultas += p.habilidad_oculta() as usize;
        }
        // Todas las especies salen las mismas veces
        for h in &d.huevos {
            assert_eq!(v.iter().filter(|p| p.especie() == h.especie).count(), 4);
        }
        assert!(shiny > v.len() * 2 / 5 && shiny < v.len() * 3 / 5);
        assert!(ocultas > v.len() / 10);
    }

    #[test]
    fn sin_legendarios_ni_shiny() {
        let d = Datos::cargar();
        let op = OpcionesHuevos { shiny: 0, movs_huevo: false, habilidad_oculta: false, ..Default::default() };
        for p in crear(&d, Idioma::En, &entrenador(), &op, 1200) {
            let h = d.huevos.iter().find(|h| h.especie == p.especie()).unwrap();
            assert!(!h.legendario && !p.es_shiny() && !p.habilidad_oculta());
            assert!((0..4).all(|i| p.movimiento(i) == 0 || h.nivel1.contains(&p.movimiento(i))));
        }
        // Mewtwo es legendario; Charizard no sale de un huevo; Charmander sí
        let busca = |e: u16| d.huevos.iter().find(|h| h.especie == e).map(|h| h.legendario);
        assert_eq!((busca(150), busca(6), busca(4)), (Some(true), None, Some(false)));
    }
}
