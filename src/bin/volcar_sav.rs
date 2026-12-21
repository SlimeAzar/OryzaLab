//! Herramienta de consola para comprobar partidas de Boundless Black 2.
//!
//!   volcar_sav <partida.sav>                 muestra equipo, cajas y mochila
//!   volcar_sav --identidad <partida.sav>     abrir y guardar sin cambios = mismo archivo
//!   volcar_sav --prueba <entrada.sav> <salida.sav>
//!        aplica cambios de prueba (Caramelos Raros, un Gholdengo con
//!        Good as Gold en la caja 1, un Pokémon nuevo en el equipo...) y
//!        vuelve a leer el archivo guardado para comprobarlo.

use boundless::datos::{Datos, Idioma};
use boundless::pk5::Pk5;
use boundless::sav::{Hueco, Ranura, Sav, BOLSILLOS};
use std::process::exit;

fn nombre(l: &[String], i: usize) -> String {
    Datos::nombre(l, i)
}

fn describir(d: &Datos, p: &Pk5) -> String {
    let n = d.n(Idioma::Es);
    let movs: Vec<String> = (0..4)
        .filter(|&i| p.movimiento(i) != 0)
        .map(|i| format!("{} ({}/{})", nombre(&n.movimientos, p.movimiento(i) as usize), p.pp(i), p.pp_maximos(d, i)))
        .collect();
    format!(
        "{} \"{}\" Nv.{} | hab. {} ({}) | obj. {} | nat. {} | {}{}\n      movs: {}",
        nombre(&n.especies, p.especie() as usize),
        p.mote(),
        p.nivel(d),
        nombre(&n.habilidades, p.habilidad() as usize),
        p.habilidad(),
        nombre(&n.objetos, p.objeto() as usize),
        nombre(&n.naturalezas, p.naturaleza() as usize),
        ["♂", "♀", "-"][p.sexo().min(2) as usize],
        if p.es_shiny() { " ★shiny" } else { "" },
        movs.join(", ")
    )
}

fn volcar(d: &Datos, s: &Sav) {
    let e = &s.entrenador;
    println!("Entrenador: {} (ID {} / SID {}) — copia leída: 0x{:X}, contador {}", e.nombre, e.tid, e.sid, s.base, s.contador);
    println!("Equipo ({}):", s.equipo.len());
    for (i, h) in s.equipo.iter().enumerate() {
        if let Some(p) = &h.pk {
            println!("  {}. {}", i + 1, describir(d, p));
        }
    }
    println!("Cajas: {} Pokémon", s.n_pokemon_cajas());
    for (c, caja) in s.cajas.iter().enumerate() {
        for (k, h) in caja.iter().enumerate() {
            if let Some(p) = &h.pk {
                println!("  {} hueco {}: {}", s.nombres_cajas[c], k + 1, describir(d, p));
            }
        }
    }
    println!("Mochila:");
    let n = d.n(Idioma::Es);
    for (b, (nom, _, _, _)) in BOLSILLOS.iter().enumerate() {
        let cosas: Vec<String> = s.mochila[b]
            .iter()
            .filter(|r| r.objeto != 0)
            .map(|r| format!("{} x{}", nombre(&n.objetos, r.objeto as usize), r.cantidad))
            .collect();
        println!("  {nom}: {}", if cosas.is_empty() { "(vacío)".into() } else { cosas.join(", ") });
    }
    for a in &s.avisos {
        println!("AVISO: {a}");
    }
}

