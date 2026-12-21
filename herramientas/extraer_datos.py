"""
extraer_datos.py - Genera los datos que el editor lleva incrustados.

Lee (SIN modificarlos):
  - la ROM de Boundless Black 2 (estadísticas de especies, movimientos,
    objetos, tablas de experiencia e iconos),
  - los textos ya extraídos de Traduccion_ES/extraido/boundless_en_110/a002.json,
  - las traducciones de Traduccion_ES/traduccion/fase*.json y version_*.json
    (opcionales).

Escribe:
  - datos/juego.json   nombres (inglés y español), especies, movimientos...
  - datos/iconos.bin   iconos de 32x32 (4 bits por píxel, sin paleta)

Uso (desde la carpeta EditorSav_Boundless):
  python herramientas/extraer_datos.py
  python herramientas/extraer_datos.py "<rom.nds>" "<carpeta Traduccion_ES>"
"""
import glob
import json
import os
import re
import struct
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
ROM_DEF = os.path.join(RAIZ, '..', 'Boundless Black 2 v1.1.0.nds')
TRAD_DEF = os.path.join(RAIZ, '..', 'Traduccion_ES')

# Archivos de texto de a/0/0/2 (clave del JSON) que usa el editor
TEXTOS = {
    'especies': '0090',
    'movimientos': '0403',
    'habilidades': '0374',
    'objetos': '0064',
    'naturalezas': '0027',
    'tipos': '0398',
    'lugares': '0109',      # códigos 0..
    'lugares3': '0112',     # códigos 30000 + i
    'lugares4': '0110',     # códigos 40001 + i
    'lugares6': '0111',     # códigos 60001 + i
}


# ---------------------------------------------------------------------------
# Lectura mínima de ROM NDS y NARC (solo lectura)
# ---------------------------------------------------------------------------
class Rom:
    def __init__(self, ruta):
        with open(ruta, 'rb') as f:
            self.d = f.read()
        d = self.d
        self.codigo = d[0xC:0x10].decode('latin1')
        self.fnt, _, self.fat, _ = struct.unpack_from('<IIII', d, 0x40)
        self.rutas = {}
        self._recorrer(0xF000, '')

    def _recorrer(self, did, pre):
        d = self.d
        off, primero, _ = struct.unpack_from('<IHH', d, self.fnt + (did & 0xFFF) * 8)
        off += self.fnt
        fid = primero
        while True:
            b = d[off]; off += 1
            if b == 0:
                break
            n = d[off:off + (b & 0x7F)].decode('latin1'); off += b & 0x7F
            if b & 0x80:
                sub = struct.unpack_from('<H', d, off)[0]; off += 2
                self._recorrer(sub, pre + n + '/')
            else:
                self.rutas[pre + n] = fid
                fid += 1

    def archivo(self, ruta):
        fid = self.rutas[ruta]
        s, e = struct.unpack_from('<II', self.d, self.fat + fid * 8)
        return self.d[s:e]


def narc(data):
    assert data[:4] == b'NARC'
    off = struct.unpack_from('<H', data, 0xC)[0]
    tam, n = struct.unpack_from('<IH', data, off + 4)
    ent = [struct.unpack_from('<II', data, off + 12 + i * 8) for i in range(n)]
    off += tam
    off += struct.unpack_from('<I', data, off + 4)[0]       # BTNF
    base = off + 8                                          # GMIF
    return [data[base + s:base + e] for s, e in ent]


# ---------------------------------------------------------------------------
# Textos
# ---------------------------------------------------------------------------
ESPECIALES = {0x246D: '♂', 0x246E: '♀', 0x2015: '-'}


def limpiar(s):
    s = s.replace('{{', '{').replace('}}', '}')
    s = re.sub(r'\{U:([0-9A-Fa-f]{4})\}',
               lambda m: ESPECIALES.get(int(m.group(1), 16), ''), s)
    s = re.sub(r'\{[^}]*\}', '', s)
    s = s.replace('\\n', ' ')
    return s.strip()


