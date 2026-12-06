//! Idioma de la interfaz: español o inglés.
//!
//! Cada texto lleva sus dos versiones en el propio código: `tx("es", "en")`
//! para textos fijos y `tf!("es {x}", "en {x}", ...)` para textos con datos.

use std::sync::atomic::{AtomicBool, Ordering};

static INGLES: AtomicBool = AtomicBool::new(false);

pub fn set_ingles(en: bool) {
    INGLES.store(en, Ordering::Relaxed);
}

pub fn ingles() -> bool {
    INGLES.load(Ordering::Relaxed)
}

/// Texto fijo en el idioma actual.
pub fn tx(es: &'static str, en: &'static str) -> &'static str {
    if ingles() { en } else { es }
}

/// `format!` en el idioma actual: `tf!("Nivel {n}", "Level {n}")`.
#[macro_export]
macro_rules! tf {
    ($es:literal, $en:literal $($resto:tt)*) => {
        if $crate::i18n::ingles() { format!($en $($resto)*) } else { format!($es $($resto)*) }
    };
}

/// Traduce los textos de las tablas constantes (idiomas, encuentros,
/// bolsillos, estadísticas...), que no pueden llamar a `tx`.
pub fn t(es: &'static str) -> &'static str {
    if !ingles() {
        return es;
    }
    match es {
        "Japonés (JPN)" => "Japanese (JPN)",
        "Inglés (ENG)" => "English (ENG)",
        "Francés (FRA)" => "French (FRA)",
        "Italiano (ITA)" => "Italian (ITA)",
        "Alemán (DEU)" => "German (DEU)",
        "Español (ESP)" => "Spanish (ESP)",
        "Coreano (KOR)" => "Korean (KOR)",
        "Ninguno (regalo / huevo)" => "None (gift / egg)",
        "Golpe Roca" => "Rock Smash",
        "Hierba alta" => "Tall grass",
        "Cueva / Sala Origen" => "Cave / Hall of Origin",
        "Surf / pesca" => "Surf / fishing",
        "Edificio / Piedra Enigma" => "Building / Enigma Stone",
        "Pantano / Zona Safari" => "Marsh / Safari Zone",
        "Inicial / fósil / regalo (DP)" => "Starter / fossil / gift (DP)",
        "Mundo Distorsión (Pt)" => "Distortion World (Pt)",
        "Inicial / fósil / regalo (Pt)" => "Starter / fossil / gift (Pt)",
        "Objetos" => "Items",
        "Medicinas" => "Medicine",
        "MT y MO" => "TMs & HMs",
        "Bayas" => "Berries",
        "Objetos clave" => "Key Items",
        "PS" => "HP",
        "Ataque" => "Attack",
        "Defensa" => "Defense",
        "Velocidad" => "Speed",
        "Atq. Esp." => "Sp. Atk",
        "Def. Esp." => "Sp. Def",
        "Estado" => "Status",
        "Físico" => "Physical",
        "Especial" => "Special",
        otro => otro,
    }
}
