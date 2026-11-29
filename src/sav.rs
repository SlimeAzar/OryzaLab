//! Partida (.sav) de Pokémon Boundless Black 2.
//!
//! Boundless amplía la partida de Negro 2/Blanco 2 (que ocupaba 0x26000 bytes)
//! a 0x362C4 bytes en una memoria de 1 MB:
//! - 40 cajas: las 24 originales (0x400 + i·0x1000) y 16 nuevas
//!   (0x25F00 + i·0x1000), cada una de 30 × 136 bytes.
//! - Nombres de las cajas 25-40 en 0x35F00.
//! - Tabla de sumas de comprobación de 90 bloques en 0x36200, con su pie
//!   (contador, tamaño 0x362C4, marca 0x31053527 y CRC de la tabla en 0x362C2).
//! - Copia de seguridad idéntica en 0xC5000.
//!
//! Cada bloque lleva en `fin + 2` el CRC16-CCITT (inicio 0xFFFF) de sus datos,
//! repetido en la tabla. Al guardar solo se reescriben los bloques que han
//! cambiado y se copian los datos a las dos copias.

use crate::pk5::{Pk5, TAM_CAJA, TAM_EQUIPO};

pub const TAM_PARTIDA: usize = 0x362C4;
pub const COPIA_SEGURIDAD: usize = 0xC5000;
pub const TABLA: usize = 0x36200;
pub const N_BLOQUES: usize = 90;
pub const MAGIA: u32 = 0x3105_3527;
pub const N_CAJAS: usize = 40;
pub const HUECOS_CAJA: usize = 30;

const INVENTARIO: (usize, usize, usize) = (0x18400, 0x9EC, 25);
const EQUIPO: (usize, usize, usize) = (0x18E00, 0x534, 26);
const ENTRENADOR: (usize, usize, usize) = (0x19400, 0xB0, 27);

/// (desplazamiento, tamaño, índice en la tabla) del bloque de una caja.
pub fn bloque_caja(c: usize) -> (usize, usize, usize) {
    if c < 24 {
        (0x400 + c * 0x1000, 0xFF0, 1 + c)
    } else {
        (0x25F00 + (c - 24) * 0x1000, 0xFF0, 73 + (c - 24))
    }
}

pub fn crc16(datos: &[u8]) -> u16 {
    let mut c: u16 = 0xFFFF;
    for &b in datos {
        c ^= (b as u16) << 8;
        for _ in 0..8 {
            c = if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 };
        }
    }
    c
}