def cargar_nombres(trad):
    a002 = json.load(open(os.path.join(trad, 'extraido', 'boundless_en_110', 'a002.json'),
                          encoding='utf8'))
    en = {k: [limpiar(x) for x in a002[v]] for k, v in TEXTOS.items()}
    es = {k: list(v) for k, v in en.items()}
    fases = sorted(glob.glob(os.path.join(trad, 'traduccion', 'fase*.json')))
    fases += sorted(glob.glob(os.path.join(trad, 'traduccion', 'version_*.json')))
    usadas = []
    for f in fases:
        d = json.load(open(f, encoding='utf8')).get('a002', {})
        for k, v in TEXTOS.items():
            for linea, txt in d.get(v, {}).items():
                i = int(linea)
                if i < len(es[k]):
                    es[k][i] = limpiar(txt['es'] if isinstance(txt, dict) else txt)
        usadas.append(os.path.basename(f))
    # Las naturalezas españolas están en minúscula ("fuerte"): capitalizar
    es['naturalezas'] = [x[:1].upper() + x[1:] for x in es['naturalezas']]
    return en, es, usadas


# ---------------------------------------------------------------------------
# Datos de la ROM
# ---------------------------------------------------------------------------
def especies(rom):
    """Datos personales (a/0/1/6, 76 bytes por entrada).
    Habilidades de Boundless: byte bajo en 0x18-0x1A y, si en 0x39-0x3B
    está la marca 42 32 01, byte alto en 0x35-0x37."""
    out = []
    for e in narc(rom.archivo('a/0/1/6')):
        if len(e) != 76:
            out.append(None)
            continue
        hab = list(e[0x18:0x1B])
        if e[0x39:0x3C] == b'\x42\x32\x01':
            hab = [hab[i] | (e[0x35 + i] << 8) for i in range(3)]
        out.append({
            'b': list(e[0:6]),                 # PS, Ata, Def, Vel, AtE, DfE
            't': [e[6], e[7]],                 # tipos
            'g': e[0x12],                      # ratio de sexo (255 = sin sexo)
            'a': e[0x14],                      # amistad base
            'c': e[0x15],                      # ritmo de crecimiento
            'h': hab,                          # habilidades 1, 2 y oculta
            'fi': struct.unpack_from('<H', e, 0x1C)[0],   # índice de formas
            'fc': e[0x20],                     # número de formas
            'fs': struct.unpack_from('<H', e, 0x1E)[0],   # icono de formas (685 + fs + forma - 1)
        })
    return out


def movimientos(rom):
    out = []
    for m in narc(rom.archivo('a/0/2/1')):
        out.append([m[0], m[2], m[3], m[4], m[5]])   # tipo, categoría, potencia, precisión, PP
    return out


def bolsillos(rom):
    """Bolsillo de cada objeto: (u16 en 0x08 >> 7) & 0xF.
    0 objetos, 1 medicinas, 2 MT/MO, 3 bayas, 4 objetos clave."""
    return [((struct.unpack_from('<H', x, 8)[0] >> 7) & 0xF) if len(x) >= 10 else 0
            for x in narc(rom.archivo('a/0/2/4'))]


def experiencia(rom):
    return [list(struct.unpack('<101I', x[:404])) for x in narc(rom.archivo('a/0/1/7'))]


def iconos(rom):
    """a/0/0/7: archivo 8 + 2*especie = NCGR de 32x64 (dos fotogramas).
    Se guarda el primer fotograma linealizado: 32x32, 4 bits por píxel."""
    arch = narc(rom.archivo('a/0/0/7'))
    n = (len(arch) - 8) // 2
    out = bytearray()
    for k in range(n):
        g = arch[8 + 2 * k]
        img = bytearray(32 * 32)
        if len(g) == 1072:
            tiles = g[0x30:0x30 + 512]
            for t in range(16):
                tx, ty = t % 4, t // 4
                for i in range(32):
                    b = tiles[t * 32 + i]
                    y = ty * 8 + i // 4
                    x = tx * 8 + (i % 4) * 2
                    img[y * 32 + x] = b & 0xF
                    img[y * 32 + x + 1] = b >> 4
        for i in range(0, 1024, 2):
            out.append(img[i] | (img[i + 1] << 4))
    return n, bytes(out)


