//! Formato PK5 (Pokémon de 5.ª generación) con la ampliación de Boundless.
//!
//! - 136 bytes en caja, 220 en el equipo (estadísticas calculadas al final).
//! - 0x08..0x88: 4 bloques de 32 bytes barajados según el PID y cifrados con
//!   un generador lineal sembrado con la suma de comprobación.
//! - 0x88..0xDC (solo equipo): cifrado con el PID como semilla.
//! - Boundless: habilidades > 255 → byte bajo en 0x15, byte alto en 0x43 y la
//!   marca `42 32 41 01` en 0x44..0x47 (visto en su código ARM9, 0x01FFA300).

use crate::datos::Datos;

pub const TAM_CAJA: usize = 136;
pub const TAM_EQUIPO: usize = 220;

/// Orden de los bloques A, B, C, D según ((PID >> 13) & 31) % 24.
const ORDEN: [[usize; 4]; 24] = [
    [0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3], [0, 3, 1, 2], [0, 2, 3, 1], [0, 3, 2, 1],
    [1, 0, 2, 3], [1, 0, 3, 2], [2, 0, 1, 3], [3, 0, 1, 2], [2, 0, 3, 1], [3, 0, 2, 1],
    [1, 2, 0, 3], [1, 3, 0, 2], [2, 1, 0, 3], [3, 1, 0, 2], [2, 3, 0, 1], [3, 2, 0, 1],
    [1, 2, 3, 0], [1, 3, 2, 0], [2, 1, 3, 0], [3, 1, 2, 0], [2, 3, 1, 0], [3, 2, 1, 0],
];

const MARCA_HAB: [u8; 4] = [0x42, 0x32, 0x41, 0x01];

/// Orden en que se muestran las estadísticas (PS, Ata, Def, AtE, DfE, Vel)
/// expresado como índice en el orden interno (PS, Ata, Def, Vel, AtE, DfE).
pub const ORDEN_VISUAL: [usize; 6] = [0, 1, 2, 4, 5, 3];

fn prng_xor(buf: &mut [u8], mut semilla: u32) {
    for c in buf.chunks_exact_mut(2) {
        semilla = semilla.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
        let w = u16::from_le_bytes([c[0], c[1]]) ^ (semilla >> 16) as u16;
        c.copy_from_slice(&w.to_le_bytes());
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Pk5 {
    /// Datos descifrados y en orden (A, B, C, D, estadísticas de equipo).
    pub d: [u8; TAM_EQUIPO],
}

impl Default for Pk5 {
    fn default() -> Self {
        Pk5 { d: [0; TAM_EQUIPO] }
    }
}

impl std::fmt::Debug for Pk5 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pk5(especie {}, nivel {}, mote {:?})", self.especie(), self.nivel_equipo(), self.mote())
    }
}

impl Pk5 {
    // ------------------------------------------------------------------
    // Cifrado
    // ------------------------------------------------------------------

    /// Descifra 136 o 220 bytes. Devuelve también si la suma cuadra.
    pub fn descifrar(raw: &[u8]) -> (Pk5, bool) {
        let mut d = [0u8; TAM_EQUIPO];
        let n = raw.len().min(TAM_EQUIPO);
        d[..n].copy_from_slice(&raw[..n]);
        let pid = u32::from_le_bytes([d[0], d[1], d[2], d[3]]);
        let chk = u16::from_le_bytes([d[6], d[7]]);
        prng_xor(&mut d[8..TAM_CAJA], chk as u32);
        let ord = ORDEN[(((pid >> 13) & 31) % 24) as usize];
        let mut bloques = [0u8; 128];
        for (i, &p) in ord.iter().enumerate() {
            bloques[i * 32..i * 32 + 32].copy_from_slice(&d[8 + p * 32..8 + p * 32 + 32]);
        }
        d[8..TAM_CAJA].copy_from_slice(&bloques);
        if n > TAM_CAJA {
            prng_xor(&mut d[TAM_CAJA..TAM_EQUIPO], pid);
        }
        let pk = Pk5 { d };
        let ok = pk.calcular_suma() == chk;
        (pk, ok)
    }

