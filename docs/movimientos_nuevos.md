# Añadir movimientos nuevos a Boundless Black 2

Notas para el futuro: qué necesita el juego para que un movimiento nuevo
funcione, cómo lo descubrimos (costó bastante) y cómo repetir la
investigación si algo vuelve a fallar. El código está en `src/movs_nuevos.rs`.

## Qué cambió en la v1.1.0

El creador añadió 86 movimientos, 71 de ellos iguales a los que poníamos
nosotros: se quitaron de `GRUPO_A` (con sus efectos, animaciones y el parche de
Martillo Colosal y Luna Roja) para dejar los suyos. Quedan 54. Las posiciones
fijas de este documento son de la v1.0.9; el randomizer busca las piezas porque
se movieron:

| | v1.0 a v1.0.9 | v1.1.0 |
|---|---|---|
| Módulo de los movimientos (`a/0/6/5`) | archivo 844 | archivo 1016 |
| Tabla de animaciones: entradas | 113 | 199 (con las 54 son 253; el máximo es 255) |
| Direcciones de la tabla (en el archivo) | +0x1B1C y +0x1BB4 | +0x2A48 y +0x2AE0 |
| Dirección de la tabla de efectos | +0x1D08 | +0x2C10 |
| Módulo de los campos | 846, 39 funciones | 1018, 50 funciones |
| Función que lee el campo (n.º de entrada) | 22 | 25 |
| «Subió una estadística este turno» | +0x1850 | +0x203C |
| Mensajes del texto 18 | 1189 | 1216 (los nuestros van en el 1300) |

`buscar_modulo` encuentra el primer módulo y sus posiciones, y `buscar_puentes`
las funciones de los campos. Para una versión nueva: `aleatorizar --huella` debe
dar lo mismo y `aleatorizar --movs`, «54 movimientos»; si sale 0, algo no se
encontró. Si el creador añade más movimientos, se saltan solos (solo se rellenan
huecos vacíos), pero hay que quitarlos de `GRUPO_A`.

### MT desde la 96

- Tabla en el ARM9 (detrás del código de Boundless): hasta la v1.0.9, MT96-119,
  {objeto, movimiento, bit | n.º << 8}; desde la v1.1.0, MT96-194, {objeto,
  movimiento, n.º, bit}. Los objetos empiezan en el 1024 y los bits en el 101. La
  última entrada es la MO07.
- Qué especies las aprenden: archivo «TML1» de `a/0/2/5` (una fila de bits por
  MT, un bit por especie o forma).
- En la partida van en el trozo «TMHM» de los datos extra (ver `src/sav.rs`).

## Resumen: lo que necesita cada movimiento

Boundless tiene 920 huecos de movimiento (uno por número nacional), y 161
están vacíos en la v1.1.0 (nombre `-----`). Para rellenar uno con el número `N` hacen falta
**cuatro** cosas. Si falta cualquiera, el juego falla:

| Qué | Dónde | Si falta |
|---|---|---|
| Datos (tipo, potencia, PP, efecto...) | `a/0/2/1`, archivo `N` (36 bytes) | El movimiento no hace nada o hace cosas raras |
| Nombre y descripción | `a/0/0/2`, textos 403 y 402, cadena `N` | Sale `-----` o vacío en el menú |
| Frases «¡X ha usado Y!» | `a/0/0/2`, texto 16, cadenas `3N`, `3N+1`, `3N+2` (tuyo, salvaje, rival) | «Se ha producido un error» al usarlo |
| Entrada en la tabla de animaciones de Boundless (si `N` ≥ 561) | `a/0/6/5`, archivo 844 | «Se ha producido un error» al usarlo con ANIM. BATALLA en VER |

Lo que **no** hay que tocar: los archivos de animación de `a/0/6/5` de cada
hueco. Al principio copiamos guiones de animación ahí y el juego se congelaba
(sigue sonando la música con la pantalla quieta): desde el 601 esos archivos
tienen otro formato y además los comparten otros movimientos.

## Detalle de cada pieza

### 1. Datos (`a/0/2/1`)

