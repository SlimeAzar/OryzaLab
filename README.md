# Editor de partidas de Pokémon Boundless Black 2

Editor de escritorio (Rust + egui) para los `.sav` de **Pokémon Boundless Black 2**
(hack de Pokémon Negro 2 USA, código `IMWE`) guardados con **melonDS**.
Está pensado para hacer pruebas, al estilo de PKHeX pero con una interfaz oscura
y más moderna. **No comprueba la legalidad de nada.**

## Qué hace

- **Abrir y guardar** el `.sav` de 1 MB de melonDS sin corromperlo: recalcula el
  CRC de cada bloque cambiado y el de la tabla de sumas, respeta el cifrado de los
  Pokémon de 5.ª generación y deja iguales las dos copias de la partida.
  Si abres y guardas sin tocar nada, el archivo sale **idéntico byte a byte**.
- **Equipo y 40 cajas** en una cuadrícula a la derecha, con el icono de la ROM,
  el nivel, una ★ si es shiny y un punto si lleva objeto.
  - Clic: seleccionar. Arrastrar: mover o intercambiar (también entre equipo y cajas).
  - Clic derecho: crear aquí, copiar, pegar o borrar.
- **Editor del Pokémon** a la izquierda, en pestañas:
  - *Inicio*: especie, forma, mote, nivel y experiencia, naturaleza, habilidad
    (las 414, también las de número mayor que 255, con botones para las 3 de la
    especie), objeto, sexo, shiny, amistad, PID y huevo.
  - *Movimientos*: los 4 movimientos (920) con PP y Más PP.
  - *Estadísticas*: IVs, EVs y las estadísticas que resultan.
  - *Origen / EO*: entrenador original, ID, Ball, lugar, fecha y nivel de encuentro...
  - *Mochila*: añadir y quitar objetos (1179) y cantidades en cada bolsillo. Cada
    objeto va solo a su bolsillo, y hay atajos (p. ej. *Carameloraro x99*).
- **Crear Pokémon** en el hueco elegido o en el primer hueco libre, con el
  entrenador de la partida como EO.
- Nombres **en español** (de la traducción de `Traduccion_ES`) o en inglés.
- Al sobrescribir un archivo crea antes una copia `.bak`. Después de guardar
  vuelve a leer el archivo para comprobarlo.

## Cómo usarlo

1. Ejecuta `EditorSavBoundless.exe`. Puedes arrastrar el `.sav` a la ventana o
   pasarlo como argumento.
2. Edita lo que quieras. El indicador «● sin guardar» avisa de los cambios.
3. **Guardar como…** (Ctrl+S) para crear un `.sav` nuevo (es lo recomendado).
4. En melonDS pon el `.sav` nuevo junto a la ROM con el mismo nombre que ella
   (por ejemplo `Boundless Black 2 v1.0.1 ES - Fase 2.sav`). Cierra la ROM antes,
   porque melonDS reescribe el `.sav` al salir.

> Guarda una copia de tu partida antes de probar nada.

## Compilar

Hace falta Rust estable con la herramienta MSVC (en este equipo ya está instalada
con `rustup`, `stable-x86_64-pc-windows-msvc`).

```powershell
cd "EditorSav_Boundless"
cargo build --release
```

