<p align="center">
  <img src="assets/logo.svg" width="128" alt="Logo de OryzaLab">
</p>

<h1 align="center">OryzaLab</h1>

<p align="center">
  Editor de partidas para <b>Boundless Black 2</b>.
</p>

OryzaLab lleva el nombre de **Oryza**, la científica de *Pokémon Blanco y Negro*
que investiga los sueños en Ciudad Gres.

Es un editor para Windows y Android (Rust + egui) de los `.sav` de **Boundless Black 2**,
con una interfaz moderna en tema oscuro o claro. Está pensado para hacer pruebas: **no comprueba la legalidad de nada**.

## Descargar e instalar

### Windows

1. Ve a [Releases](https://github.com/SlimeAzar/OryzaLab/releases) y descarga
   `OryzaLab.exe` de la última versión.
2. Ponlo en cualquier carpeta y ábrelo. No necesita instalación ni otras
   librerías: es un único `.exe` para Windows 10/11.
3. Arrastra tu `.sav` a la ventana, o usa *Archivo → Abrir*.

> Guarda una copia de tu partida antes de editarla.

### Android

1. Descarga `OryzaLab-vX.Y.Z.apk` de la última
   [release](https://github.com/SlimeAzar/OryzaLab/releases) en el teléfono y ábrelo.
2. Si Android lo pide, permite instalar aplicaciones de esa fuente (el navegador
   o el gestor de archivos). Sale porque no viene de Google Play.
3. Pulsa *Abrir partida* y elige tu `.sav`.

Hace falta Android 8.0 o posterior. Tiene lo mismo que la de Windows, adaptado a la
pantalla táctil:
- **Tocar** un hueco enseña su ficha y *Ver*, *Colocar* y *Borrar*. **Arrastrar**
  un Pokémon lo mueve o lo intercambia.
- Los botones de abajo cambian entre *Cajas y equipo* y *Editar Pokémon*.
- Al guardar encima del archivo abierto, la partida anterior queda en
  *Archivo → Guardar la copia de seguridad*.
- El randomizer carga la ROM entera en memoria: necesita unos 600 MB libres.
  El registro de cambios se guarda con su propio botón al terminar.
- Solo usa el permiso de Internet, para mirar si hay una versión nueva.

### Actualizaciones

Al abrirse, OryzaLab mira si hay una versión nueva en las releases de este
repositorio. Si la hay, te pregunta si quieres actualizar:
- **Actualizar ahora**: descarga la versión nueva, sustituye al `.exe` y vuelve
  a abrir el programa con la misma partida.
- **Ver novedades**: abre la página de la release.
- **Más tarde**: no hace nada.

En Android, *Descargar* baja el APK nuevo con el navegador; al abrirlo se instala
encima y se conservan los ajustes.

También se puede comprobar a mano en *Opciones → Buscar actualizaciones*. Solo
se consulta la API pública de GitHub (en Windows, con `curl.exe`); no se
envía ningún dato.

## Huevos aleatorios

El botón *Huevos aleatorios* (bajo la caja, o en *Herramientas*) llena los huecos
vacíos de la caja con huevos a punto de abrirse. Salen primeras etapas a nivel 1,
con naturaleza, sexo, habilidad e IV al azar; se puede elegir cuántos, la
probabilidad de shiny, un mínimo de IV perfectos, los movimientos huevo, la
habilidad oculta y si entran los legendarios. *Ocultar qué hay en los huevos*
guarda la sorpresa.

## Randomizer

Abre (o arrastra) una ROM de **Pokémon Negro 2** o **Boundless Black 2**, en
español o en inglés: los datos se leen del propio juego. Se guarda una ROM nueva
(`<nombre> (Random).nds`) y un `.txt` con los cambios; la original no se toca.

- **Pokémon**: estadísticas base, tipos, habilidades y ratio de captura.
- **Iniciales, estáticos e intercambios**: iniciales elegidos a mano,
  aleatorios o básicos que evolucionan dos veces (lo que sale por defecto) (con la opción de verlos antes de
  jugar desmarcando *Ocultos*); legendarios y Pokémon de regalo o del mapa
  aleatorios (legendario por legendario, totalmente aleatorios o de fuerza
  parecida) con cambio de nivel; intercambios con el Pokémon dado (o los dos)
  aleatorio, IV y objeto aleatorios, sin legendarios y, si quieres, pidiendo un
  Pokémon parecido en fuerza al original.
- **Movimientos**: movimientos aleatorios con probabilidad configurable de que
  sean de su tipo (STAB), sin movimientos de daño fijo ni KO directo, un mínimo
  configurable de ataques que hacen daño y de ataques de su tipo entre los 4 que
  conoce cada Pokémon, una pequeña preferencia por su categoría (física o
  especial, según su Ataque y Ataque Especial), y
  potencia, precisión, PP y tipo aleatorios.
- **Añadir más movimientos (experimental, solo Boundless)**: rellena huecos
  vacíos con 54 movimientos que todavía no trae la versión 1.1.0 (Pikaturbo,
  Vasta Fuerza, Telatrampa, Canto Encantador...), con nombre y descripción en el
  idioma de la ROM. Se eligen en una lista con buscador y entran en el reparto de
  movimientos por nivel, MT y tutores. Cada uno usa la animación de un movimiento
  parecido (Pikaturbo, la de Chispa).
  Puede dar errores en el juego. En el editor de partidas solo se pueden elegir
  si se activa *Opciones › Movimientos nuevos (experimental)*.
- **MT/MO y tutores**: movimientos aleatorios en las MT y en los tutores
  (manteniendo los de campo, con un porcentaje mínimo de ataques de daño y sin
  movimientos que rompen el juego) y compatibilidad sin cambios, aleatoria
  prefiriendo su tipo, totalmente aleatoria o total; también todas las MO para
  todos.
- **Entrenadores**: Pokémon aleatorios sin legendarios, número de Pokémon de
  cada combate importante (rival, líderes, Alto Mando y campeón; por defecto 1 en
  el primer combate con el rival, 4 hasta el 1.er gimnasio, 5 hasta el 2.º y
  luego 6, o 5 y 6 en difícil), objetos competitivos opcionales que convienen a
  cada Pokémon (baya contra su debilidad x4, Cinta o Gafas Elección según ataque
  físico o especial, Vidasfera, Banda Focus, Chaleco Asalto...) y, en Boundless,
  quien megaevoluciona recibe otro Pokémon que también megaevolucione.
- **Salvajes**: totalmente aleatorios o cambiando cada especie por otra, sin
  legendarios en las rutas.
- **Objetos**: objetos del suelo (visibles y ocultos) mezclados o aleatorios,
  sin objetos inútiles, MT mezcladas entre ellas y objetos aleatorios en los
  Pokémon salvajes. Con objetos aleatorios también pueden salir MT y, en
  Boundless, megapiedras, cada una con la probabilidad que elijas y sin
  repetirse. Los objetos clave no cambian.
- **Objetos que dan los NPC**: mezclados o aleatorios. No cambian los objetos
  clave, las MT y MO, las megapiedras, los fósiles, las primeras Poké Balls ni
  nada que pida algún evento (se mira en los scripts de la ROM). El archivo de
  cambios dice qué da cada uno y dónde.
- **Tiendas**: objetos aleatorios en el segundo dependiente de cada Centro
  Pokémon (y, si quieres, otras MT en los que venden MT). El dependiente
  principal y las demás tiendas no cambian.
- **Mochila** (solo Boundless): se puede usar contra entrenadores también en
  modo Normal y Reto, no solo en Fácil.
- **Dificultad**: *Normal*, *Difícil* o *Personalizada*. Según las medallas
  limita la suma de estadísticas base (mínima y máxima) por tramo, desde qué
  tramo solo salen evoluciones finales y la potencia máxima de los ataques que se
  aprenden (por defecto, hasta 60 hasta la 2.ª medalla y luego sube poco a poco).
  Solo la personalizada se puede editar.
- Con la misma **semilla** y opciones sale la misma ROM.

## Qué hace

- **Ventana propia**: barra superior integrada con el logo, las pestañas
  *Editor*, *Randomizer* y *Ayuda* (cómo funciona la aplicación),
  el globo terráqueo para elegir idioma, el botón de modo claro/oscuro y los de
  minimizar, maximizar y cerrar. Se mueve
  arrastrando la barra y doble clic la maximiza.
- **Abrir y guardar** el `.sav` de 1 MB sin corromperlo: recalcula el
  CRC de cada bloque cambiado y el de la tabla de sumas, respeta el cifrado de los
  Pokémon de 5.ª generación y deja iguales las dos copias de la partida.
  Si abres y guardas sin tocar nada, el archivo sale **idéntico byte a byte**.
- **Editar sin miedo**:
  - Clic en un hueco solo lo selecciona. Clic derecho → **Ver** carga una **copia**
    del Pokémon en el editor.
    Lo que cambies ahí **no toca la partida** hasta que hagas clic derecho en un
    hueco → **Colocar** (o pulses *Colocar en …*). Clic derecho → **Borrar** lo quita.
  - La cabecera indica de qué hueco es la copia y si tiene *cambios sin colocar*.
    *Descartar cambios* la devuelve a como se cargó.
  - Para crear uno: *Herramientas → Nuevo Pokémon...*, o clic derecho en un hueco
    vacío → *Nuevo Pokémon aquí...*.
  - Arrastrar un Pokémon lo mueve o lo intercambia: el icono sigue al ratón y su
    hueco queda atenuado mientras lo llevas.
- **Distribución**, con tema oscuro o claro y sin emojis:
  - Menú *Archivo / Editar / Herramientas / Opciones*.
  - A la izquierda, pestañas verticales: *Inicio*, *Encuentro*, *Estadísticas*,
    *Movimientos*, *Cosmética* y *EO/Varios*.
  - A la derecha, *Caja* (40 cajas con su **fondo del juego**), *Equipo* y *SAV*.
  - La línea entre las dos mitades **se puede arrastrar** para dar más sitio a las
    cajas o al editor, y el ancho se mantiene al cambiar de caja o de pestaña.
  - La **lupa (− / +)** arriba a la derecha cambia el tamaño de las casillas
    (40 %-160 %), por ejemplo para ver la caja entera.
- **Forma**: lista con solo las formas que tiene la especie (regionales, megas,
  Gigamax...), cada una con sus tipos para reconocerla.
- **Huecos**: icono de la ROM con sus colores reales, nivel, estrella si es shiny
  y punto si lleva objeto. Al pasar el ratón se ve la ficha: Ball, habilidad, EVs,
  IVs, naturaleza, movimientos con su icono de tipo y lugar.
- **Editor**:
  - *Inicio*: especie, mote, experiencia y nivel, naturaleza, forma, objeto,
    habilidad (las 414, con botones para las 3 de la especie), sexo, shiny,
    amistad, idioma (por nombre), PID y huevo.
  - *Encuentro*: juego de origen y lugar **por nombre** (con buscador), Ball con su
    icono, fecha, nivel, encuentro fatídico, tipo de encuentro (4.ª gen.) y
    *Como huevo* (lugar y fecha del huevo).
  - *Estadísticas*: base, IVs, EVs, totales y **tipo y potencia del Poder Oculto**.
  - *Movimientos*: 4 movimientos con PP, Más PP y los iconos de tipo y categoría.
  - *Cosmética*: marcas y estadísticas de concurso.
  - *EO/Varios*: entrenador original, ID, ID secreto y Pokérus.
- **Cabecera del editor**: mote, sexo y shiny arriba; debajo, especie, número de
  la Pokédex nacional y nivel. Los iconos de tipo van bajo el icono del Pokémon.
- **Showdown** (*Herramientas → Showdown*): importar un set desde el portapapeles
  (va al editor para colocarlo) y exportar al portapapeles el Pokémon del editor,
  el equipo o la caja actual. Usa los nombres oficiales completos en inglés
  (sacados de PokéAPI). La forma no se exporta, porque Showdown la escribe en el
  nombre («Wooper-Paldea») y el juego solo guarda su número.
- **Idioma y tema**: el globo terráqueo de la barra superior cambia toda la
  aplicación a español o inglés (también los iconos de tipo); al lado está el
  tema oscuro o claro. Se recuerdan, junto con la lupa, en
  `%APPDATA%\OryzaLab\config.txt`.
- **Aviso al salir** con cambios sin guardar: *Guardar* (en el archivo abierto, con
  copia `.bak`), *No guardar* o *Cancelar*. También avisa si el editor tiene
  cambios sin colocar.
- **Deshacer y rehacer**: **Ctrl+Z** quita el último cambio y, si lo vuelves a
  pulsar, el anterior, y así sucesivamente (hasta 300 pasos). **Ctrl+Y** (o
  Ctrl+Mayús+Z) los vuelve a poner. También en el menú *Editar*. Abarca lo que
  cambia en la partida: colocar, borrar, mover Pokémon y la mochila. Lo que se
  edita en la copia del editor no entra en el historial (para eso está
  *Descartar cambios*). El historial se borra al abrir otra partida.
- **Iconos de objetos** de la ROM en la mochila, en las listas desplegables de
  objetos y Balls, junto al objeto equipado y en la ficha emergente.
- **Mochila**: añadir y quitar objetos (1179) y cantidades en cada bolsillo. Cada
  objeto va a su bolsillo, y hay atajos (p. ej. *Carameloraro x99*).
- **Crear Pokémon** en el hueco elegido o en el primer hueco libre, con el
  entrenador de la partida como EO.
- Nombres **en español** (de la traducción de `Traduccion_ES`) o en inglés.
- Al sobrescribir un archivo crea antes una copia `.bak`. Después de guardar
  vuelve a leer el archivo para comprobarlo.

## Cómo usarlo

1. Ejecuta `OryzaLab.exe` y arrastra el `.sav` a la ventana, o usa *Archivo → Abrir* o pásalo como argumento.
2. Edita lo que quieras. El indicador «● sin guardar» avisa de los cambios.
3. **Guardar como…** (Ctrl+S) para crear un `.sav` nuevo (es lo recomendado).
4. Pon el `.sav` nuevo junto a la ROM con el mismo nombre que ella (por ejemplo
   `Boundless Black 2 v1.0.1 ES - Fase 2.sav`). Cierra el juego antes de
   sustituirlo, para que no vuelva a escribir el `.sav` antiguo al salir.

> Guarda una copia de tu partida antes de probar nada.

## Memoria y motor de dibujo

Por defecto el editor **dibuja con la CPU**, sin la tarjeta gráfica. Usa:
- `winit` para la ventana,
- `egui-winit` para el teclado y el ratón,
- el rasterizador de `egui_software_backend` (paquete `hdrshot-egui-backend`,
  licencia MIT), que solo vuelve a dibujar lo que cambia,
- `softbuffer` para entregar la imagen a Windows.

| Motor | Memoria privada | Notas |
|---|---|---|
| **CPU** (por defecto) | **~30 MB** | No carga el driver de la tarjeta; 0 % de CPU en reposo |
| OpenGL (`glow`) | ~150 MB | Carga el driver (en AMD, `atio6axx.dll` y `amdxc64.dll`) |
| wgpu (primera versión) | ~300 MB | Ya no se usa |

- El motor se cambia en *Opciones → Motor de dibujo* y se aplica al reiniciar.
- También se puede forzar al arrancar con `--gpu` o `--cpu`.
- Si la ventana por CPU no se puede crear, el editor pasa solo a OpenGL.
- El historial de Ctrl+Z solo guarda las cajas que cambian en cada paso.

## Publicar una versión nueva

1. Sube el número de `version` en `Cargo.toml` (por ejemplo `1.1.0`).
2. Compila con `cargo build --release`.
3. Crea una release en GitHub con la etiqueta `v1.1.0` y adjunta
   `target\release\OryzaLab.exe` con ese nombre exacto, un `.zip` con el mismo
   `.exe` y el `.apk` de Android (ver [Compilar el APK](#compilar-el-apk-de-android)).

Los usuarios con una versión anterior verán el aviso la próxima vez que abran
OryzaLab.

## Compilar

Hace falta Rust estable con la herramienta MSVC (en este equipo ya está instalada
con `rustup`, `stable-x86_64-pc-windows-msvc`).

```powershell
cd OryzaLab
cargo build --release
```

Salen dos programas en `target\release\` (el editor es `OryzaLab.exe`):

| Archivo | Para qué sirve |
|---|---|
| `OryzaLab.exe` | El editor. Es un único `.exe` independiente: el runtime de C va enlazado de forma estática (`.cargo/config.toml`) y los datos del juego van dentro. |
| `volcar_sav.exe` | Herramienta de consola para comprobar partidas (ver abajo). |

Pruebas automáticas: `cargo test --release --lib`.

### Compilar el APK de Android

La versión de Android usa el mismo código. Lo que cambia está en `android/` (la
biblioteca, el manifiesto y una clase de Java) y en `src/plataforma/`.

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
python herramientas/crear_apk.py OryzaLab.apk
```

Hacen falta el SDK de Android (build-tools 35 o 36 y una plataforma 35 o 36), el
NDK 27 y un JDK; no se usa Gradle. La clave con la que se firma se lee de
`~/.oryzalab` y no está en el repositorio.

### Regenerar los datos del juego (opcional)

Los nombres, las estadísticas de especies, los movimientos, los objetos y los iconos
están en `datos/` y se meten en el `.exe` al compilar. Salen de la ROM (que solo se
lee) y de la traducción. Si cambia la traducción o sale una versión nueva de Boundless:

```powershell
python herramientas/extraer_datos.py
python herramientas/extraer_datos.py "..\Boundless Black 2 v1.1.0.nds" "..\Traduccion_ES"
cargo build --release
```

Lo que lee:
- La ROM `../Boundless Black 2 v1.1.0.nds`: `a/0/1/6` (especies), `a/0/2/1`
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
volcar_sav.exe --reparar entrada.sav salida.sav
```

- La primera muestra el equipo, las cajas y la mochila.
- `--identidad` abre y guarda sin cambios, y comprueba que el archivo sale igual.
- `--prueba` añade 99 Caramelos Raros, un Gholdengo con Cuerpo Áureo (habilidad 283)
  en la caja 1 y un Sprigatito al equipo, y sube al primero del equipo al nivel 20
  con Rayo. Luego vuelve a leer el archivo.
- `--reparar` recalcula los CRC y los resúmenes SHA-256 de Boundless sin cambiar
  nada más (sirve para arreglar una partida editada con una versión anterior del
  editor o con otra herramienta).

---

## Formato de la partida de Boundless (investigado)

Todo lo que sigue se ha sacado comparando con un `.sav` real (la partida de prueba
de la traducción) y con el código de la ROM. Los números son posiciones dentro del `.sav`.

### Estructura general: Boundless amplía la partida

| | Negro 2 / Blanco 2 | **Boundless** |
|---|---|---|
| Tamaño de los datos | 0x26000 | **0x362C4** (el `.sav` es de 1 MB) |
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

### Resumen SHA-256 de Boundless (¡importante!)

Además de los CRC, Boundless comprueba que la partida principal no se haya
tocado desde fuera. Si no se actualiza este resumen, **el juego da la partida
por borrada** (le pasó a la primera versión del editor, y le pasa a cualquier editor
que no conozca este resumen).

- En `0x80000` y `0xA0000` hay dos ranuras de datos extra (`B2DEXEXT`) que se
  alternan. La válida es la que tiene en `+0x14` el mismo contador de guardados
  que la partida (u32 en `0x362B4`).
- En `+0x34` de la ranura hay un SHA-256 de la partida (código en `0x022030D6`):

  ```
  SHA256( "B2DEX-native-v2\0"
          + por cada bloque i de 0 a 89: u32 i + u32 tamaño + datos del bloque
          + los 0xC4 bytes de 0x36200: tabla de sumas y su pie )
  ```

  Los 90 bloques van seguidos, alineados a 0x100, y cada uno acaba en un pie con
  su CRC en `fin + 2`. El editor los localiza con la tabla de sumas.
- En `+0x54` hay un SHA-256 de la ranura `[0, 0x80 + tamaño)` (tamaño = u32 en
  `+0x0C`), calculado con esos mismos 32 bytes a cero.
- Hay otros datos extra en `0xC0000` / `0xC1000` (`B2DEXNAV`) con su propio hash,
  que no dependen de la partida principal y no se tocan.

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

Los iconos son los de la ROM (`a/0/0/7`, archivo `8 + 2·icono`, NCGR de 32×64), con
sus **colores reales**. Hay 3 paletas compartidas; la que usa cada icono sale del
código del juego (el script `extraer_datos.py` descomprime el ARM9 de la ROM para
leerlas):

| Iconos | Número de icono | Paleta |
|---|---|---|
| Especies originales (hasta la 684) | = especie | tabla de Negro 2 en `0x0209054C` (nibble bajo; el alto es la hembra) |
| Formas originales | `684 + desplazamiento de formas + forma` | misma tabla, posición `686 + desplazamiento + forma` |
| Especies nuevas (710-1085) | `especie + 41` | u16 en `0x02206292 + 2·(especie − 710)`: `paleta << 14 \| nº nacional` |
| Formas de Boundless (megas, regionales, Gigamax...) | tabla de 307 entradas de 14 bytes en `0x02204E08` (especie, forma, ?, archivo de icono, paleta) | |

El código está en `0x021FD110` (paleta) y `0x021FD0C0` (archivo de icono), y
sustituye a la función original en `0x02021034`.

### Iconos de tipo y de categoría

Los tipos (NORMAL, LUCHA, ... HADA) y las categorías de los movimientos (Físico,
Especial, Estado) usan los iconos originales del juego en español:
- Salen de `a/0/8/2`: archivos 34-51 para los tipos (HADA en el 51) y 56-58 para
  Estado, Físico y Especial.
- La paleta está en el archivo 33, que tiene tres filas de 16 colores.
  - Fila 0: Normal, Lucha, Tierra, Roca, Acero, Fuego, Eléctrico y Siniestro.
  - Fila 1: Volador, Veneno, Fantasma, Psíquico y Hielo.
  - Fila 2: Bicho, Planta, Dragón y Hada.
- `extraer_datos.py` los lee de la ROM más reciente de `Traduccion_ES/salida/`,
  que ya trae HADA en español. Si no hay ninguna, usa la ROM de Boundless (en
  inglés). Los guarda en `datos/tipos.bin`.

### Más gráficos y textos de la ROM

- **Fondos de caja**: `a/1/1/7` tiene un mapa común en el archivo 13, los gráficos
  en el 14-37 y las paletas en el 38-61 (todos comprimidos con LZ). El fondo de
  cada caja está en `0x3C4 + caja` (cajas 1-24) y en `0x36180 + (caja - 24)`
  (cajas 25-40). Se guarda el interior de la caja (156×115) en `datos/fondos.bin`.
- **Poké Balls**: tabla (gráfico, paleta) por objeto en la RAM `0x02090D50` (ARM9)
  y archivos de `a/0/2/5`. Las Balls son los objetos 1-16. Están en `datos/balls.bin`.
- **Iconos de objetos** (`datos/objetos.bin`, 4 bits + paleta por objeto):
  - Visto en el código de Boundless (`0x02211170`): los objetos 534, 535 y los
    del 639 en adelante usan los archivos `0x401 + 2k` (gráfico) y `0x402 + 2k`
    (paleta) de `a/0/2/5`.
  - `k` sale de `0x02211070`: se descuentan los objetos de una lista de 288 sin
    icono propio que está en `0x02212C0A`.
  - El resto de objetos usa la tabla original de `0x02090D50`.
- **Lugares**: `0109` (códigos 0-325), `0112` (30000 + i), `0110` (40001 + i) y
  `0111` (60001 + i), en español si la traducción los tiene.
- **Iconos de tipo**: `datos/tipos.bin` lleva primero los españoles (de la
  traducción) y luego los ingleses (de la ROM de Boundless).

## Limitaciones conocidas

- La forma se elige por número: no hay nombres de formas.
- Las formas sin icono propio usan el de la especie base.
- No se editan el dinero, las medallas ni la Pokédex.
- No se pueden crear huevos (la casilla «huevo» solo cambia la marca).
- Un Pokémon nuevo empieza con Placaje y Gruñido. Elige sus movimientos en la
  pestaña *Movimientos*.
- Los fondos de caja se ven pero no se cambian desde el editor.
- El tipo de encuentro solo tiene sentido para Pokémon de 4.ª generación.
