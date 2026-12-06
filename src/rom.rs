//! Lectura y escritura de ROMs de Nintendo DS, archivos NARC y textos de
//! la 5.ª generación. Sirve para Pokémon Negro 2 (cualquier idioma) y para
//! Boundless Black 2 (en inglés o parcheado al español).
//!
//! La ROM se carga entera en memoria; los cambios se hacen sobre esa copia
//! y se guardan en un archivo nuevo: el original nunca se toca.

use std::collections::HashMap;

fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn put32(d: &mut [u8], o: usize, v: u32) {
    d[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

/// CRC-16 (polinomio 0xA001) de la cabecera NDS.
fn crc16(d: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in d {
        crc ^= b as u16;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xA001 } else { crc >> 1 };
        }
    }
    crc
}

pub struct Nds {
    pub datos: Vec<u8>,
    fnt: usize,
    fat: usize,
    n_archivos: usize,
    rutas: HashMap<String, usize>,
}

impl Nds {
    pub fn abrir(datos: Vec<u8>) -> Result<Nds, String> {
        if datos.len() < 0x8000 {
            return Err(crate::i18n::tx("El archivo es demasiado pequeño para ser una ROM de DS.", "The file is too small to be a DS ROM.").into());
        }
        let fnt = u32le(&datos, 0x40) as usize;
        let fat = u32le(&datos, 0x48) as usize;
        let n_archivos = u32le(&datos, 0x4C) as usize / 8;
        if fnt >= datos.len() || fat + n_archivos * 8 > datos.len() {
            return Err(crate::i18n::tx("La tabla de archivos de la ROM no es válida.", "The ROM's file table is not valid.").into());
        }
        let mut r = Nds { datos, fnt, fat, n_archivos, rutas: HashMap::new() };
        r.recorrer(0xF000, String::new(), 0)?;
        Ok(r)
    }

    fn recorrer(&mut self, dir: u16, prefijo: String, nivel: u32) -> Result<(), String> {
        if nivel > 32 {
            return Err("FNT".into());
        }
        let base = self.fnt + (dir as usize & 0xFFF) * 8;
        let mut off = self.fnt + u32le(&self.datos, base) as usize;
        let mut id = u16le(&self.datos, base + 4) as usize;
        loop {
            let b = *self.datos.get(off).ok_or("FNT")?;
            off += 1;
            if b == 0 {
                break;
            }
            let n = (b & 0x7F) as usize;
            let nombre: String = self.datos[off..off + n].iter().map(|&c| c as char).collect();
            off += n;
            if b & 0x80 != 0 {
                let sub = u16le(&self.datos, off);
                off += 2;
                self.recorrer(sub, format!("{prefijo}{nombre}/"), nivel + 1)?;
            } else {
                self.rutas.insert(format!("{prefijo}{nombre}"), id);
                id += 1;
            }
        }
        Ok(())
    }

    /// Código de juego de la cabecera (por ejemplo IREO, IRES, IMWE).
    pub fn codigo(&self) -> String {
        self.datos[0xC..0x10].iter().map(|&c| c as char).collect()
    }

    fn entrada(&self, id: usize) -> (usize, usize) {
        (u32le(&self.datos, self.fat + id * 8) as usize, u32le(&self.datos, self.fat + id * 8 + 4) as usize)
    }

    pub fn archivo(&self, ruta: &str) -> Result<&[u8], String> {
        let id = *self.rutas.get(ruta).ok_or_else(|| format!("{}: {ruta}", crate::i18n::tx("Falta en la ROM", "Missing in the ROM")))?;
        let (s, e) = self.entrada(id);
        self.datos.get(s..e).ok_or_else(|| format!("{ruta}: FAT"))
    }

    /// Zonas ocupadas de la ROM (archivos, binarios, icono...), ordenadas.
    fn zonas(&self, salvo: usize) -> Vec<(usize, usize)> {
        let d = &self.datos;
        let mut r = vec![(0usize, 0x8000usize)];
        for id in 0..self.n_archivos {
            if id == salvo {
                continue;
            }
            let (s, e) = self.entrada(id);
            if e > s {
                r.push((s, e));
            }
        }
        for (o, l) in [(0x20, 0x2C), (0x30, 0x3C), (0x40, 0x44), (0x48, 0x4C), (0x50, 0x54), (0x58, 0x5C), (0x1C0, 0x1CC), (0x1D0, 0x1DC)] {
            let a = u32le(d, o) as usize;
            let n = u32le(d, l) as usize;
            if a != 0 && n != 0 {
                r.push((a, a + n));
            }
        }
        let icono = u32le(d, 0x68) as usize;
        if icono != 0 {
            r.push((icono, icono + 0x2400));
        }
        r.sort();
        r
    }

