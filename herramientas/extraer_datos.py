"""
extraer_datos.py - Genera los datos que el editor lleva incrustados.

Lee (SIN modificarlos):
  - la ROM de Boundless Black 2 (estadísticas de especies, movimientos,
    objetos, tablas de experiencia e iconos),
  - los textos ya extraídos de Traduccion_ES/extraido/boundless_en/a002.json,
  - las traducciones de Traduccion_ES/traduccion/fase*.json (opcionales).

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
ROM_DEF = os.path.join(RAIZ, '..', 'Boundless Black 2 v1.0.1.nds')
TRAD_DEF = os.path.join(RAIZ, '..', 'Traduccion_ES')

# Archivos de texto de a/0/0/2 (clave del JSON) que usa el editor
TEXTOS = {
    'especies': '0090',
    'movimientos': '0403',
    'habilidades': '0374',
    'objetos': '0064',
    'naturalezas': '0027',
    'tipos': '0398',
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
    a002 = json.load(open(os.path.join(trad, 'extraido', 'boundless_en', 'a002.json'),
                          encoding='utf8'))
    en = {k: [limpiar(x) for x in a002[v]] for k, v in TEXTOS.items()}
    es = {k: list(v) for k, v in en.items()}
    fases = sorted(glob.glob(os.path.join(trad, 'traduccion', 'fase*.json')))
    usadas = []
    for f in fases:
        d = json.load(open(f, encoding='utf8')).get('a002', {})
        for k, v in TEXTOS.items():
            for linea, txt in d.get(v, {}).items():
                i = int(linea)
                if i < len(es[k]):
                    es[k][i] = limpiar(txt)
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


def main():
    rom_ruta = sys.argv[1] if len(sys.argv) > 1 else ROM_DEF
    trad = sys.argv[2] if len(sys.argv) > 2 else TRAD_DEF
    rom = Rom(rom_ruta)
    if rom.codigo != 'IMWE':
        print('Aviso: código de juego', rom.codigo, '(se esperaba IMWE)')
    en, es, usadas = cargar_nombres(trad)
    n_ico, ico = iconos(rom)
    datos = {
        'version': 1,
        'origen': {'rom': os.path.basename(rom_ruta), 'traducciones': usadas},
        'nombres': {'en': en, 'es': es},
        'personal': especies(rom),
        'movs': movimientos(rom),
        'bolsillo': bolsillos(rom),
        'exp': experiencia(rom),
        'iconos': n_ico,
    }
    os.makedirs(os.path.join(RAIZ, 'datos'), exist_ok=True)
    with open(os.path.join(RAIZ, 'datos', 'juego.json'), 'w', encoding='utf8') as f:
        json.dump(datos, f, ensure_ascii=False, separators=(',', ':'))
    with open(os.path.join(RAIZ, 'datos', 'iconos.bin'), 'wb') as f:
        f.write(ico)
    print('Especies/formas:', len(datos['personal']), '| movimientos:', len(datos['movs']),
          '| objetos:', len(datos['bolsillo']), '| iconos:', n_ico)
    print('Traducciones usadas:', ', '.join(usadas) or 'ninguna')


if __name__ == '__main__':
    main()
