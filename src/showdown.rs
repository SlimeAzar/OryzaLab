//! Exportar e importar Pokémon en el formato de texto de Pokémon Showdown.

use boundless::{i18n::tx, tf};
use crate::widgets::normalizar;
use boundless::datos::{Datos, Idioma};
use boundless::pk5::Pk5;
use boundless::sav::Entrenador;

/// Orden de Showdown (PS, Atq, Def, AtE, DfE, Vel) -> índice interno.
const ORDEN: [(usize, &str); 6] = [(0, "HP"), (1, "Atk"), (2, "Def"), (4, "SpA"), (5, "SpD"), (3, "Spe")];

fn nombre<'a>(lista_sd: &'a [String], lista_en: &'a [String], i: usize) -> String {
    match lista_sd.get(i).filter(|s| !s.is_empty()) {
        Some(s) => s.clone(),
        None => Datos::nombre(lista_en, i),
    }
}

/// Texto de un Pokémon en formato Showdown (nombres en inglés).
pub fn exportar(datos: &Datos, p: &Pk5) -> String {
    let sd = &datos.sd;
    let en = &datos.en;
    let especie = nombre(&sd.especies, &en.especies, p.especie() as usize);
    let mut t = String::new();
    let mote = p.mote();
    if p.tiene_mote() && !mote.is_empty() && mote != especie {
        t.push_str(&format!("{mote} ({especie})"));
    } else {
        t.push_str(&especie);
    }
    match p.sexo() {
        0 => t.push_str(" (M)"),
        1 => t.push_str(" (F)"),
        _ => {}
    }
    if p.objeto() != 0 {
        t.push_str(&format!(" @ {}", nombre(&sd.objetos, &en.objetos, p.objeto() as usize)));
    }
    t.push('\n');
    t.push_str(&format!("Ability: {}\n", nombre(&sd.habilidades, &en.habilidades, p.habilidad() as usize)));
    let nv = p.nivel(datos);
    if nv != 100 {
        t.push_str(&format!("Level: {nv}\n"));
    }
    if p.es_shiny() {
        t.push_str("Shiny: Yes\n");
    }
    if p.amistad() != 255 {
        t.push_str(&format!("Happiness: {}\n", p.amistad()));
    }
    let evs: Vec<String> = ORDEN.iter().filter(|(i, _)| p.ev(*i) > 0).map(|(i, n)| format!("{} {n}", p.ev(*i))).collect();
    if !evs.is_empty() {
        t.push_str(&format!("EVs: {}\n", evs.join(" / ")));
    }
    t.push_str(&format!("{} Nature\n", Datos::nombre(&en.naturalezas, p.naturaleza() as usize)));
    let ivs: Vec<String> = ORDEN.iter().filter(|(i, _)| p.iv(*i) < 31).map(|(i, n)| format!("{} {n}", p.iv(*i))).collect();
    if !ivs.is_empty() {
        t.push_str(&format!("IVs: {}\n", ivs.join(" / ")));
    }
    for i in 0..4 {
        let m = p.movimiento(i);
        if m != 0 {
            t.push_str(&format!("- {}\n", nombre(&sd.movimientos, &en.movimientos, m as usize)));
        }
    }
    t
}

/// Busca un nombre en las listas en inglés completo, inglés del juego y español.
fn buscar(texto: &str, listas: &[&[String]]) -> Option<usize> {
    let k = normalizar(texto).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    if k.is_empty() {
        return None;
    }
    for l in listas {
        for (i, n) in l.iter().enumerate() {
            let nn: String = normalizar(n).chars().filter(|c| c.is_alphanumeric()).collect();
            if !nn.is_empty() && nn == k {
                return Some(i);
            }
        }
    }
    None
}