    /// Fin de la zona que se lee en modo DS (lo de después es solo de DSi).
    fn limite_ntr(&self) -> usize {
        let v = u16le(&self.datos, 0x90) as usize;
        if v != 0 { (v << 19).min(self.datos.len()) } else { self.datos.len() }
    }

    /// Sustituye un archivo: en su sitio si cabe, si no en el primer hueco libre.
    pub fn reemplazar(&mut self, ruta: &str, nuevo: &[u8]) -> Result<(), String> {
        let id = *self.rutas.get(ruta).ok_or_else(|| format!("{ruta}?"))?;
        let (s, e) = self.entrada(id);
        let zonas = self.zonas(id);
        let lim = self.limite_ntr();
        let tam = nuevo.len();
        let siguiente = zonas.iter().map(|z| z.0).filter(|&z| z >= s).min().unwrap_or(lim).min(lim);
        let solapa = zonas.iter().any(|&(zs, ze)| zs < s && s < ze);
        let destino = if s + tam <= siguiente && !solapa {
            s
        } else {
            let mut fin_previo = 0usize;
            let mut sitio = None;
            for &(zs, ze) in zonas.iter().chain(std::iter::once(&(lim, lim))) {
                let ini = (fin_previo + 0x1FF) & !0x1FF;
                if zs >= ini && zs - ini >= tam && ini + tam <= lim {
                    sitio = Some(ini);
                    break;
                }
                fin_previo = fin_previo.max(ze);
            }
            let sitio = sitio.ok_or_else(|| format!("{} ({ruta}, {tam} bytes)", crate::i18n::tx("No queda sitio libre en la ROM", "There's no free space left in the ROM")))?;
            for b in &mut self.datos[s..e] {
                *b = 0xFF;
            }
            sitio
        };
        self.datos[destino..destino + tam].copy_from_slice(nuevo);
        put32(&mut self.datos, self.fat + id * 8, destino as u32);
        put32(&mut self.datos, self.fat + id * 8 + 4, (destino + tam) as u32);
        let usado = (u32le(&self.datos, 0x80) as usize).max(destino + tam);
        put32(&mut self.datos, 0x80, usado as u32);
        Ok(())
    }

    /// Recalcula el CRC de la cabecera; llamar antes de guardar.
    pub fn finalizar(&mut self) {
        let c = crc16(&self.datos[..0x15E]);
        self.datos[0x15E..0x160].copy_from_slice(&c.to_le_bytes());
    }
}

// ---------------------------------------------------------------------------
// NARC
// ---------------------------------------------------------------------------

pub struct Narc {
    pub archivos: Vec<Vec<u8>>,
    btnf: Vec<u8>,
}

impl Narc {
    pub fn leer(d: &[u8]) -> Result<Narc, String> {
        let mal = || "NARC".to_string();
        if d.len() < 16 || &d[..4] != b"NARC" {
            return Err(mal());
        }
        let mut off = u16le(d, 0xC) as usize;
        if d.get(off..off + 4) != Some(b"BTAF") {
            return Err(mal());
        }
        let tam_btaf = u32le(d, off + 4) as usize;
        let n = u16le(d, off + 8) as usize;
        let ent: Vec<(usize, usize)> = (0..n).map(|i| (u32le(d, off + 12 + i * 8) as usize, u32le(d, off + 16 + i * 8) as usize)).collect();
        off += tam_btaf;
        if d.get(off..off + 4) != Some(b"BTNF") {
            return Err(mal());
        }
        let tam_btnf = u32le(d, off + 4) as usize;
        let btnf = d[off + 8..off + tam_btnf].to_vec();
        off += tam_btnf;
        if d.get(off..off + 4) != Some(b"GMIF") {
            return Err(mal());
        }
        let base = off + 8;
        let mut archivos = Vec::with_capacity(n);
        for (s, e) in ent {
            archivos.push(d.get(base + s..base + e).ok_or_else(mal)?.to_vec());
        }
        Ok(Narc { archivos, btnf })
    }

