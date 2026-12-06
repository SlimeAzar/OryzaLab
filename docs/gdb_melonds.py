"""Lee el estado del ARM9 de melonDS por su servidor GDB (puerto 3333).

Uso: con el juego en el punto que interesa (p. ej. la pantalla de error), en
una copia de melonDS con [Instance0.Gdb] Enabled = true en melonDS.toml:

    python gdb_melonds.py

Escribe pila.bin (4 bytes con SP + la pila) y ram_00_19.bin, ram_19_30.bin y
ram_30_40.bin (memoria principal 0x02000000-0x02400000) en la carpeta actual.
melonDS solo admite UNA conexión por sesión: si esto falla a medias, hay que
reiniciar melonDS. Ver docs/movimientos_nuevos.md.
"""
import socket, time, struct, sys
s = socket.create_connection(('127.0.0.1', 3333), timeout=20)
def rx():
    buf = b''
    while True:
        c = s.recv(65536)
        if not c: raise SystemExit('cerrado; recibido %r' % buf)
        buf += c
        b = buf.lstrip(b'+')
        if b.startswith(b'$') and b'#' in b and len(b) >= b.index(b'#') + 3:
            s.sendall(b'+')
            return b[1:b.index(b'#')].decode(errors='replace')
def tx(cmd):
    s.sendall(('$%s#%02x' % (cmd, sum(cmd.encode()) & 0xff)).encode()); return rx()
def mem(a, n, k0=0x100):
    d = b''
    while n > 0:
        k = min(n, k0); r = tx('m%x,%x' % (a, k))
        if len(r) != 2*k:
            print('  lectura cortada en %x: %r' % (a, r[:20])); break
        d += bytes.fromhex(r); a += k; n -= k
    return d
try:
    s.sendall(b'+\x03')
    print('parar:', rx())
    r = tx('g')
    v = [struct.unpack('<I', bytes.fromhex(r[i:i+8]))[0] for i in range(0, min(len(r), 17*8), 8)]
    print(' '.join('r%d=%08x' % (i, x) for i, x in enumerate(v)))
    sp = v[13]
    fin = 0x02FE4000 if 0x02FE0000 <= sp < 0x02FE4000 else sp + 0x1000
    open('pila.bin','wb').write(struct.pack('<I', sp) + mem(sp, fin - sp))
    print('pila leída')
    for ini,fin,nom in ((0x02190000,0x02300000,'ram_19_30.bin'),(0x02000000,0x02190000,'ram_00_19.bin'),(0x02300000,0x02400000,'ram_30_40.bin')):
        t=time.time(); d=mem(ini, fin-ini, 0x100); open(nom,'wb').write(d); print(nom, len(d), 'en %.0fs' % (time.time()-t))
finally:
    try: s.sendall(b'$D#44'); time.sleep(0.5)
    except Exception: pass
    s.close()