# ---------------------------------------------------------------------------
# Código del juego (ARM9): paletas de los iconos y formas de Boundless
# ---------------------------------------------------------------------------
def blz(data):
    """Descompresión BLZ (la del ARM9 de DS, hacia atrás)."""
    data = bytearray(data)
    cab, extra = struct.unpack_from('<II', data, len(data) - 8)
    tam_cab = cab >> 24
    tam_cod = cab & 0xFFFFFF
    out = bytearray(len(data) + extra)
    out[:len(data)] = data
    src = len(data) - tam_cab
    dst = len(out)
    fin = len(data) - tam_cod
    while src > fin:
        src -= 1
        flags = out[src]
        for _ in range(8):
            if src <= fin:
                break
            if flags & 0x80:
                src -= 2
                v = out[src] | (out[src + 1] << 8)
                n = (v >> 12) + 3
                d = (v & 0xFFF) + 3
                for _ in range(n):
                    dst -= 1
                    out[dst] = out[dst + d]
            else:
                src -= 1
                dst -= 1
                out[dst] = out[src]
            flags = (flags << 1) & 0xFF
    return bytes(out)


def memoria_arm9(rom):
    """Devuelve una función leer(dirección, n) sobre la RAM que ocupa el
    ARM9 (parte fija en 0x02004000 y bloques de autocarga, donde está el
    código añadido por Boundless)."""
    d = rom.d
    off, _, ram, tam = struct.unpack_from('<IIII', d, 0x20)
    arm9 = d[off:off + tam]
    i = arm9.find(struct.pack('<I', 0xDEC00621))
    mp = i - 0x1C
    lista_ini, lista_fin, carga = struct.unpack_from('<III', arm9, mp)
    fin_comp = struct.unpack_from('<I', arm9, mp + 0x14)[0]
    if fin_comp:
        n = fin_comp - ram
        arm9 = blz(arm9[:n]) + arm9[n:]
    zonas = [(ram, arm9)]
    src = carga - ram
    # Entradas de 16 bytes (SDK de DSi): dirección, tamaño, ?, bss
    for o in range(lista_ini - ram, lista_fin - ram, 16):
        dir_, t = struct.unpack_from('<II', arm9, o)
        zonas.append((dir_, arm9[src:src + t]))
        src += t

    def buscar(patron):
        """Dirección de la única aparición de `patron` en el código añadido."""
        v = [base + z.find(patron) for base, z in zonas[1:] if patron in z]
        if len(v) != 1:
            raise ValueError('tabla no encontrada: ' + patron[:16].hex())
        return v[0]

    def leer(a, n):
        for base, z in zonas[1:] + zonas[:1]:
            if base <= a and a + n <= base + len(z):
                return z[a - base:a - base + n]
        raise KeyError(hex(a))
    leer.buscar = buscar
    return leer


PAL_ORIGINAL = 0x0209054C      # en RAM, 756 bytes: paleta del icono (nibble bajo)
# Tablas de Boundless: cambian de sitio en cada versión, se buscan por su inicio
PAL_NUEVAS = bytes.fromhex('900291029202950296829702')  # u16 por especie 710..1085: paleta << 14 | nº nacional
FORMAS_BOUNDLESS = bytes.fromhex('030001003958d6080000ffff01fe030002004d58d8080000ffff0000')  # entradas de 14 bytes
N_FORMAS_BOUNDLESS = 0x133