/// Crea un Pokémon a partir de un set de Showdown. Devuelve el Pokémon y los
/// avisos de lo que no se ha reconocido.
pub fn importar(datos: &Datos, idioma: Idioma, ent: &Entrenador, plantilla: Option<&Pk5>, texto: &str, nuevos: &[u16]) -> Result<(Pk5, Vec<String>), String> {
    let sd = &datos.sd;
    let (en, es) = (&datos.en, &datos.es);
    let mut lineas = texto.lines().map(str::trim).filter(|l| !l.is_empty());
    let primera = lineas.next().ok_or(tx("El portapapeles está vacío.", "The clipboard is empty."))?;
    let mut avisos = Vec::new();

    // "Mote (Especie) (M) @ Objeto"
    let (izq, objeto) = match primera.split_once(" @ ") {
        Some((a, b)) => (a.trim(), Some(b.trim())),
        None => (primera, None),
    };
    let mut izq = izq.to_string();
    let mut sexo = None;
    for (marca, s) in [(" (M)", 0u8), (" (F)", 1u8)] {
        if izq.ends_with(marca) {
            sexo = Some(s);
            izq.truncate(izq.len() - marca.len());
        }
    }
    let (mote, especie_txt) = match (izq.rfind(" ("), izq.ends_with(')')) {
        (Some(i), true) => (Some(izq[..i].trim().to_string()), izq[i + 2..izq.len() - 1].to_string()),
        _ => (None, izq.clone()),
    };
    // Formas tipo "Rotom-Wash": se busca primero entero y luego sin el sufijo
    let especie = buscar(&especie_txt, &[&sd.especies, &en.especies, &es.especies])
        .or_else(|| especie_txt.split('-').next().and_then(|b| buscar(b, &[&sd.especies, &en.especies, &es.especies])))
        .filter(|&i| i > 0)
        .ok_or(tf!("No se reconoce la especie «{especie_txt}».", "Species “{especie_txt}” not recognized."))? as u16;

    let mut nivel = 100u8;
    let mut p = boundless::nuevo_pokemon(datos, idioma, ent, especie, 100, plantilla);
    for i in 0..6 {
        p.set_iv(i, 31);
    }
    p.set_amistad(255);
    for i in 0..4 {
        p.set_movimiento(i, 0);
        p.set_pp(i, 0);
    }
    if let Some(m) = &mote {
        p.set_mote(m);
        p.set_tiene_mote(true);
    }
    if let Some(s) = sexo {
        p.set_sexo(s);
    }
    if let Some(o) = objeto {
        match buscar(o, &[&sd.objetos, &en.objetos, &es.objetos]) {
            Some(i) => p.set_objeto(i as u16),
            None => avisos.push(tf!("Objeto no reconocido: {o}", "Item not recognized: {o}")),
        }
    }
    let mut n_mov = 0;
    for l in lineas {
        if let Some(v) = l.strip_prefix("Ability:") {
            match buscar(v, &[&sd.habilidades, &en.habilidades, &es.habilidades]) {
                Some(i) => p.set_habilidad(i as u16),
                None => avisos.push(tf!("Habilidad no reconocida: {}", "Ability not recognized: {}", v.trim())),
            }
        } else if let Some(v) = l.strip_prefix("Level:") {
            nivel = v.trim().parse::<u8>().unwrap_or(100).clamp(1, 100);
        } else if let Some(v) = l.strip_prefix("Shiny:") {
            p.set_shiny(v.trim().eq_ignore_ascii_case("yes"));
        } else if let Some(v) = l.strip_prefix("Happiness:") {
            p.set_amistad(v.trim().parse().unwrap_or(255));
        } else if let Some(v) = l.strip_prefix("EVs:").or_else(|| l.strip_prefix("IVs:")) {
            let es_ev = l.starts_with("EVs");
            for parte in v.split('/') {
                let mut it = parte.split_whitespace();
                if let (Some(num), Some(st)) = (it.next(), it.next()) {
                    if let (Ok(n), Some((i, _))) = (num.parse::<u16>(), ORDEN.iter().find(|(_, s)| s.eq_ignore_ascii_case(st))) {
                        if es_ev {
                            p.set_ev(*i, n.min(255) as u8);
                        } else {
                            p.set_iv(*i, n.min(31) as u8);
                        }
                    }
                }
            }
        } else if let Some(v) = l.strip_suffix(" Nature") {
            match buscar(v, &[&en.naturalezas, &es.naturalezas]) {
                Some(i) => p.set_naturaleza(i as u8),
                None => avisos.push(tf!("Naturaleza no reconocida: {v}", "Nature not recognized: {v}")),
            }
        } else if let Some(v) = l.strip_prefix('-') {
            let v = v.trim();
            // "Hidden Power [Fire]" -> Hidden Power
            let v = v.split(" [").next().unwrap_or(v);
            if n_mov < 4 {
                // Los movimientos experimentales solo si la ROM de la partida los tiene
                let encontrado = buscar(v, &[&sd.movimientos, &en.movimientos, &es.movimientos])
                    .filter(|&i| !boundless::movs_nuevos::es_nuevo(i as u16) || nuevos.contains(&(i as u16)));
                match encontrado {
                    Some(i) => {
                        p.set_movimiento(n_mov, i as u16);
                        let pp = p.pp_maximos(datos, n_mov);
                        p.set_pp(n_mov, pp);
                        n_mov += 1;
                    }
                    None => avisos.push(tf!("Movimiento no reconocido: {v}", "Move not recognized: {v}")),
                }
            }
        }
        // Tera Type, Gigantamax, etc. no existen en este juego: se ignoran
    }
    p.set_exp(datos.exp_para_nivel(especie, nivel));
    p.set_nivel_encuentro(nivel);
    p.actualizar_equipo(datos);
    Ok((p, avisos))
}