36 bytes: 0 tipo, 1 calidad, 2 categoría, 3 potencia, 4 precisión, 5 PP,
6 prioridad, 7 golpes, 8 estado, 0xA prob. del estado, 0xB-0xD duración,
0xE crítico (6 = siempre crítico), 0xF retroceso, 0x10 efecto (u16),
0x12 drenaje, 0x14 objetivo, 0x15-0x17 estadísticas, 0x18-0x1A niveles,
0x1B-0x1D prob., 0x1E-0x1F siempre «SS», 0x20 marcas.

Se copia un movimiento clásico parecido y se cambian unos bytes (`base` y
`cambios` en `GRUPO_A`). Así el efecto lo hace el código normal del juego.
Solo sirven efectos que existan en algún movimiento clásico.

### 2. Nombre y descripción (textos 403 y 402)

Nombres: máx. **15 caracteres**. Con 16, el botón del movimiento sale
**vacío** en combate, aunque en el resumen se vea bien (lo vimos con «Azote
Torrencial» y «Martillo Colosal»). Por eso Boundless abrevia «Cadena Virul.» y
nosotros «Azote Torrenc.» o «Mart. Colosal»; en las frases de combate va entero
(`nombre_frase`). Descripciones: máx. 42
caracteres por línea y 3 líneas.

### 3. Frases de combate (texto 16)

Tres frases por movimiento. En los huecos sin publicar están **vacías**, y el
juego da error al intentar mostrar una frase vacía. Como son iguales para todos
salvo el nombre, se copian las de otro movimiento cambiando el nombre. Ojo: el
nombre del texto 403 puede ir abreviado («At. Rápido») y en la frase va entero
(«Ataque Rápido»). Por eso, si no se encuentra el del movimiento base, se usa
otro movimiento.

### 4. Tabla de animaciones (`a/0/6/5`, archivo 844)

En el juego original, los números desde el **561** no son movimientos, sino
**efectos del combate** (estados, cambios de estadísticas...). Su animación está
en `a/0/6/6`, en la posición `número - 561`, y ese archivo solo tiene 115
entradas. Boundless añadió movimientos con números de 561 en adelante, así que
metió código propio que, antes de animar, busca el movimiento en una tabla:

- si está, usa la **animación clásica** que dice la tabla (un número menor de
  561, de `a/0/6/5`) y, opcionalmente, un archivo extra;
- si no está, el número sigue siendo ≥ 561 y el juego lo toma por efecto. Busca
  `a/0/6/6[N - 561]`, que no existe, y da error.

Ese código y la tabla están en el archivo **844 de `a/0/6/5`** (no es un
gráfico, aunque está entre ellos). El archivo tiene este formato:

```
0x00  "SCN1"
0x04  tamaño del código (u32)          0x2DD8 en v1.0.9
0x08  n.º de puntos de entrada (u32)   14
0x0C  n.º de recolocaciones (u32)      113
0x10  código, enlazado en 0x02400000
...   puntos de entrada (u32 cada uno)
...   recolocaciones (u16 cada una: posición en palabras desde 0x10)
...   ceros hasta 0x6000
```

Al cargarlo, el juego reserva memoria solo para el código (en v1.0.9 queda en
0x023CD858) y suma la diferencia de dirección a cada palabra de la lista de
recolocaciones. Los ceros del final del archivo **no** se cargan.

La tabla está en el archivo +0x2A0C, con 113 entradas de 6 bytes:
`(movimiento, animación clásica, archivo extra de a/0/6/5 o 0)`. Ejemplo:
Moflete Estático = `(609, 209, 655)` usa la animación de Chispa. Dos funciones
la recorren:

| | Dirección de la tabla | Límite (`cmp rX, #0x71`) |
|---|---|---|
| Función 1 (la que elige la animación) | +0x1B1C | +0x1B16 |
| Función 2 | +0x1BB4 | +0x1B96 |

Las dos direcciones ya están en la lista de recolocaciones. Para ampliar la
tabla (`ampliar_tabla`):

1. se pone la tabla entera (las originales más las nuevas) **al final del
   código**;
2. se suma su tamaño al tamaño del código de la cabecera;
3. se cambian las dos direcciones a `0x02400000 + tamaño antiguo del código`;
4. se cambian los dos límites al nuevo número de entradas (máx. 255);
5. las listas de entradas y recolocaciones van detrás, sin cambios.

