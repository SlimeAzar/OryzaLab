"""Compila efectos.c y genera efectos.bin, que incrusta src/movs_nuevos.rs.

Necesita clang y ld.lld con soporte para ARM (sirven los del NDK de Android).
Uso: python compilar.py <carpeta con clang y ld.lld>

efectos.bin: "OREF", tamaño del código, n.º de entradas de la tabla, n.º de
recolocaciones; el código (enlazado en 0, con la tabla al principio) y las
recolocaciones (u16, en palabras), que son las palabras con direcciones del
propio código.
"""
import os, struct, subprocess, sys, tempfile

aqui = os.path.dirname(os.path.abspath(__file__))
bin_ = sys.argv[1]
with tempfile.TemporaryDirectory() as t:
    o, e, ld = (os.path.join(t, n) for n in ('a.o', 'a.elf', 'a.ld'))
    open(ld, 'w').write('SECTIONS { . = 0; .text : { *(.tabla) *(.text*) *(.rodata*) } '
                        '/DISCARD/ : { *(.ARM*) *(.comment) *(.note*) } }')
    subprocess.check_call([os.path.join(bin_, 'clang'), '--target=thumbv5te-none-eabi', '-mthumb', '-Os', '-std=gnu11',
                           '-ffreestanding', '-fno-builtin', '-fno-unwind-tables', '-fno-asynchronous-unwind-tables',
                           '-fno-jump-tables', '-Wall', '-Wno-unused-parameter', '-c', os.path.join(aqui, 'efectos.c'), '-o', o])
    subprocess.check_call([os.path.join(bin_, 'ld.lld'), '-T', ld, '--emit-relocs', '--no-undefined', '-e', '0', o, '-o', e])
    d = open(e, 'rb').read()
shoff, = struct.unpack_from('<I', d, 32)
n, = struct.unpack_from('<H', d, 48)
sec = [struct.unpack_from('<10I', d, shoff + 40 * i) for i in range(n)]
nom = sec[struct.unpack_from('<H', d, 50)[0]]
nombre = lambda s: d[nom[4] + s[0]:d.index(b'\0', nom[4] + s[0])].decode()
prog = [(i, s) for i, s in enumerate(sec) if s[1] == 1 and s[2] & 2]
assert len(prog) == 1 and not [s for s in sec if s[1] == 8 and s[5]], 'solo puede haber código y constantes'
ix, s = prog[0]
assert s[3] == 0
cod = d[s[4]:s[4] + s[5]]
cod += bytes(-len(cod) % 4)
rel = []
for r in sec:
    if r[1] in (4, 9) and r[7] == ix:
        for k in range(r[4], r[4] + r[5], r[9]):
            dir_, info = struct.unpack_from('<II', d, k)
            if info & 0xFF == 2:  # R_ARM_ABS32
                assert dir_ % 4 == 0
                rel.append(dir_ // 4)
            else:
                assert info & 0xFF in (10, 40, 102, 103), info & 0xFF  # saltos relativos
tabla = 0
while struct.unpack_from('<H', cod, 8 * tabla)[0] and struct.unpack_from('<I', cod, 8 * tabla + 4)[0] and \
        struct.unpack_from('<H', cod, 8 * tabla)[0] > 560 and struct.unpack_from('<H', cod, 8 * tabla)[0] < 920 and \
        8 * tabla // 4 + 1 in rel:
    tabla += 1
open(os.path.join(aqui, 'efectos.bin'), 'wb').write(
    b'OREF' + struct.pack('<III', len(cod), tabla, len(rel)) + cod + struct.pack('<%dH' % len(rel), *sorted(rel)))
print('código', len(cod), 'entradas', tabla, 'recolocaciones', len(rel))