def paletas_y_formas(rom, n_iconos, personal):
    """Paleta (0-2) de cada icono y formas añadidas por Boundless
    [especie, forma, icono]. Visto en el código: 0x021FD110 (paleta) y
    0x021FD0C0 (archivo de icono)."""
    leer = memoria_arm9(rom)
    pal = [255] * n_iconos
    orig = leer(PAL_ORIGINAL, 756)
    for i in range(min(685, n_iconos)):
        pal[i] = orig[i] & 0xF
    # Formas originales: icono 684 + fs + forma, paleta en orig[686 + fs + forma]
    for s, p in enumerate(personal[:685]):
        if p and p['fs'] and p['fc'] > 1:
            for f in range(1, p['fc']):
                ico = 684 + p['fs'] + f
                if ico < n_iconos and 686 + p['fs'] + f < 756:
                    pal[ico] = orig[686 + p['fs'] + f] & 0xF
    nuevas = leer(leer.buscar(PAL_NUEVAS), 376 * 2)
    nacional = {}
    for k in range(376):
        v = struct.unpack_from('<H', nuevas, 2 * k)[0]
        if 710 + k + 41 < n_iconos:
            pal[710 + k + 41] = v >> 14
        nacional[710 + k] = v & 0x3FFF
    formas = []
    tabla = leer(leer.buscar(FORMAS_BOUNDLESS), 14 * N_FORMAS_BOUNDLESS)
    for k in range(N_FORMAS_BOUNDLESS):
        esp, forma, _, archivo, paleta = struct.unpack_from('<5H', tabla, 14 * k)
        ico = (archivo - 8) // 2
        formas.append([esp, forma, ico])
        if 0 <= ico < n_iconos:
            pal[ico] = paleta
    return pal, formas, nacional


# ---------------------------------------------------------------------------
# Iconos de tipo y de categoría (a/0/8/2)
# ---------------------------------------------------------------------------
# Archivos 34-51: tipos (Normal ... Siniestro, y Hada en el 51, donde la
# traducción y Boundless la ponen); 56-58: Estado, Físico, Especial.
# Paleta: archivo 33, tres filas de 16 colores (tabla como en la 4.ª gen.).
FILA_TIPO = [0, 0, 1, 1, 0, 0, 2, 1, 0, 0, 1, 2, 0, 1, 1, 2, 0, 2]
CATEGORIAS = [(56, 0), (57, 0), (58, 1)]     # Estado, Físico, Especial