fn abrir(ruta: &str) -> Sav {
    let buf = std::fs::read(ruta).unwrap_or_else(|e| {
        eprintln!("No se puede leer {ruta}: {e}");
        exit(1)
    });
    Sav::abrir(buf).unwrap_or_else(|e| {
        eprintln!("{e}");
        exit(1)
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = Datos::cargar();
    match a.get(1).map(|s| s.as_str()) {
        Some("--identidad") if a.len() == 3 => {
            let orig = std::fs::read(&a[2]).expect("no se puede leer");
            let mut s = abrir(&a[2]);
            let (out, cambios) = s.exportar().unwrap_or_else(|e| { eprintln!("{e}"); exit(4) });
            let dif = orig.iter().zip(&out).filter(|(x, y)| x != y).count();
            println!("Bloques reescritos: {cambios} | bytes distintos: {dif}");
            exit(if dif == 0 && cambios == 0 { 0 } else { 2 });
        }
        Some("--reparar") if a.len() == 4 => {
            // Recalcula CRC y resúmenes SHA-256 de Boundless sin cambiar nada más
            let mut s = abrir(&a[2]);
            let avisos = s.avisos.clone();
            let (out, _) = s.exportar().unwrap_or_else(|e| { eprintln!("{e}"); exit(4) });
            std::fs::write(&a[3], &out).expect("no se puede escribir");
            for x in avisos {
                println!("Antes: {x}");
            }
            let s2 = abrir(&a[3]);
            println!("Después: {} aviso(s)", s2.avisos.len());
            exit(if s2.avisos.is_empty() { 0 } else { 3 });
        }
        Some("--mov") if a.len() == 7 => {
            // Pruebas: volcar_sav --mov <entrada> <salida> <n.º en el equipo> <hueco 0-3> <movimiento>
            let mut s = abrir(&a[2]);
            let (e, h, m): (usize, usize, u16) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
            let p = s.equipo[e].pk.as_mut().expect("hueco vacío");
            p.set_movimiento(h, m);
            let pp = p.pp_maximos(&d, h);
            p.set_pp(h, pp);
            let (out, _) = s.exportar().unwrap_or_else(|e| { eprintln!("{e}"); exit(4) });
            std::fs::write(&a[3], &out).expect("no se puede escribir");
            volcar(&d, &abrir(&a[3]));
        }
        Some("--prueba") if a.len() == 4 => {
            let mut s = abrir(&a[2]);
            let ent = s.entrenador.clone();
            let plantilla = s.equipo.first().and_then(|h| h.pk.clone());
            // 1. Caramelos Raros (objeto 50) en Medicinas
            let med = &mut s.mochila[1];
            match med.iter_mut().find(|r| r.objeto == 50) {
                Some(r) => r.cantidad = 99,
                None => {
                    if let Some(r) = med.iter_mut().find(|r| r.objeto == 0) {
                        *r = Ranura { objeto: 50, cantidad: 99 };
                    }
                }
            }
            // 2. Gholdengo Nv.50 con Good as Gold (habilidad 283 > 255) en la caja 1
            let mut g = boundless::nuevo_pokemon(&d, Idioma::Es, &ent, 905, 50, plantilla.as_ref());
            g.set_habilidad(283);
            g.set_movimiento(0, 85); // Rayo
            g.set_pp(0, g.pp_maximos(&d, 0));
            s.cajas[0][0] = Hueco::nuevo(Some(g));
            // 3. Un Pokémon nuevo en el equipo
            if s.equipo.len() < 6 {
                let p = boundless::nuevo_pokemon(&d, Idioma::Es, &ent, 991, 12, plantilla.as_ref());
                s.equipo.push(Hueco::nuevo(Some(p)));
            }
            // 4. Editar el primero del equipo: nivel 20 y Rayo como 4.º movimiento
            if let Some(Some(p)) = s.equipo.first_mut().map(|h| h.pk.as_mut()) {
                let e = d.exp_para_nivel(p.especie(), 20);
                p.set_exp(e);
                p.set_movimiento(3, 85);
                let pp = p.pp_maximos(&d, 3);
                p.set_pp(3, pp);
                p.actualizar_equipo(&d);
            }
            let (out, cambios) = s.exportar().unwrap_or_else(|e| { eprintln!("{e}"); exit(4) });
            std::fs::write(&a[3], &out).expect("no se puede escribir");
            println!("Guardado {} ({} bloques reescritos). Releyendo...\n", a[3], cambios);
            let s2 = abrir(&a[3]);
            volcar(&d, &s2);
            let mal = s2.avisos.len();
            let ok_g = s2.cajas[0][0].pk.as_ref().map(|p| p.habilidad() == 283).unwrap_or(false);
            println!("\nComprobación: habilidad 283 releída = {ok_g}, avisos = {mal}");
            exit(if ok_g && mal == 0 { 0 } else { 3 });
        }
        Some("--huevos") if a.len() == 5 => {
            // --huevos <entrada.sav> <salida.sav> <caja>: llena los huecos vacíos
            let mut s = abrir(&a[2]);
            let c = a[4].parse::<usize>().unwrap_or(1).clamp(1, s.cajas.len()) - 1;
            let ent = s.entrenador.clone();
            let libres: Vec<usize> = (0..s.cajas[c].len()).filter(|&h| s.cajas[c][h].pk.is_none()).collect();
            let v = boundless::huevos::crear(&d, Idioma::Es, &ent, &Default::default(), libres.len());
            for (&h, p) in libres.iter().zip(&v) {
                s.cajas[c][h].pk = Some(p.clone());
            }
            let (out, _) = s.exportar().unwrap_or_else(|e| { eprintln!("{e}"); exit(4) });
            std::fs::write(&a[3], &out).expect("no se puede escribir");
            let s2 = abrir(&a[3]);
            for (&h, p) in libres.iter().zip(&v) {
                assert!(s2.cajas[c][h].pk.as_ref().is_some_and(|q| q.d[8..136] == p.d[8..136]), "hueco {h}");
                println!("  {} hueco {}: {}", s2.nombres_cajas[c], h + 1, describir(&d, p));
            }
            println!("{} huevos, avisos = {}, cajas abiertas = {}", v.len(), s2.avisos.len(), s2.cajas_abiertas());
        }
        Some(ruta) if a.len() == 2 && !ruta.starts_with("--") => {
            let s = abrir(ruta);
            volcar(&d, &s);
        }
        _ => {
            eprintln!("Uso:\n  volcar_sav <partida.sav>\n  volcar_sav --identidad <partida.sav>\n  volcar_sav --prueba <entrada.sav> <salida.sav>");
            exit(1);
        }
    }
}