    pub fn escribir(&self) -> Vec<u8> {
        let mut btnf = self.btnf.clone();
        while btnf.len() % 4 != 0 {
            btnf.push(0xFF);
        }
        let mut fat = Vec::new();
        let mut gmif = Vec::new();
        for f in &self.archivos {
            let s = gmif.len() as u32;
            gmif.extend_from_slice(f);
            fat.extend_from_slice(&s.to_le_bytes());
            fat.extend_from_slice(&(s + f.len() as u32).to_le_bytes());
            while gmif.len() % 4 != 0 {
                gmif.push(0xFF);
            }
        }
        let tam_btaf = 12 + fat.len();
        let tam_btnf = 8 + btnf.len();
        let tam_gmif = 8 + gmif.len();
        let total = 16 + tam_btaf + tam_btnf + tam_gmif;
        let mut o = Vec::with_capacity(total);
        o.extend_from_slice(b"NARC");
        o.extend_from_slice(&0xFFFEu16.to_le_bytes());
        o.extend_from_slice(&0x0100u16.to_le_bytes());
        o.extend_from_slice(&(total as u32).to_le_bytes());
        o.extend_from_slice(&16u16.to_le_bytes());
        o.extend_from_slice(&3u16.to_le_bytes());
        o.extend_from_slice(b"BTAF");
        o.extend_from_slice(&(tam_btaf as u32).to_le_bytes());
        o.extend_from_slice(&(self.archivos.len() as u16).to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        o.extend_from_slice(&fat);
        o.extend_from_slice(b"BTNF");
        o.extend_from_slice(&(tam_btnf as u32).to_le_bytes());
        o.extend_from_slice(&btnf);
        o.extend_from_slice(b"GMIF");
        o.extend_from_slice(&(tam_gmif as u32).to_le_bytes());
        o.extend_from_slice(&gmif);
        o
    }
}

// ---------------------------------------------------------------------------
// Textos (solo lectura: nombres de Pokémon, movimientos, entrenadores...)
// ---------------------------------------------------------------------------

fn caracteres(c: &[u16], out: &mut String) {
    let mut i = 0;
    while i < c.len() {
        let x = c[i];
        match x {
            0xFFFF => break,
            0xFFFE => out.push(' '),
            0xF000 => {
                let argc = c.get(i + 2).copied().unwrap_or(0) as usize;
                i += 3 + argc;
                continue;
            }
            0xF100 => {
                // Texto comprimido en 9 bits
                let mut bits: u32 = 0;
                let mut nb = 0;
                let mut dec = Vec::new();
                'fuera: for &w in &c[i + 1..] {
                    bits |= (w as u32) << nb;
                    nb += 16;
                    while nb >= 9 {
                        let v = (bits & 0x1FF) as u16;
                        bits >>= 9;
                        nb -= 9;
                        if v == 0x1FF {
                            break 'fuera;
                        }
                        dec.push(v);
                    }
                }
                caracteres(&dec, out);
                break;
            }
            0x246D => out.push('♂'),
            0x246E => out.push('♀'),
            0x2486 | 0x2487 => {
                // "PKMN" en dos caracteres
                if x == 0x2486 {
                    out.push_str("PKMN");
                }
            }
            _ => {
                if let Some(ch) = char::from_u32(x as u32) {
                    if !ch.is_control() {
                        out.push(ch);
                    }
                }
            }
        }
        i += 1;
    }
}

/// Primera sección de un archivo de texto de a/0/0/2 o a/0/0/3.
pub fn textos(d: &[u8]) -> Vec<String> {
    if d.len() < 16 {
        return Vec::new();
    }
    let n_ent = u16le(d, 2) as usize;
    let so = u32le(d, 12) as usize;
    let mut v = Vec::with_capacity(n_ent);
    for i in 0..n_ent {
        let p = so + 4 + i * 8;
        if p + 8 > d.len() {
            break;
        }
        let eo = u32le(d, p) as usize;
        let ln = u16le(d, p + 4) as usize;
        let ini = so + eo;
        if ini + ln * 2 > d.len() {
            v.push(String::new());
            continue;
        }
        let enc: Vec<u16> = (0..ln).map(|j| u16le(d, ini + j * 2)).collect();
        let mut dec = vec![0u16; ln];
        if ln > 0 {
            let mut clave = enc[ln - 1] ^ 0xFFFF;
            for j in (0..ln).rev() {
                dec[j] = enc[j] ^ clave;
                clave = (clave >> 3) | (clave << 13);
            }
        }
        let mut s = String::new();
        caracteres(&dec, &mut s);
        v.push(s.trim().to_string());
    }
    v
}