def iconos_tipo(rom):
    """Devuelve 21 imágenes RGBA de 32x16 (18 tipos + 3 categorías)."""
    a = narc(rom.archivo('a/0/8/2'))
    x = a[33]
    o = x.find(b'TTLP')
    n = struct.unpack_from('<I', x, o + 0x10)[0]
    pal = [struct.unpack_from('<H', x, o + 0x18 + 2 * k)[0] for k in range(n // 2)]
    lista = [(34 + t, FILA_TIPO[t]) for t in range(18)] + CATEGORIAS
    out = bytearray()
    for archivo, fila in lista:
        tiles = a[archivo][0x30:0x30 + 256]
        img = bytearray(32 * 16 * 4)
        for t in range(8):
            tx, ty = t % 4, t // 4
            for i in range(32):
                b = tiles[t * 32 + i]
                for dx, v in ((0, b & 15), (1, b >> 4)):
                    if v:
                        c = pal[fila * 16 + v]
                        px = ((ty * 8 + i // 4) * 32 + tx * 8 + (i % 4) * 2 + dx) * 4
                        img[px:px + 4] = bytes(((c & 31) * 255 // 31, ((c >> 5) & 31) * 255 // 31,
                                                ((c >> 10) & 31) * 255 // 31, 255))
        out += img
    return bytes(out)


def lz(d):
    """Descompresión LZ77 de Nintendo (tipos 0x10 y 0x11)."""
    n = d[1] | d[2] << 8 | d[3] << 16
    out = bytearray()
    i = 4
    while len(out) < n:
        fl = d[i]
        i += 1
        for k in range(8):
            if len(out) >= n:
                break
            if fl & (0x80 >> k):
                if d[0] == 0x10:
                    ln = (d[i] >> 4) + 3
                    ds = ((d[i] & 15) << 8 | d[i + 1]) + 1
                    i += 2
                else:
                    ind = d[i] >> 4
                    if ind == 0:
                        ln = ((d[i] & 15) << 4 | d[i + 1] >> 4) + 0x11
                        ds = ((d[i + 1] & 15) << 8 | d[i + 2]) + 1
                        i += 3
                    elif ind == 1:
                        ln = ((d[i] & 15) << 12 | d[i + 1] << 4 | d[i + 2] >> 4) + 0x111
                        ds = ((d[i + 2] & 15) << 8 | d[i + 3]) + 1
                        i += 4
                    else:
                        ln = ind + 1
                        ds = ((d[i] & 15) << 8 | d[i + 1]) + 1
                        i += 2
                for _ in range(ln):
                    out.append(out[-ds])
            else:
                out.append(d[i])
                i += 1
    return bytes(out)


def descomp(x):
    return lz(x) if x[:1] in (b'', b'') else x


def paleta(x):
    o = x.find(b'TTLP')
    n = struct.unpack_from('<I', x, o + 0x10)[0]
    return [struct.unpack_from('<H', x, o + 0x18 + 2 * k)[0] for k in range(n // 2)]


def rgba(c):
    return bytes(((c & 31) * 255 // 31, ((c >> 5) & 31) * 255 // 31, ((c >> 10) & 31) * 255 // 31, 255))


# Fondos de caja: a/1/1/7, mapa común en el 13, gráficos 14-37, paletas 38-61.
# Se guarda solo el interior de la caja (sin marco ni cabecera).
FONDO_X, FONDO_Y, FONDO_W, FONDO_H = 6, 38, 156, 115


def fondos_caja(rom):
    a = narc(rom.archivo('a/1/1/7'))
    m = descomp(a[13])
    o = m.find(b'NRCS')
    w, h = struct.unpack_from('<HH', m, o + 8)
    mapa = [struct.unpack_from('<H', m, o + 0x14 + 2 * k)[0] for k in range((w // 8) * (h // 8))]
    out = bytearray()
    for k in range(24):
        g = descomp(a[14 + k])
        og = g.find(b'RAHC')
        tiles = g[og + 0x20:]
        pal = paleta(a[38 + k])
        for y in range(FONDO_Y, FONDO_Y + FONDO_H):
            for x in range(FONDO_X, FONDO_X + FONDO_W):
                e = mapa[(y // 8) * (w // 8) + x // 8]
                ti, hf, vf, pn = e & 0x3FF, (e >> 10) & 1, (e >> 11) & 1, e >> 12
                sx = 7 - x % 8 if hf else x % 8
                sy = 7 - y % 8 if vf else y % 8
                j = ti * 32 + sy * 4 + sx // 2
                b = tiles[j] if j < len(tiles) else 0
                v = (b >> 4) if sx & 1 else b & 15
                out += rgba(pal[(pn * 16 + v) % len(pal)])
    return bytes(out)


# Iconos de las Poké Balls (objetos 1-16): tabla (gráfico, paleta) por
# objeto en la RAM 0x02090D50 (ARM9), archivos de a/0/2/5.
TABLA_ICONOS_OBJETO = 0x02090D50


def iconos_balls(rom):
    leer = memoria_arm9(rom)
    a = narc(rom.archivo('a/0/2/5'))
    out = bytearray()
    for obj in range(1, 17):
        cg, pl = struct.unpack('<HH', leer(TABLA_ICONOS_OBJETO + 4 * obj, 4))
        g = a[cg][0x30:0x30 + 512]
        pal = paleta(a[pl])
        img = bytearray(32 * 32 * 4)
        for t in range(16):
            tx, ty = t % 4, t // 4
            for i in range(32):
                b = g[t * 32 + i]
                for dx, v in ((0, b & 15), (1, b >> 4)):
                    if v:
                        px = ((ty * 8 + i // 4) * 32 + tx * 8 + (i % 4) * 2 + dx) * 4
                        img[px:px + 4] = rgba(pal[v])
        out += img
    return bytes(out)


# Iconos de todos los objetos. Visto en el código de Boundless (0x02211170):
# - objetos 534 y 535, y del 639 en adelante que no estén en una lista de
#   objetos sin icono propio (288 en la v1.0.1 y 211 en la v1.1.0): archivos 0x401 + 2k (gráfico) y
#   0x402 + 2k (paleta) de a/0/2/5, con k calculado en 0x02211070;
# - los demás: tabla original (gráfico, paleta) en 0x02090D50 (hasta el 638).
LISTA_SIN_ICONO = struct.pack('<8H', *range(826, 834))


def lista_sin_icono(leer):
    """La lista va en orden creciente: se sigue desde un trozo conocido."""
    u = lambda a: struct.unpack('<H', leer(a, 2))[0]
    a = leer.buscar(LISTA_SIN_ICONO)
    while 639 <= u(a - 2) < u(a):
        a -= 2
    v = [u(a)]
    while v[-1] < u(a + 2 * len(v)) < 1200:
        v.append(u(a + 2 * len(v)))
    return v


def iconos_objetos(rom, n_objetos):
    """Para cada objeto: 512 bytes de píxeles (32x32, 4 bits, en orden
    lineal) y 32 bytes de paleta (16 colores BGR555)."""
    leer = memoria_arm9(rom)
    a = narc(rom.archivo('a/0/2/5'))
    lista = lista_sin_icono(leer)
    tabla = struct.unpack('<%dH' % (639 * 2), leer(TABLA_ICONOS_OBJETO, 639 * 4))
    out = bytearray()
    for obj in range(n_objetos):
        k = -1
        if obj == 534:
            k = 0
        elif obj == 535:
            k = 1
        elif 639 <= obj <= 639 + 0x21B and obj not in lista:
            k = obj - 637 - sum(1 for x in lista if x < obj)
        if k >= 0 and 0x402 + 2 * k < len(a):
            cg, pl = 0x401 + 2 * k, 0x402 + 2 * k
        elif obj <= 638:
            cg, pl = tabla[2 * obj], tabla[2 * obj + 1]
        else:
            cg, pl = tabla[0], tabla[1]
        g = a[cg][0x30:0x30 + 512] if cg < len(a) else bytes(512)
        pal = paleta(a[pl]) if pl < len(a) and a[pl][:4] == b'RLCN' else [0] * 16
        img = bytearray(1024)
        for t in range(16):
            tx, ty = t % 4, t // 4
            for i in range(32):
                b = g[t * 32 + i] if t * 32 + i < len(g) else 0
                y = ty * 8 + i // 4
                x = tx * 8 + (i % 4) * 2
                img[y * 32 + x] = b & 15
                img[y * 32 + x + 1] = b >> 4
        out += bytes(img[i] | (img[i + 1] << 4) for i in range(0, 1024, 2))
        out += struct.pack('<16H', *(list(pal[:16]) + [0] * (16 - len(pal[:16]))))
    return bytes(out)


def rom_iconos_tipo(trad, rom_boundless):
    """ROM de la que sacar los iconos de tipo: la más reciente de la
    traducción (en español, con HADA); si no hay, la de Boundless."""
    salida = sorted(glob.glob(os.path.join(trad, 'salida', '*.nds')), key=os.path.getmtime, reverse=True)
    for ruta in salida + [rom_boundless]:
        try:
            r = Rom(ruta)
            if r.codigo == 'IMWE':
                return r, ruta
        except Exception:
            pass
    return None, None


# ---------------------------------------------------------------------------
# Nombres completos en inglés (para Showdown) desde PokéAPI
# ---------------------------------------------------------------------------
def _norm(t):
    t = t.lower().replace('é', 'e').replace('♀', 'f').replace('♂', 'm')
    return ''.join(c for c in t if c.isalnum())


def _csv_ingles(ruta):
    import csv
    out = {}
    if not os.path.exists(ruta):
        return out
    with open(ruta, encoding='utf8') as f:
        for fila in csv.DictReader(f):
            if fila.get('local_language_id') == '9':
                clave = [k for k in fila if k.endswith('_id') and k != 'local_language_id'][0]
                out[int(fila[clave])] = fila['name']
    return out


def _emparejar(nombres_juego, oficiales):
    """Para cada nombre del juego (a veces recortado a 10-12 letras) busca el
    nombre oficial completo: primero igual sin espacios ni signos, luego por
    prefijo único."""
    por_norma = {}
    for n in oficiales.values():
        por_norma.setdefault(_norm(n), n)
    normas = list(por_norma)
    out = []
    for n in nombres_juego:
        k = _norm(n)
        if not k:
            out.append('')
        elif k in por_norma:
            out.append(por_norma[k])
        else:
            cands = [x for x in normas if x.startswith(k)]
            out.append(por_norma[cands[0]] if len(cands) == 1 else n)
    return out


def nombres_showdown(trad, en, nacional):
    base = os.path.join(trad, 'fuentes', 'pokeapi')
    esp = _csv_ingles(os.path.join(base, 'pokemon_species_names.csv'))
    sd_esp = []
    nac = []
    for i, n in enumerate(en['especies']):
        num = i if i < 650 else nacional.get(i, 0)
        nac.append(num)
        sd_esp.append(esp.get(num, n) if num else n)
    return {
        'especies': sd_esp,
        'movimientos': _emparejar(en['movimientos'], _csv_ingles(os.path.join(base, 'move_names.csv'))),
        'habilidades': _emparejar(en['habilidades'], _csv_ingles(os.path.join(base, 'ability_names.csv'))),
        'objetos': _emparejar(en['objetos'], _csv_ingles(os.path.join(base, 'item_names.csv'))),
        'naturalezas': en['naturalezas'],
    }, nac


# Sin contar como legendarios aunque no puedan criar: fósiles de Galar,
# Gimmighoul y Unown. Phione y Manaphy sí crían, pero son singulares.
HUEVO_NORMALES = {'Unown', 'Gimmighoul', 'Dracozolt', 'Arctozolt', 'Dracovish', 'Arctovish'}
HUEVO_SINGULARES = {'Phione', 'Manaphy'}
# Evoluciones de formas regionales: en la ROM no son la evolución de nadie
HUEVO_NO = {'Ditto', 'Obstagoon', 'Clodsire', 'Perrserker', 'Overqwil', 'Sneasler', 'Basculgion',
            "Sirfetch'd", 'Cursola', 'Mr. Rime', 'Runerigus'}


def huevos(rom, nombres):
    """Primeras etapas: evoluciones a/0/1/9, bebés a/0/2/0 (hasta el 684),
    movimientos por nivel a/0/1/8 y movimientos huevo a/1/2/4."""
    u = lambda b, o: struct.unpack_from('<H', b, o)[0]
    per, evo, niv, bebe, mh = [narc(rom.archivo(a)) for a in ('a/0/1/6', 'a/0/1/9', 'a/0/1/8', 'a/0/2/0', 'a/1/2/4')]
    n = len(nombres)
    # 650-709 son huecos y Pokémon de relleno
    val = [i for i in range(1, n) if not 650 <= i < 710 and nombres[i] and len(per[i]) == 76 and sum(per[i][:6])]
    sig = {i: [t for k in range(0, len(evo[i]) - 5, 6) if u(evo[i], k) and 0 < (t := u(evo[i], k + 4)) < n and t != i] for i in val}
    hijos = {t for v in sig.values() for t in v}

    def familia(i, v):
        if i not in v:
            v.add(i)
            for t in sig.get(i, []):
                familia(t, v)
        return v

    out = []
    for i in val:
        if i in hijos or nombres[i] in HUEVO_NO or (i < 650 and u(bebe[i], 0) != i):
            continue
        cria = any(per[k][0x16] != 15 for k in familia(i, set()))
        n1 = []
        for k in range(0, len(niv[i]) - 3, 4):
            m = u(niv[i], k)
            if m == 0xFFFF:
                break
            if u(niv[i], k + 2) <= 1 and m not in n1:
                n1.append(m)
        h = mh[i] if i < len(mh) and len(mh[i]) >= 2 else b'\0\0'
        out.append({'e': i, 'l': (not cria and nombres[i] not in HUEVO_NORMALES) or nombres[i] in HUEVO_SINGULARES,
                    'n': n1, 'h': [u(h, 2 + 2 * k) for k in range(min(u(h, 0), len(h) // 2 - 1))]})
    return out


def main():
    rom_ruta = sys.argv[1] if len(sys.argv) > 1 else ROM_DEF
    trad = sys.argv[2] if len(sys.argv) > 2 else TRAD_DEF
    rom = Rom(rom_ruta)
    if rom.codigo != 'IMWE':
        print('Aviso: código de juego', rom.codigo, '(se esperaba IMWE)')
    en, es, usadas = cargar_nombres(trad)
    n_ico, ico = iconos(rom)
    pers = especies(rom)
    paletas, formas, nacional = paletas_y_formas(rom, n_ico, pers)
    datos = {
        'version': 1,
        'origen': {'rom': os.path.basename(rom_ruta), 'traducciones': usadas},
        'nombres': {'en': en, 'es': es},
        'personal': pers,
        'movs': movimientos(rom),
        'bolsillo': bolsillos(rom),
        'exp': experiencia(rom),
        'iconos': n_ico,
        'paletas': paletas,
        'formas_icono': formas,
    }
    sd, nac = nombres_showdown(trad, en, nacional)
    datos['showdown'] = sd
    datos['nacional'] = nac
    datos['huevos'] = huevos(rom, en['especies'])
    os.makedirs(os.path.join(RAIZ, 'datos'), exist_ok=True)
    with open(os.path.join(RAIZ, 'datos', 'juego.json'), 'w', encoding='utf8') as f:
        json.dump(datos, f, ensure_ascii=False, separators=(',', ':'))
    with open(os.path.join(RAIZ, 'datos', 'iconos.bin'), 'wb') as f:
        f.write(ico)
    rt, ruta_t = rom_iconos_tipo(trad, rom_ruta)
    with open(os.path.join(RAIZ, 'datos', 'tipos.bin'), 'wb') as f:
        f.write(iconos_tipo(rt))      # español
        f.write(iconos_tipo(rom))     # inglés (ROM de Boundless)
    print('Iconos de tipo sacados de:', os.path.basename(ruta_t), '(ES) y', os.path.basename(rom_ruta), '(EN)')
    with open(os.path.join(RAIZ, 'datos', 'fondos.bin'), 'wb') as f:
        f.write(fondos_caja(rom))
    with open(os.path.join(RAIZ, 'datos', 'balls.bin'), 'wb') as f:
        f.write(iconos_balls(rom))
    with open(os.path.join(RAIZ, 'datos', 'objetos.bin'), 'wb') as f:
        f.write(iconos_objetos(rom, len(datos['bolsillo'])))
    print('Especies/formas:', len(datos['personal']), '| movimientos:', len(datos['movs']),
          '| objetos:', len(datos['bolsillo']), '| iconos:', n_ico,
          '| con paleta:', sum(1 for p in paletas if p < 3), '| formas Boundless:', len(formas))
    print('Traducciones usadas:', ', '.join(usadas) or 'ninguna')


if __name__ == '__main__':
    main()
