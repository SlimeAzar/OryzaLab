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
    /// Puede quedar más allá del final del archivo si la ROM está recortada:
    /// al escribir ahí se amplía (ver `poner`).
    fn limite_ntr(&self) -> usize {
        const MAX: usize = 0x2000_0000; // 512 MB, la tarjeta más grande
        let v = u16le(&self.datos, 0x90) as usize;
        if v != 0 { (v << 19).min(MAX) } else { MAX }
    }

    /// Copia `d` en `o`, ampliando el archivo si se acaba antes.
    fn poner(&mut self, o: usize, d: &[u8]) {
        let fin = o + d.len();
        if fin > self.datos.len() {
            self.datos.resize(fin.next_multiple_of(0x200), 0xFF);
        }
        self.datos[o..fin].copy_from_slice(d);
    }

    /// Sustituye un archivo: en su sitio si cabe, si no en el primer hueco libre.
    pub fn reemplazar(&mut self, ruta: &str, nuevo: &[u8]) -> Result<(), String> {
        let id = *self.rutas.get(ruta).ok_or_else(|| format!("{ruta}?"))?;
        self.reemplazar_id(id, nuevo, ruta)
    }

    /// Primer hueco libre (alineado) de `tam` bytes por debajo del límite DS.
    fn hueco(&self, zonas: &[(usize, usize)], tam: usize, alin: usize) -> Option<usize> {
        let lim = self.limite_ntr();
        let mut fin_previo = 0usize;
        for &(zs, ze) in zonas.iter().chain(std::iter::once(&(lim, lim))) {
            let ini = (fin_previo + alin - 1) & !(alin - 1);
            if zs >= ini && zs - ini >= tam && ini + tam <= lim {
                return Some(ini);
            }
            fin_previo = fin_previo.max(ze);
        }
        None
    }

    // --- ARM9 y overlays (comprimidos con BLZ) ---

    /// Dirección del bloque de parámetros del arm9 (antes de la marca nitrocode).
    fn params_arm9(a9: &[u8]) -> Option<usize> {
        let marca = [0x21, 0x06, 0xC0, 0xDE, 0xDE, 0xC0, 0x06, 0x21];
        let i = a9.windows(8).position(|w| w == marca)?;
        i.checked_sub(0x1C)
    }

    /// ARM9 descomprimido.
    pub fn arm9(&self) -> Result<Vec<u8>, String> {
        let o = u32le(&self.datos, 0x20) as usize;
        let ram = u32le(&self.datos, 0x28) as usize;
        let n = u32le(&self.datos, 0x2C) as usize;
        let a9 = self.datos.get(o..o + n).ok_or("ARM9")?;
        let Some(p) = Self::params_arm9(a9) else { return Ok(a9.to_vec()) };
        let fin = u32le(a9, p + 0x14) as usize;
        if fin == 0 {
            return Ok(a9.to_vec());
        }
        let clen = fin.checked_sub(ram).filter(|&c| c <= n).ok_or("ARM9")?;
        let mut r = blz_descomprimir(&a9[..clen])?;
        r.extend_from_slice(&a9[clen..]);
        let p2 = Self::params_arm9(&r).ok_or("ARM9")?;
        put32(&mut r, p2 + 0x14, 0);
        Ok(r)
    }

    /// Guarda el ARM9 (descomprimido): se vuelve a comprimir y se coloca en su
    /// sitio si cabe o en un hueco libre.
    pub fn escribir_arm9(&mut self, a9: &[u8]) -> Result<(), String> {
        let ram = u32le(&self.datos, 0x28);
        let p = Self::params_arm9(a9).ok_or("ARM9")?;
        let mut c = blz_comprimir(a9, 0x4000);
        // El final de la parte comprimida va en los parámetros (en la parte sin comprimir)
        let fin = ram + c.len() as u32;
        put32(&mut c, p + 0x14, fin);
        let o = u32le(&self.datos, 0x20) as usize;
        let n = u32le(&self.datos, 0x2C) as usize;
        let mut zonas: Vec<(usize, usize)> = self.zonas(usize::MAX).into_iter().filter(|&z| z != (o, o + n)).collect();
        zonas.sort();
        let siguiente = zonas.iter().map(|z| z.0).filter(|&z| z >= o).min().unwrap_or(usize::MAX).min(self.limite_ntr());
        let destino = if o + c.len() <= siguiente {
            o
        } else {
            self.hueco(&zonas, c.len(), 0x1000).ok_or_else(|| crate::i18n::tx("No queda sitio libre en la ROM (ARM9)", "There's no free space left in the ROM (ARM9)").to_string())?
        };
        if destino != o {
            for b in &mut self.datos[o..o + n] {
                *b = 0xFF;
            }
        }
        self.poner(destino, &c);
        put32(&mut self.datos, 0x20, destino as u32);
        put32(&mut self.datos, 0x2C, c.len() as u32);
        let usado = (u32le(&self.datos, 0x80) as usize).max(destino + c.len());
        put32(&mut self.datos, 0x80, usado as u32);
        Ok(())
    }

    fn entrada_overlay(&self, num: u32) -> Option<usize> {
        let o = u32le(&self.datos, 0x50) as usize;
        let n = u32le(&self.datos, 0x54) as usize / 32;
        (0..n).map(|k| o + k * 32).find(|&e| u32le(&self.datos, e) == num)
    }

    /// Overlay del ARM9 descomprimido.
    pub fn overlay(&self, num: u32) -> Result<Vec<u8>, String> {
        let e = self.entrada_overlay(num).ok_or_else(|| format!("overlay {num}?"))?;
        let id = u32le(&self.datos, e + 24) as usize;
        let (s, f) = self.entrada(id);
        let d = self.datos.get(s..f).ok_or("overlay")?;
        if u32le(&self.datos, e + 28) & 0x0100_0000 != 0 {
            blz_descomprimir(d)
        } else {
            Ok(d.to_vec())
        }
    }

    pub fn escribir_overlay(&mut self, num: u32, d: &[u8]) -> Result<(), String> {
        let e = self.entrada_overlay(num).ok_or_else(|| format!("overlay {num}?"))?;
        let id = u32le(&self.datos, e + 24) as usize;
        let flags = u32le(&self.datos, e + 28);
        let comprimido = flags & 0x0100_0000 != 0;
        let nuevo = if comprimido { blz_comprimir(d, 0) } else { d.to_vec() };
        self.reemplazar_id(id, &nuevo, &format!("overlay {num}"))?;
        let f = (flags & 0xFF00_0000) | (nuevo.len() as u32 & 0x00FF_FFFF);
        put32(&mut self.datos, e + 28, if comprimido { f } else { flags });
        Ok(())
    }

    fn reemplazar_id(&mut self, id: usize, nuevo: &[u8], ruta: &str) -> Result<(), String> {
        let (s, e) = self.entrada(id);
        let zonas = self.zonas(id);
        let lim = self.limite_ntr();
        let tam = nuevo.len();
        let siguiente = zonas.iter().map(|z| z.0).filter(|&z| z >= s).min().unwrap_or(lim).min(lim);
        let solapa = zonas.iter().any(|&(zs, ze)| zs < s && s < ze);
        let destino = if s + tam <= siguiente && !solapa {
            s
        } else {
            let sitio = self.hueco(&zonas, tam, 0x200).ok_or_else(|| format!("{} ({ruta}, {tam} bytes)", crate::i18n::tx("No queda sitio libre en la ROM", "There's no free space left in the ROM")))?;
            for b in &mut self.datos[s..e] {
                *b = 0xFF;
            }
            sitio
        };
        self.poner(destino, nuevo);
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
// Compresión BLZ (la del ARM9 y los overlays): LZ que se lee desde el final
// ---------------------------------------------------------------------------

pub fn blz_descomprimir(d: &[u8]) -> Result<Vec<u8>, String> {
    let mal = || "BLZ".to_string();
    if d.len() < 8 {
        return Ok(d.to_vec());
    }
    let cab = u32le(d, d.len() - 8) as usize;
    let extra = u32le(d, d.len() - 4) as usize;
    if extra == 0 {
        return Ok(d.to_vec());
    }
    let hlen = cab >> 24;
    let clen = cab & 0xFF_FFFF;
    if clen > d.len() || hlen > clen {
        return Err(mal());
    }
    let lim = d.len() - clen;
    let mut buf = d.to_vec();
    buf.resize(d.len() + extra, 0);
    let mut src = d.len() - hlen;
    let mut dst = buf.len();
    while src > lim {
        src -= 1;
        let mut flags = buf[src];
        for _ in 0..8 {
            if src <= lim {
                break;
            }
            if flags & 0x80 == 0 {
                src -= 1;
                dst = dst.checked_sub(1).ok_or_else(mal)?;
                buf[dst] = buf[src];
            } else {
                src = src.checked_sub(2).ok_or_else(mal)?;
                let v = buf[src] as usize | (buf[src + 1] as usize) << 8;
                let n = (v >> 12) + 3;
                let disp = (v & 0xFFF) + 3;
                for _ in 0..n {
                    dst = dst.checked_sub(1).ok_or_else(mal)?;
                    buf[dst] = *buf.get(dst + disp).ok_or_else(mal)?;
                }
            }
            flags <<= 1;
        }
    }
    Ok(buf)
}

/// Comprime con BLZ dejando sin comprimir al menos los `crudo_min` primeros
/// bytes (el ARM9 necesita sus primeros 0x4000 bytes tal cual).
pub fn blz_comprimir(d: &[u8], crudo_min: usize) -> Vec<u8> {
    let n = d.len();
    // Se trabaja con los datos al revés: así es un LZ normal hacia delante
    let r: Vec<u8> = d.iter().rev().copied().collect();
    let max_u = n.saturating_sub(crudo_min);
    // Fichas: (salida producida, bytes comprimidos) acumulados
    let mut flujo: Vec<u8> = Vec::with_capacity(n);
    let mut fichas: Vec<(usize, usize)> = Vec::new(); // (u, c) tras cada ficha
    let mut cabeza: Vec<i32> = vec![-1; 1 << 16];
    let mut previo: Vec<i32> = vec![-1; n];
    let clave = |i: usize| ((r[i] as usize) << 8 ^ (r[i + 1] as usize) << 4 ^ r[i + 2] as usize) & 0xFFFF;
    let insertar = |i: usize, cabeza: &mut Vec<i32>, previo: &mut Vec<i32>| {
        if i + 2 < n {
            let k = clave(i);
            previo[i] = cabeza[k];
            cabeza[k] = i as i32;
        }
    };
    let mut i = 0usize;
    let mut pos_flag = 0usize;
    let mut bit = 8;
    while i < max_u {
        if bit == 8 {
            pos_flag = flujo.len();
            flujo.push(0);
            bit = 0;
        }
        // Mejor coincidencia a distancia 3..=0x1002, longitud 3..=18
        let mut mejor_l = 0usize;
        let mut mejor_d = 0usize;
        if i + 3 <= max_u {
            let mut c = cabeza[clave(i)];
            let mut intentos = 0;
            while c >= 0 && intentos < 256 {
                let j = c as usize;
                let dist = i - j;
                if dist > 0x1002 {
                    break;
                }
                if dist >= 3 {
                    let mut l = 0;
                    while l < 18 && i + l < max_u && r[j + l] == r[i + l] {
                        l += 1;
                    }
                    if l > mejor_l {
                        mejor_l = l;
                        mejor_d = dist;
                        if l == 18 {
                            break;
                        }
                    }
                }
                c = previo[j];
                intentos += 1;
            }
        }
        if mejor_l >= 3 {
            let v = ((mejor_l - 3) << 12) | (mejor_d - 3);
            flujo[pos_flag] |= 0x80 >> bit;
            flujo.push((v >> 8) as u8);
            flujo.push(v as u8);
            for k in 0..mejor_l {
                insertar(i + k, &mut cabeza, &mut previo);
            }
            i += mejor_l;
        } else {
            flujo.push(r[i]);
            insertar(i, &mut cabeza, &mut previo);
            i += 1;
        }
        bit += 1;
        fichas.push((i, flujo.len()));
    }
    // Hasta qué ficha comprimir: que ahorre y que al descomprimir en el sitio
    // la salida nunca pise lo que queda por leer
    let mut mejor_t = 0usize;
    let mut min_dif: isize = 0; // mín. de (c_j - u_j) sobre las fichas previas
    for (t, &(u, c)) in fichas.iter().enumerate() {
        let dif = c as isize - u as isize;
        if dif <= min_dif && u > c {
            mejor_t = t + 1;
        }
        min_dif = min_dif.min(dif);
    }
    if mejor_t == 0 {
        return d.to_vec();
    }
    let (u, c) = fichas[mejor_t - 1];
    let crudo = n - u;
    let mut out = d[..crudo].to_vec();
    out.extend(flujo[..c].iter().rev());
    let mut pad = 0;
    while (out.len() + pad) % 4 != 0 {
        pad += 1;
    }
    out.extend(std::iter::repeat_n(0xFF, pad));
    let hlen = 8 + pad;
    let clen = c + hlen;
    out.extend_from_slice(&(((hlen as u32) << 24) | clen as u32).to_le_bytes());
    let total = out.len() + 4;
    out.extend_from_slice(&((n - total) as u32).to_le_bytes());
    out
}

/// Descomprime LZ77 de la DS (tipos 0x10 y 0x11), como los gráficos.
pub fn lz_descomprimir(d: &[u8]) -> Option<Vec<u8>> {
    if d.len() < 4 || !(d[0] == 0x10 || d[0] == 0x11) {
        return None;
    }
    let tipo = d[0];
    let mut tam = (u32le(d, 0) >> 8) as usize;
    let mut p = 4;
    if tam == 0 {
        tam = u32le(d, 4) as usize;
        p = 8;
    }
    let mut out: Vec<u8> = Vec::with_capacity(tam);
    while out.len() < tam {
        let flags = *d.get(p)?;
        p += 1;
        for b in 0..8 {
            if out.len() >= tam {
                break;
            }
            if flags & (0x80 >> b) == 0 {
                out.push(*d.get(p)?);
                p += 1;
                continue;
            }
            let (n, disp) = if tipo == 0x10 {
                let (a, c) = (*d.get(p)? as usize, *d.get(p + 1)? as usize);
                p += 2;
                ((a >> 4) + 3, ((a & 0xF) << 8 | c) + 1)
            } else {
                let a = *d.get(p)? as usize;
                match a >> 4 {
                    0 => {
                        let (b1, b2) = (*d.get(p + 1)? as usize, *d.get(p + 2)? as usize);
                        p += 3;
                        (((a & 0xF) << 4 | b1 >> 4) + 0x11, ((b1 & 0xF) << 8 | b2) + 1)
                    }
                    1 => {
                        let (b1, b2, b3) = (*d.get(p + 1)? as usize, *d.get(p + 2)? as usize, *d.get(p + 3)? as usize);
                        p += 4;
                        (((a & 0xF) << 12 | b1 << 4 | b2 >> 4) + 0x111, ((b2 & 0xF) << 8 | b3) + 1)
                    }
                    _ => {
                        let b1 = *d.get(p + 1)? as usize;
                        p += 2;
                        ((a >> 4) + 1, ((a & 0xF) << 8 | b1) + 1)
                    }
                }
            };
            for _ in 0..n {
                let x = *out.get(out.len().checked_sub(disp)?)?;
                out.push(x);
            }
        }
    }
    out.truncate(tam);
    Some(out)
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

/// Cadenas de la primera sección de un archivo de texto, descifradas pero sin
/// convertir (para copiarlas tal cual de un archivo a otro).
pub fn textos_crudos(d: &[u8]) -> Option<Vec<Vec<u16>>> {
    if d.len() < 16 || u16le(d, 0) != 1 {
        return None;
    }
    let n_ent = u16le(d, 2) as usize;
    let so = u32le(d, 12) as usize;
    let mut v = Vec::with_capacity(n_ent);
    for i in 0..n_ent {
        let p = so + 4 + i * 8;
        let eo = u32le(d, p) as usize;
        let ln = u16le(d, p + 4) as usize;
        let ini = so + eo;
        if ini + ln * 2 > d.len() {
            return None;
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
        v.push(dec);
    }
    Some(v)
}

/// Vuelve a montar un archivo de texto de una sección con las cadenas dadas
/// (cada una debe acabar en 0xFFFF).
pub fn escribir_textos(orig: &[u8], cadenas: &[Vec<u16>]) -> Vec<u8> {
    let so = u32le(orig, 12) as usize;
    let n = cadenas.len();
    let mut datos: Vec<u8> = Vec::new();
    let mut tabla: Vec<u8> = Vec::new();
    let base = 4 + n * 8;
    for (i, c) in cadenas.iter().enumerate() {
        let off = base + datos.len();
        let unk = if i < u16le(orig, 2) as usize { u16le(orig, so + 4 + i * 8 + 6) } else { 0 };
        tabla.extend_from_slice(&(off as u32).to_le_bytes());
        tabla.extend_from_slice(&(c.len() as u16).to_le_bytes());
        tabla.extend_from_slice(&unk.to_le_bytes());
        let mut clave: u16 = 0x7C89u16.wrapping_add((i as u16).wrapping_mul(0x2983));
        for &x in c {
            datos.extend_from_slice(&(x ^ clave).to_le_bytes());
            clave = (clave << 3) | (clave >> 13);
        }
    }
    while (4 + tabla.len() + datos.len()) % 4 != 0 {
        datos.extend_from_slice(&[0, 0]);
    }
    let tam_sec = 4 + tabla.len() + datos.len();
    let mut o = Vec::with_capacity(16 + tam_sec);
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&(n as u16).to_le_bytes());
    o.extend_from_slice(&(tam_sec as u32).to_le_bytes());
    o.extend_from_slice(&u32le(orig, 8).to_le_bytes());
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&(tam_sec as u32).to_le_bytes());
    o.extend_from_slice(&tabla);
    o.extend_from_slice(&datos);
    o
}