    /// Cifra para guardar (136 bytes en caja, 220 en el equipo).
    pub fn cifrar(&self, equipo: bool) -> Vec<u8> {
        let mut d = self.d;
        let chk = self.calcular_suma();
        d[6..8].copy_from_slice(&chk.to_le_bytes());
        let pid = self.pid();
        let ord = ORDEN[(((pid >> 13) & 31) % 24) as usize];
        let mut out = d;
        for (i, &p) in ord.iter().enumerate() {
            out[8 + p * 32..8 + p * 32 + 32].copy_from_slice(&d[8 + i * 32..8 + i * 32 + 32]);
        }
        prng_xor(&mut out[8..TAM_CAJA], chk as u32);
        if equipo {
            prng_xor(&mut out[TAM_CAJA..TAM_EQUIPO], pid);
            out.to_vec()
        } else {
            out[..TAM_CAJA].to_vec()
        }
    }

    pub fn calcular_suma(&self) -> u16 {
        self.d[8..TAM_CAJA]
            .chunks_exact(2)
            .fold(0u16, |s, c| s.wrapping_add(u16::from_le_bytes([c[0], c[1]])))
    }

    pub fn vacio(&self) -> bool {
        self.especie() == 0
    }

    // ------------------------------------------------------------------
    // Acceso a bytes
    // ------------------------------------------------------------------
    fn u16_(&self, o: usize) -> u16 {
        u16::from_le_bytes([self.d[o], self.d[o + 1]])
    }
    fn set_u16(&mut self, o: usize, v: u16) {
        self.d[o..o + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn u32_(&self, o: usize) -> u32 {
        u32::from_le_bytes([self.d[o], self.d[o + 1], self.d[o + 2], self.d[o + 3]])
    }
    fn set_u32(&mut self, o: usize, v: u32) {
        self.d[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }

    // ------------------------------------------------------------------
    // Campos
    // ------------------------------------------------------------------
    pub fn pid(&self) -> u32 { self.u32_(0x00) }
    pub fn set_pid(&mut self, v: u32) { self.set_u32(0x00, v) }
    pub fn especie(&self) -> u16 { self.u16_(0x08) }
    pub fn set_especie(&mut self, v: u16) { self.set_u16(0x08, v) }
    pub fn objeto(&self) -> u16 { self.u16_(0x0A) }
    pub fn set_objeto(&mut self, v: u16) { self.set_u16(0x0A, v) }
    pub fn tid(&self) -> u16 { self.u16_(0x0C) }
    pub fn set_tid(&mut self, v: u16) { self.set_u16(0x0C, v) }
    pub fn sid(&self) -> u16 { self.u16_(0x0E) }
    pub fn set_sid(&mut self, v: u16) { self.set_u16(0x0E, v) }
    pub fn exp(&self) -> u32 { self.u32_(0x10) }
    pub fn set_exp(&mut self, v: u32) { self.set_u32(0x10, v) }
    pub fn amistad(&self) -> u8 { self.d[0x14] }
    pub fn set_amistad(&mut self, v: u8) { self.d[0x14] = v }
    pub fn idioma(&self) -> u8 { self.d[0x17] }
    pub fn set_idioma(&mut self, v: u8) { self.d[0x17] = v }

    /// Habilidad con la ampliación de Boundless (hasta 65535).
    pub fn habilidad(&self) -> u16 {
        let bajo = self.d[0x15] as u16;
        if self.d[0x44..0x48] == MARCA_HAB {
            bajo | ((self.d[0x43] as u16) << 8)
        } else {
            bajo
        }
    }

    /// Igual que el juego (0x01FFA300): byte bajo siempre; si la habilidad
    /// pasa de 255 escribe el byte alto y la marca; si no, borra la marca.
    pub fn set_habilidad(&mut self, h: u16) {
        self.d[0x15] = h as u8;
        if h > 0xFF {
            self.d[0x43] = (h >> 8) as u8;
            self.d[0x44..0x48].copy_from_slice(&MARCA_HAB);
        } else if self.d[0x44..0x48] == MARCA_HAB {
            self.d[0x43..0x48].fill(0);
        }
    }

    /// EVs en orden interno (PS, Ata, Def, Vel, AtE, DfE).
    pub fn ev(&self, i: usize) -> u8 { self.d[0x18 + i] }
    pub fn set_ev(&mut self, i: usize, v: u8) { self.d[0x18 + i] = v }

    /// Marcas (círculo, triángulo, cuadrado, corazón, estrella, rombo)
    pub fn marcas(&self) -> u8 { self.d[0x16] }
    pub fn set_marcas(&mut self, v: u8) { self.d[0x16] = v }
    /// Estadísticas de concurso: Carisma, Belleza, Dulzura, Ingenio, Dureza, Brillo
    pub fn concurso(&self, i: usize) -> u8 { self.d[0x1E + i] }
    pub fn set_concurso(&mut self, i: usize, v: u8) { self.d[0x1E + i] = v }

    pub fn movimiento(&self, i: usize) -> u16 { self.u16_(0x28 + i * 2) }
    pub fn set_movimiento(&mut self, i: usize, v: u16) { self.set_u16(0x28 + i * 2, v) }
    pub fn pp(&self, i: usize) -> u8 { self.d[0x30 + i] }
    pub fn set_pp(&mut self, i: usize, v: u8) { self.d[0x30 + i] = v }
    pub fn pp_up(&self, i: usize) -> u8 { self.d[0x34 + i] }
    pub fn set_pp_up(&mut self, i: usize, v: u8) { self.d[0x34 + i] = v.min(3) }

    fn iv32(&self) -> u32 { self.u32_(0x38) }
    fn set_iv32(&mut self, v: u32) { self.set_u32(0x38, v) }
    /// IVs en orden interno (PS, Ata, Def, Vel, AtE, DfE).
    pub fn iv(&self, i: usize) -> u8 { ((self.iv32() >> (5 * i)) & 31) as u8 }
    pub fn set_iv(&mut self, i: usize, v: u8) {
        let m = 31u32 << (5 * i);
        let n = (self.iv32() & !m) | (((v.min(31)) as u32) << (5 * i));
        self.set_iv32(n);
    }
    pub fn es_huevo(&self) -> bool { self.iv32() & (1 << 30) != 0 }
    pub fn set_huevo(&mut self, v: bool) {
        let n = if v { self.iv32() | (1 << 30) } else { self.iv32() & !(1 << 30) };
        self.set_iv32(n);
    }
    pub fn tiene_mote(&self) -> bool { self.iv32() & (1 << 31) != 0 }
    pub fn set_tiene_mote(&mut self, v: bool) {
        let n = if v { self.iv32() | (1 << 31) } else { self.iv32() & !(1 << 31) };
        self.set_iv32(n);
    }

    pub fn encuentro_fatidico(&self) -> bool { self.d[0x40] & 1 != 0 }
    /// Sexo: 0 macho, 1 hembra, 2 sin sexo
    pub fn sexo(&self) -> u8 {
        if self.d[0x40] & 4 != 0 { 2 } else if self.d[0x40] & 2 != 0 { 1 } else { 0 }
    }
    pub fn set_sexo(&mut self, s: u8) {
        self.d[0x40] &= !0x06;
        self.d[0x40] |= match s { 1 => 2, 2 => 4, _ => 0 };
    }
    pub fn forma(&self) -> u8 { self.d[0x40] >> 3 }
    pub fn set_forma(&mut self, f: u8) { self.d[0x40] = (self.d[0x40] & 7) | (f.min(31) << 3) }
    pub fn naturaleza(&self) -> u8 { self.d[0x41] }
    pub fn set_naturaleza(&mut self, v: u8) { self.d[0x41] = v }
    pub fn habilidad_oculta(&self) -> bool { self.d[0x42] & 1 != 0 }
    pub fn set_habilidad_oculta(&mut self, v: bool) {
        if v { self.d[0x42] |= 1 } else { self.d[0x42] &= !1 }
    }

    pub fn mote(&self) -> String { leer_texto(&self.d[0x48..0x5E]) }
    pub fn set_mote(&mut self, s: &str) { escribir_texto(&mut self.d[0x48..0x5E], s, 10) }
    pub fn version(&self) -> u8 { self.d[0x5F] }
    pub fn set_version(&mut self, v: u8) { self.d[0x5F] = v }
    pub fn nombre_eo(&self) -> String { leer_texto(&self.d[0x68..0x78]) }
    pub fn set_nombre_eo(&mut self, s: &str) { escribir_texto(&mut self.d[0x68..0x78], s, 7) }
    pub fn fecha_encuentro(&self) -> [u8; 3] { [self.d[0x7B], self.d[0x7C], self.d[0x7D]] }
    pub fn set_fecha_encuentro(&mut self, f: [u8; 3]) { self.d[0x7B..0x7E].copy_from_slice(&f) }
    pub fn fecha_huevo(&self) -> [u8; 3] { [self.d[0x78], self.d[0x79], self.d[0x7A]] }
    pub fn set_fecha_huevo(&mut self, f: [u8; 3]) { self.d[0x78..0x7B].copy_from_slice(&f) }
    pub fn lugar_huevo(&self) -> u16 { self.u16_(0x7E) }
    pub fn set_lugar_huevo(&mut self, v: u16) { self.set_u16(0x7E, v) }
    pub fn tipo_encuentro(&self) -> u8 { self.d[0x85] }
    pub fn set_tipo_encuentro(&mut self, v: u8) { self.d[0x85] = v }
    pub fn lugar_encuentro(&self) -> u16 { self.u16_(0x80) }
    pub fn set_lugar_encuentro(&mut self, v: u16) { self.set_u16(0x80, v) }
    pub fn pokerus(&self) -> u8 { self.d[0x82] }
    pub fn set_pokerus(&mut self, v: u8) { self.d[0x82] = v }
    pub fn ball(&self) -> u8 { self.d[0x83] }
    pub fn set_ball(&mut self, v: u8) { self.d[0x83] = v }
    pub fn nivel_encuentro(&self) -> u8 { self.d[0x84] & 0x7F }
    pub fn set_nivel_encuentro(&mut self, v: u8) { self.d[0x84] = (self.d[0x84] & 0x80) | (v & 0x7F) }
    pub fn eo_mujer(&self) -> bool { self.d[0x84] & 0x80 != 0 }
    pub fn set_eo_mujer(&mut self, v: bool) {
        if v { self.d[0x84] |= 0x80 } else { self.d[0x84] &= 0x7F }
    }

    // Parte de equipo
    pub fn nivel_equipo(&self) -> u8 { self.d[0x8C] }
    pub fn ps_actuales(&self) -> u16 { self.u16_(0x8E) }
    pub fn estadistica_equipo(&self, i: usize) -> u16 { self.u16_(0x90 + i * 2) }

    // ------------------------------------------------------------------
    // Utilidades
    // ------------------------------------------------------------------
    pub fn valor_shiny(&self) -> u16 {
        let p = self.pid();
        self.tid() ^ self.sid() ^ (p >> 16) as u16 ^ (p & 0xFFFF) as u16
    }
    pub fn es_shiny(&self) -> bool { self.valor_shiny() < 8 }

    /// Cambia la mitad alta del PID para hacerlo (o dejar de hacerlo) shiny.
    pub fn set_shiny(&mut self, v: bool) {
        if v == self.es_shiny() {
            return;
        }
        let p = self.pid();
        let bajo = (p & 0xFFFF) as u16;
        let alto = if v {
            self.tid() ^ self.sid() ^ bajo
        } else {
            (p >> 16) as u16 ^ 0x8000
        };
        self.set_pid(((alto as u32) << 16) | bajo as u32);
    }

    /// Poder Oculto: (tipo, potencia). Fórmula de 3.ª-5.ª generación con
    /// los IVs en orden PS, Ata, Def, Vel, AtE, DfE.
    pub fn poder_oculto(&self) -> (u8, u8) {
        let mut t = 0u32;
        let mut p = 0u32;
        for i in 0..6 {
            t |= ((self.iv(i) & 1) as u32) << i;
            p |= (((self.iv(i) >> 1) & 1) as u32) << i;
        }
        ((t * 15 / 63 + 1) as u8, (p * 40 / 63 + 30) as u8)
    }

    pub fn pp_maximos(&self, datos: &Datos, i: usize) -> u8 {
        let base = datos.movimiento(self.movimiento(i)).map(|m| m.pp).unwrap_or(0) as u32;
        (base * (5 + self.pp_up(i) as u32) / 5) as u8
    }

    pub fn nivel(&self, datos: &Datos) -> u8 {
        datos.nivel_por_exp(self.especie(), self.exp())
    }

    /// Estadísticas calculadas en orden interno (PS, Ata, Def, Vel, AtE, DfE).
    pub fn calcular_estadisticas(&self, datos: &Datos) -> [u16; 6] {
        let mut st = [0u16; 6];
        let Some(p) = datos.personal(self.especie(), self.forma()) else { return st };
        let nv = self.nivel(datos) as u32;
        let nat = self.naturaleza() as usize % 25;
        let (sube, baja) = (nat / 5, nat % 5);
        for i in 0..6 {
            let base = p.b[i] as u32;
            let n = (2 * base + self.iv(i) as u32 + self.ev(i) as u32 / 4) * nv / 100;
            st[i] = if i == 0 {
                if self.especie() == 292 { 1 } else { (n + nv + 10) as u16 }
            } else {
                let mut v = n + 5;
                if sube != baja {
                    if i - 1 == sube { v = v * 110 / 100 }
                    if i - 1 == baja { v = v * 90 / 100 }
                }
                v as u16
            };
        }
        st
    }

    /// Recalcula nivel y estadísticas de la parte de equipo (y cura).
    pub fn actualizar_equipo(&mut self, datos: &Datos) {
        let st = self.calcular_estadisticas(datos);
        self.d[0x8C] = self.nivel(datos);
        for (i, v) in st.iter().enumerate() {
            self.set_u16(0x90 + i * 2, *v);
        }
        self.set_u16(0x8E, st[0]);
        self.set_u32(0x88, 0); // sin problemas de estado
    }

    /// Sexo que corresponde por el ratio de la especie y el PID.
    pub fn sexo_por_pid(&self, datos: &Datos) -> u8 {
        match datos.personal(self.especie(), self.forma()).map(|p| p.g).unwrap_or(255) {
            255 => 2,
            254 => 1,
            0 => 0,
            r => if ((self.pid() & 0xFF) as u8) < r { 1 } else { 0 },
        }
    }
}

// ----------------------------------------------------------------------
// Texto de 5.ª generación (UTF-16 con 0xFFFF como fin)
// ----------------------------------------------------------------------
pub fn leer_texto(b: &[u8]) -> String {
    let mut s = String::new();
    for c in b.chunks_exact(2) {
        let v = u16::from_le_bytes([c[0], c[1]]);
        if v == 0xFFFF || v == 0 {
            break;
        }
        let ch = match v {
            0x246D => '♂',
            0x246E => '♀',
            _ => char::from_u32(v as u32).unwrap_or('?'),
        };
        s.push(ch);
    }
    s
}

/// Escribe el texto como lo hace el juego: caracteres, 0xFFFF y ceros;
/// el último hueco del campo también queda a 0xFFFF.
pub fn escribir_texto(b: &mut [u8], s: &str, max: usize) {
    b.fill(0);
    let mut i = 0;
    for ch in s.chars().take(max) {
        let v: u16 = match ch {
            '♂' => 0x246D,
            '♀' => 0x246E,
            c if (c as u32) < 0xFFFF => c as u32 as u16,
            _ => '?' as u16,
        };
        b[i * 2..i * 2 + 2].copy_from_slice(&v.to_le_bytes());
        i += 1;
    }
    let n = b.len() / 2;
    if i < n {
        b[i * 2..i * 2 + 2].copy_from_slice(&0xFFFFu16.to_le_bytes());
    }
    b[(n - 1) * 2..n * 2].copy_from_slice(&0xFFFFu16.to_le_bytes());
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cifrado_ida_y_vuelta() {
        let mut p = Pk5::default();
        p.set_pid(0x1234_5678);
        p.set_especie(905);
        p.set_habilidad(283);
        p.set_mote("Gholdengo");
        p.d[0x8C] = 50;
        let raw = p.cifrar(true);
        let (q, ok) = Pk5::descifrar(&raw);
        assert!(ok);
        assert_eq!(q.especie(), 905);
        assert_eq!(q.habilidad(), 283);
        assert_eq!(q.d[0x15], 27);
        assert_eq!(&q.d[0x43..0x48], &[1, 0x42, 0x32, 0x41, 0x01]);
        assert_eq!(q.mote(), "Gholdengo");
        assert_eq!(q.nivel_equipo(), 50);
        let mut r = q.clone();
        r.set_habilidad(65);
        assert_eq!(&r.d[0x43..0x48], &[0; 5]);
        assert_eq!(r.habilidad(), 65);
    }

    #[test]
    fn hueco_vacio_igual_que_el_juego() {
        // El juego guarda los huecos vacíos como un PK5 a cero cifrado
        let raw = Pk5::default().cifrar(false);
        assert_eq!(&raw[..10], &[0; 10]);
        assert_eq!(&raw[10..14], &[0x7e, 0xe9, 0x71, 0x52]);
    }

    #[test]
    fn shiny() {
        let mut p = Pk5::default();
        p.set_tid(52224);
        p.set_sid(0x3982);
        p.set_pid(0xABCD_1234);
        p.set_shiny(true);
        assert!(p.es_shiny());
        assert_eq!(p.pid() & 0xFFFF, 0x1234);
        p.set_shiny(false);
        assert!(!p.es_shiny());
    }
}