/// Bolsillos de la mochila: (nombre, desplazamiento en el bloque, huecos, bolsillo de objeto)
pub const BOLSILLOS: [(&str, usize, usize, u8); 5] = [
    ("Objetos", 0x000, 310, 0),
    ("Medicinas", 0x7D8, 48, 1),
    ("MT y MO", 0x624, 109, 2),
    ("Bayas", 0x898, 64, 3),
    ("Objetos clave", 0x4D8, 83, 4),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Ranura {
    pub objeto: u16,
    pub cantidad: u16,
}

#[derive(Clone, Debug, Default)]
pub struct Entrenador {
    pub nombre: String,
    pub tid: u16,
    pub sid: u16,
    pub mujer: bool,
    pub idioma: u8,
    pub version: u8,
}

/// Hueco de caja o equipo: el Pokémon descifrado y los bytes originales,
/// que se reutilizan tal cual si no se ha tocado.
#[derive(Clone)]
pub struct Hueco {
    pub pk: Option<Pk5>,
    original: Option<(Option<Pk5>, Vec<u8>)>,
    pub suma_ok: bool,
}

impl Hueco {
    fn leer(raw: &[u8]) -> Hueco {
        let (pk, ok) = Pk5::descifrar(raw);
        let vacio = pk.vacio() || raw.iter().all(|&b| b == 0);
        let pk = if vacio { None } else { Some(pk) };
        Hueco { original: Some((pk.clone(), raw.to_vec())), pk, suma_ok: ok || vacio }
    }

    pub fn nuevo(pk: Option<Pk5>) -> Hueco {
        Hueco { pk, original: None, suma_ok: true }
    }

    fn bytes(&self, equipo: bool) -> Vec<u8> {
        if let Some((p, raw)) = &self.original {
            if *p == self.pk && raw.len() == if equipo { TAM_EQUIPO } else { TAM_CAJA } {
                return raw.clone();
            }
        }
        match &self.pk {
            Some(p) => p.cifrar(equipo),
            None => Pk5::default().cifrar(equipo),
        }
    }

    pub fn modificado(&self) -> bool {
        match &self.original {
            Some((p, _)) => *p != self.pk,
            None => true,
        }
    }
}

pub struct Sav {
    buf: Vec<u8>,
    /// Copia de la que se ha leído (0 o 0xC5000)
    pub base: usize,
    pub cajas: Vec<Vec<Hueco>>,
    pub nombres_cajas: Vec<String>,
    /// Equipo (de 0 a 6 Pokémon, sin huecos en medio)
    pub equipo: Vec<Hueco>,
    equipo_vacios: Vec<Vec<u8>>,
    pub mochila: Vec<Vec<Ranura>>,
    pub entrenador: Entrenador,
    pub avisos: Vec<String>,
    pub contador: u32,
}

fn rd16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Comprueba la tabla de una copia y devuelve su contador si es válida.
fn copia_valida(buf: &[u8], base: usize) -> Option<u32> {
    let t = base + TABLA;
    if buf.len() < t + 0xC4 {
        return None;
    }
    let ok = rd32(buf, t + 0xBC) == MAGIA
        && rd32(buf, t + 0xB8) as usize == TAM_PARTIDA
        && crc16(&buf[t..t + N_BLOQUES * 2]) == rd16(buf, t + 0xC2);
    ok.then(|| rd32(buf, t + 0xB4))
}

impl Sav {
    pub fn abrir(buf: Vec<u8>) -> Result<Sav, String> {
        if buf.len() < COPIA_SEGURIDAD + TAM_PARTIDA {
            return Err(format!(
                "El archivo mide {} bytes. Se esperaba un .sav de melonDS de 1 MB (1.048.576 bytes) de Boundless Black 2.",
                buf.len()
            ));
        }
        let a = copia_valida(&buf, 0);
        let b = copia_valida(&buf, COPIA_SEGURIDAD);
        let (base, contador) = match (a, b) {
            (Some(x), Some(y)) if y > x => (COPIA_SEGURIDAD, y),
            (Some(x), _) => (0, x),
            (None, Some(y)) => (COPIA_SEGURIDAD, y),
            (None, None) => {
                return Err("No se reconoce la partida: no está la tabla de sumas de Boundless en 0x36200 \
                    (¿es un .sav de Negro 2/Blanco 2 normal, o está vacío?)."
                    .into())
            }
        };
        let mut s = Sav {
            buf,
            base,
            cajas: Vec::new(),
            nombres_cajas: Vec::new(),
            equipo: Vec::new(),
            equipo_vacios: Vec::new(),
            mochila: Vec::new(),
            entrenador: Entrenador::default(),
            avisos: Vec::new(),
            contador,
        };
        if a.is_none() {
            s.avisos.push("La copia principal no es válida; se ha leído la copia de seguridad.".into());
        } else if base == COPIA_SEGURIDAD {
            s.avisos.push("La copia de seguridad es más reciente; se ha leído esa.".into());
        }
        s.comprobar_bloques();
        s.leer();
        Ok(s)
    }

    fn d(&self) -> &[u8] {
        &self.buf[self.base..self.base + TAM_PARTIDA]
    }

    fn comprobar_bloques(&mut self) {
        let mut lista = vec![(0usize, 0x3E0usize, 0usize), INVENTARIO, EQUIPO, ENTRENADOR, (0x35F00, 0x290, 89)];
        lista.extend((0..N_CAJAS).map(bloque_caja));
        for (o, n, i) in lista {
            let d = self.d();
            let c = crc16(&d[o..o + n]);
            if c != rd16(d, o + n + 2) || c != rd16(d, TABLA + i * 2) {
                self.avisos.push(format!("El bloque 0x{o:05X} tenía la suma de comprobación mal (se corregirá al guardar si se modifica)."));
            }
        }
    }

    fn leer(&mut self) {
        let d = self.d().to_vec();
        // Cajas
        for c in 0..N_CAJAS {
            let (o, _, _) = bloque_caja(c);
            let huecos: Vec<Hueco> = (0..HUECOS_CAJA)
                .map(|h| Hueco::leer(&d[o + h * TAM_CAJA..o + (h + 1) * TAM_CAJA]))
                .collect();
            for (h, x) in huecos.iter().enumerate() {
                if !x.suma_ok {
                    self.avisos.push(format!("Caja {} hueco {}: la suma del Pokémon no cuadra (puede estar corrupto).", c + 1, h + 1));
                }
            }
            self.cajas.push(huecos);
            let n = if c < 24 {
                crate::pk5::leer_texto(&d[4 + c * 0x28..4 + c * 0x28 + 0x28])
            } else {
                let o = 0x35F00 + (c - 24) * 0x28;
                crate::pk5::leer_texto(&d[o..o + 0x28])
            };
            self.nombres_cajas.push(if n.is_empty() { format!("Caja {}", c + 1) } else { n });
        }
        // Equipo
        let (p, _, _) = EQUIPO;
        let n = (rd32(&d, p + 4) as usize).min(6);
        for i in 0..6 {
            let raw = &d[p + 8 + i * TAM_EQUIPO..p + 8 + (i + 1) * TAM_EQUIPO];
            if i < n {
                let h = Hueco::leer(raw);
                if h.pk.is_some() {
                    if !h.suma_ok {
                        self.avisos.push(format!("Equipo {}: la suma del Pokémon no cuadra.", i + 1));
                    }
                    self.equipo.push(h);
                }
            }
            self.equipo_vacios.push(raw.to_vec());
        }
        // Mochila
        let (m, _, _) = INVENTARIO;
        for (_, off, n, _) in BOLSILLOS {
            self.mochila.push(
                (0..n)
                    .map(|k| Ranura { objeto: rd16(&d, m + off + k * 4), cantidad: rd16(&d, m + off + k * 4 + 2) })
                    .collect(),
            );
        }
        // Entrenador
        let (t, _, _) = ENTRENADOR;
        self.entrenador = Entrenador {
            nombre: crate::pk5::leer_texto(&d[t + 4..t + 0x14]),
            tid: rd16(&d, t + 0x14),
            sid: rd16(&d, t + 0x16),
            idioma: d[t + 0x1E],
            version: d[t + 0x1F],
            mujer: d[t + 0x21] == 1,
        };
    }

    // ------------------------------------------------------------------
    // Serialización
    // ------------------------------------------------------------------

    fn bloque_equipo(&self) -> Vec<u8> {
        let (p, n, _) = EQUIPO;
        let mut b = self.d()[p..p + n].to_vec();
        b[4..8].copy_from_slice(&(self.equipo.len() as u32).to_le_bytes());
        for i in 0..6 {
            let bytes = match self.equipo.get(i) {
                Some(h) => h.bytes(true),
                None => {
                    // Hueco libre: si antes también lo estaba se deja igual;
                    // si no, se escribe como lo hace el juego (PK5 a cero cifrado)
                    let viejo = &self.equipo_vacios[i];
                    let (pk, _) = Pk5::descifrar(viejo);
                    if pk.vacio() { viejo.clone() } else { Pk5::default().cifrar(true) }
                }
            };
            b[8 + i * TAM_EQUIPO..8 + (i + 1) * TAM_EQUIPO].copy_from_slice(&bytes);
        }
        b
    }

    fn bloque_caja_bytes(&self, c: usize) -> Vec<u8> {
        let (o, n, _) = bloque_caja(c);
        let mut b = self.d()[o..o + n].to_vec();
        for (h, x) in self.cajas[c].iter().enumerate() {
            b[h * TAM_CAJA..(h + 1) * TAM_CAJA].copy_from_slice(&x.bytes(false));
        }
        b
    }

    fn bloque_mochila(&self) -> Vec<u8> {
        let (m, n, _) = INVENTARIO;
        let mut b = self.d()[m..m + n].to_vec();
        for (bi, (_, off, _, _)) in BOLSILLOS.iter().enumerate() {
            for (k, r) in self.mochila[bi].iter().enumerate() {
                let o = off + k * 4;
                b[o..o + 2].copy_from_slice(&r.objeto.to_le_bytes());
                b[o + 2..o + 4].copy_from_slice(&r.cantidad.to_le_bytes());
            }
        }
        b
    }

    /// Escribe un bloque en la copia leída, con su CRC en el pie y en la tabla.
    /// Devuelve true si ha cambiado algo.
    fn escribir_bloque(&mut self, (o, n, i): (usize, usize, usize), nuevo: &[u8]) -> bool {
        let base = self.base;
        if &self.buf[base + o..base + o + n] == nuevo {
            return false;
        }
        self.buf[base + o..base + o + n].copy_from_slice(nuevo);
        let c = crc16(nuevo).to_le_bytes();
        self.buf[base + o + n + 2..base + o + n + 4].copy_from_slice(&c);
        self.buf[base + TABLA + i * 2..base + TABLA + i * 2 + 2].copy_from_slice(&c);
        true
    }

    /// Aplica los cambios al búfer y devuelve el archivo completo listo para guardar.
    pub fn exportar(&mut self) -> (Vec<u8>, usize) {
        let mut cambios = 0;
        for c in 0..N_CAJAS {
            let b = self.bloque_caja_bytes(c);
            cambios += self.escribir_bloque(bloque_caja(c), &b) as usize;
        }
        let b = self.bloque_equipo();
        cambios += self.escribir_bloque(EQUIPO, &b) as usize;
        let b = self.bloque_mochila();
        cambios += self.escribir_bloque(INVENTARIO, &b) as usize;
        if cambios > 0 {
            let t = self.base + TABLA;
            let c = crc16(&self.buf[t..t + N_BLOQUES * 2]).to_le_bytes();
            self.buf[t + 0xC2..t + 0xC4].copy_from_slice(&c);
        }
        // Las dos copias quedan idénticas (el juego elige por contador)
        let otra = if self.base == 0 { COPIA_SEGURIDAD } else { 0 };
        let datos = self.buf[self.base..self.base + TAM_PARTIDA].to_vec();
        self.buf[otra..otra + TAM_PARTIDA].copy_from_slice(&datos);
        // Los huecos guardados pasan a ser los "originales"
        let d = self.d().to_vec();
        for c in 0..N_CAJAS {
            let (o, _, _) = bloque_caja(c);
            for h in 0..HUECOS_CAJA {
                let pk = self.cajas[c][h].pk.clone();
                self.cajas[c][h].original = Some((pk, d[o + h * TAM_CAJA..o + (h + 1) * TAM_CAJA].to_vec()));
            }
        }
        let (p, _, _) = EQUIPO;
        for i in 0..6 {
            let raw = d[p + 8 + i * TAM_EQUIPO..p + 8 + (i + 1) * TAM_EQUIPO].to_vec();
            if let Some(h) = self.equipo.get_mut(i) {
                h.original = Some((h.pk.clone(), raw.clone()));
            }
            self.equipo_vacios[i] = raw;
        }
        (self.buf.clone(), cambios)
    }

    pub fn hay_cambios(&self) -> bool {
        let (m, n, _) = INVENTARIO;
        let (p, pn, _) = EQUIPO;
        self.cajas.iter().flatten().any(|h| h.modificado())
            || self.bloque_mochila() != self.d()[m..m + n]
            || self.bloque_equipo() != self.d()[p..p + pn]
    }

    pub fn n_pokemon_cajas(&self) -> usize {
        self.cajas.iter().flatten().filter(|h| h.pk.is_some()).count()
    }
}