`leer_tabla` comprueba todo esto. Si el archivo no tiene exactamente ese
formato (por ejemplo, otra versión de Boundless), no se añade ningún
movimiento.

## Cómo lo descubrimos

1. **Congelación con la música sonando.** Al principio copiábamos guiones de
   animación clásicos en los huecos de `a/0/6/5`. Desde el 601 Boundless usa ahí
   su propio formato (B2MA, o archivos de 72 bytes que apuntan a uno B2MA), y
   copiar encima rompía también otros movimientos. Se dejó de tocar `a/0/6/5`.

2. **«Se ha producido un error. Apaga la consola.»** Con eso arreglado, usar
   Pikaturbo daba esta pantalla, que es el error fatal del propio juego.
   Probamos varias hipótesis:
   - Apuntar Pikaturbo a la animación de Moflete Estático (que funciona):
     seguía fallando. Conclusión: no era el archivo de animación en sí.
   - Partidas con un solo movimiento nuevo cada una (Pikaturbo o Mirada
     Heladora): fallaban las dos, así que era algo común.
   - Comparar todo lo que el juego tiene por movimiento con los huecos vacíos:
     aparecieron las frases «¡X ha usado Y!» vacías (texto 16). Se añadieron,
     pero seguía fallando.
   - **Prueba clave:** con ANIM. BATALLA en NO VER, los movimientos funcionaban.
     El fallo estaba en el camino de las animaciones.

3. **Búsqueda a ciegas (sin resultado).** Buscamos en el código y en los
   archivos tablas por movimiento, listas de bits, el número del movimiento
   dentro de los B2MA... Nada. La pista que sí sirvió: `a/0/6/5` tiene 855
   archivos, pero hay movimientos publicados hasta el 919, así que tenía que
   haber una tabla de movimiento a animación en algún sitio.

4. **Depurador de melonDS.** melonDS tiene un servidor GDB (en `melonDS.toml`:
   `[Instance0.Gdb] Enabled = true`, puerto 3333 para el ARM9). Lo usamos en una
   **copia** de melonDS, para no tocar la configuración normal, con un script
   propio (`docs/gdb_melonds.py`). El usuario llevaba al personaje al combate y
   usaba el movimiento hasta que salía el error; entonces el script se
   conectaba, paraba la CPU y leía registros, pila y memoria. Trampas que
   encontramos:
   - **Solo admite una conexión por sesión.** Si el script se cae o se
     desconecta mal, hay que reiniciar melonDS (y repetir el combate).
   - Si se conecta antes de que el juego esté en marcha, puede dejar la consola
     parada (se congela). No hay que dejar un programa reintentando la
     conexión: cada intento congela el emulador un instante.
   - Leer memoria en bloques de 0x100 bytes; con 0x800 devuelve `E02`.
   - La pila está en la DTCM (0x02FE0000-0x02FE4000): no leer más allá de
     0x02FE4000.

5. **De la pila al culpable.** El juego estaba dibujando la pantalla de error,
   así que el contador de programa no decía nada útil. En la pila hay
   direcciones de vuelta. Con la tabla de overlays de la ROM (cabecera +0x50:
   posición y tamaño; 32 bytes por overlay, con la dirección de carga y el
   tamaño) se averigua a qué overlay pertenece cada dirección. Solo valen las
   que vienen justo después de una instrucción `bl`/`blx` real. Salió esta
   cadena:
   - `ov167` → `ov168+0x1A36`, que llama a 0x02210E08 con el número del
     movimiento;
   - 0x02210E08 es un trampolín que salta a la dirección guardada en
     0x02211090 → 0x023CF33E, código de Boundless;
   - ese código recorre la tabla y, si no encuentra el movimiento, llama a
     `ov168+0x3488` con el número tal cual;
   - `ov168+0x3536`: si el número es ≥ 561, carga `a/0/6/6[N - 561]` → error.

6. **Dónde está ese código en la ROM.** Se buscaron los bytes del código y de la
   tabla leídos de la memoria en todos los archivos de la ROM: estaban en
   `a/0/6/5[844]`. Comparando el archivo con la memoria se dedujo el formato
   SCN1. Las direcciones del archivo valen 0x024xxxxx (enlazado en 0x02400000)
   y en memoria se recolocan.

## Herramientas