Salen dos programas en `target\release\`:

| Archivo | Para qué sirve |
|---|---|
| `EditorSavBoundless.exe` | El editor. Es un único `.exe` independiente: el runtime de C va enlazado de forma estática (`.cargo/config.toml`) y los datos del juego van dentro. |
| `volcar_sav.exe` | Herramienta de consola para comprobar partidas (ver abajo). |

Pruebas automáticas: `cargo test --release --lib`.

### Regenerar los datos del juego (opcional)

Los nombres, las estadísticas de especies, los movimientos, los objetos y los iconos
están en `datos/` y se meten en el `.exe` al compilar. Salen de la ROM (que solo se
lee) y de la traducción. Si cambia la traducción o sale una versión nueva de Boundless:

```powershell
python herramientas/extraer_datos.py
python herramientas/extraer_datos.py "..\Boundless Black 2 v1.0.1.nds" "..\Traduccion_ES"
cargo build --release
```

Lo que lee:
- La ROM `../Boundless Black 2 v1.0.1.nds`: `a/0/1/6` (especies), `a/0/2/1`
  (movimientos), `a/0/2/4` (objetos), `a/0/1/7` (experiencia) y `a/0/0/7` (iconos).
- `../Traduccion_ES/extraido/boundless_en/a002.json`, archivos de texto `0090`
  especies, `0403` movimientos, `0374` habilidades, `0064` objetos, `0027`
  naturalezas y `0398` tipos (la línea es el ID).
- `../Traduccion_ES/traduccion/fase*.json`: si hay nombre en español se usa ese y,
  si no, el inglés.

### Herramienta de consola

```powershell
volcar_sav.exe partida.sav
volcar_sav.exe --identidad partida.sav
volcar_sav.exe --prueba entrada.sav salida.sav
```

- La primera muestra el equipo, las cajas y la mochila.
- `--identidad` abre y guarda sin cambios, y comprueba que el archivo sale igual.
- `--prueba` añade 99 Caramelos Raros, un Gholdengo con Cuerpo Áureo (habilidad 283)
  en la caja 1 y un Sprigatito al equipo, y sube al primero del equipo al nivel 20
  con Rayo. Luego vuelve a leer el archivo.

---

## Formato de la partida de Boundless (investigado)

Todo lo que sigue se ha sacado comparando con un `.sav` real (la partida de prueba
de la traducción) y con el código de la ROM. Los números son posiciones dentro del `.sav`.

### Estructura general: Boundless amplía la partida

| | Negro 2 / Blanco 2 | **Boundless** |
|---|---|---|
| Tamaño de los datos | 0x26000 | **0x362C4** (el `.sav` de melonDS es de 1 MB) |
| Copia de seguridad | — | **0xC5000** (idéntica a la principal) |
| Cajas | 24 | **40** |
| Tabla de sumas | 0x25F00 (74 entradas) | **0x36200 (90 entradas)** |

- Cajas 1-24: `0x400 + i·0x1000`. **Cajas 25-40: `0x25F00 + i·0x1000`.** Cada una
  tiene 30 × 136 bytes = 0xFF0.
- Nombres de las cajas 1-24 en `0x4 + i·0x28`; los de las cajas 25-40, en el bloque
  nuevo `0x35F00 + i·0x28`.
- Mochila `0x18400` (0x9EC), equipo `0x18E00` (0x534), entrenador `0x19400` (0xB0).
- **Sumas de comprobación:** CRC16-CCITT (polinomio 0x1021, inicio 0xFFFF) de los
  datos de cada bloque. Se guarda en `fin + 2` del bloque y se repite en la tabla
  (`0x36200 + 2·índice`, por orden de dirección):
  - índice 0: nombres de las cajas
  - índices 1-24: cajas 1-24
  - índices 25, 26 y 27: mochila, equipo y entrenador
  - índices 73-88: cajas 25-40
  - índice 89: nombres de las cajas 25-40
- Pie de la tabla: en `0x362B4` el contador de guardados (u32); en `0x362B8` el
  tamaño `0x362C4`; en `0x362BC` la marca `0x31053527`; en `0x362C2` el CRC de los
  0xB4 bytes de la tabla.
- El editor lee la copia válida con el contador más alto y, al guardar, escribe esa
  copia en las dos posiciones. Solo reescribe los bloques que han cambiado.

### Pokémon (PK5)

Es el formato normal de la 5.ª generación:
- 136 bytes en caja y 220 en el equipo.
- Los cuatro bloques de 32 bytes se barajan según `((PID >> 13) & 31) % 24`.
- Se cifran con el generador `0x41C64E6D / 0x6073`, usando como semilla la suma
  de comprobación. La parte de equipo se cifra con el PID.
- Un hueco vacío es un PK5 a ceros cifrado con PID 0, igual que lo escribe el juego.

Especies (~1086), movimientos (~920) y objetos (~1200) caben en los campos de
16 bits originales (0x08, 0x28-0x2F y 0x0A). Las formas van en los bits 3-7 de 0x40.

**Habilidades de más de 255** (Boundless tiene 414). El byte original 0x15 no basta.
En el código ARM9 de Boundless (en ITCM, funciones `0x01FFA2A8`, para leer, y
`0x01FFA300`, para escribir) se ve cómo las guarda:

| Posición | Contenido |
|---|---|
| `0x15` | byte bajo de la habilidad (como siempre) |
| `0x43` | byte alto de la habilidad (bytes que no usaba el juego) |
| `0x44-0x47` | marca `42 32 41 01` |

Si la marca no está, la habilidad es solo el byte 0x15. Al poner una habilidad de
menos de 256, el juego borra 0x43-0x47. El editor hace lo mismo.

En los datos de especie (`a/0/1/6`, 76 bytes) pasa algo parecido: las habilidades
1, 2 y oculta están en `0x18-0x1A` y, si en `0x39-0x3B` aparece la marca `42 32 01`,
su byte alto está en `0x35-0x37`. Por ejemplo, Gholdengo tiene `1B 1B 1B` + `01 01 01`,
es decir, 283 = Cuerpo Áureo.

### Mochila

Funciona como en Negro 2: ranuras de 4 bytes (objeto u16 + cantidad u16) sin cifrar.

| Bolsillo | Posición en el bloque | Ranuras |
|---|---|---|
| Objetos | 0x000 | 310 |
| Objetos clave | 0x4D8 | 83 |
| MT y MO | 0x624 | 109 |
| Medicinas | 0x7D8 | 48 |
| Bayas | 0x898 | 64 |

El bolsillo de cada objeto sale de `a/0/2/4`: `(u16 en 0x08 >> 7) & 0xF`.

### Iconos

Los iconos son los de la ROM (`a/0/0/7`, archivo `8 + 2·especie`, NCGR de 32×64).
No he encontrado la tabla que dice qué paleta (de las 3) usa cada icono. Por eso se
dibujan con su forma y sombreado reales, teñidos con el color del tipo principal,
en vez de con colores inventados.

## Limitaciones conocidas

- La forma se elige por número: no hay nombres de formas.
- Los iconos de las formas son los de la especie base.
- No se editan el dinero, las medallas ni la Pokédex.
- No se pueden crear huevos (la casilla «huevo» solo cambia la marca).
- Un Pokémon nuevo empieza con Placaje y Gruñido. Elige sus movimientos en la
  pestaña *Movimientos*.