- `docs/gdb_melonds.py`: lee registros, pila y memoria del ARM9 por el GDB de
  melonDS (una sola conexión; se desconecta bien al terminar).
- Desensamblar: `llvm-objcopy -I binary -O elf32-littlearm x.bin x.elf` y
  `llvm-objdump -D --triple=thumbv5te --start-address=... x.elf` (del NDK de
  Android, en `%LOCALAPPDATA%/Android/Sdk/ndk/<versión>/toolchains/llvm/prebuilt/windows-x86_64/bin/`).
- `aleatorizar --volcar <rom> <carpeta>`: vuelca el ARM9 y los overlays
  descomprimidos.
- `volcar_sav --mov <entrada> <salida> <n.º en el equipo> <hueco 0-3> <movimiento>`:
  pone un movimiento a un Pokémon de una partida, para pruebas.
- `aleatorizar --anim <rom> <salida> <mov> <destino>`: cambia a qué archivo B2MA
  apunta el archivo de 72 bytes de un movimiento (se usó para descartar la
  animación).

## Animaciones propias

Los guiones clásicos de `a/0/6/5` (hasta el 559) empiezan con un u32 (1) y 14
posiciones de guion (casi siempre 0x3C). Cada orden es un u16 seguido de un
número **fijo** de parámetros u32. Ese número se sacó del código: la tabla de
órdenes está en ov168+0x15654 (78 funciones) y se cuenta cuántas veces llama
cada una a la función que lee un parámetro (0x02015A04). Así se
leen bien 557 de los 559 guiones. Órdenes conocidas:

| Orden | Qué hace |
|---|---|
| 0x06 | carga un archivo de partículas |
| 0x07, 0x08 | lanza partículas sobre un Pokémon |
| 0x0D | lanza partículas de un Pokémon a otro (proyectil) |
| 0x34 | sonido: id, canal, lado, retraso en fotogramas, tono, volumen |
| 0x39 | espera n fotogramas |
| 0x38 | espera a que termine todo |
| 0x4D | fin |

El archivo 560 es una copia de Destructor que no usa nadie: sirve para una
animación propia (allí iba la de Orbes Espectro hasta que la añadió el creador).

Los 7 archivos extra sin usar (821 a 833) **no** son animaciones de movimientos
sin publicar: son de la megaevolución y similares.

## Pendiente o ideas

- Más movimientos (grupos B y C): los que necesitan efectos que no tiene ningún
  movimiento clásico requieren código nuevo.

## Efectos programados (codigo/efectos.c)

Estado: comprobado con un intérprete fuera del juego; falta probarlo en el juego.

- El efecto se busca por número de movimiento: al copiar solo los datos de otro
  movimiento, el efecto se pierde. La tabla de Boundless está en el mismo módulo
  que la de animaciones (entradas {movimiento, función}).
- `alias()` en `src/movs_nuevos.rs`: movimientos que hacen lo mismo que otro
  apuntan a la función de ese.
- `codigo/efectos.c`: los demás. `python codigo/compilar.py <carpeta con clang y
  ld.lld>` genera `efectos.bin`, que se incrusta en el programa y se añade al
  final del código del módulo (que no debe pasar de 0x6000 bytes).
- Para añadir uno: escribir sus manejadores, ponerlo en `tabla` al final de
  `efectos.c`, compilar y añadir sus datos a `GRUPO_A`. Si cambia qué funciones
  del juego se usan, hay que recalcular `HUELLA_MOTOR` con
  `aleatorizar --huella <rom>` (debe salir igual en todas las versiones).
- `aleatorizar --movs <rom> <salida> <es|en>` añade los movimientos sin
  aleatorizar nada.

## Animaciones propias de Boundless

La tercera columna de la tabla de animaciones es un guion de a/0/6/5 (72 bytes,
número de paquete en +0x3E) que muestra un paquete «B2MA». `ANIMACIONES_BOUNDLESS`
dice qué movimiento de Boundless presta la suya. Con un tono, se añaden al final
del narc copias del paquete con la paleta recoloreada (posición en +0x24 y
tamaño en +0x28 del paquete).

## Diferencias que quedan

- Pedido Listo no tiene efecto extra: depende de Tatsugiri.
- Fría Acogida y Paisaje Nevado ponen granizo.
