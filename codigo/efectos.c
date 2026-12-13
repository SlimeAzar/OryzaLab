// Efectos de los movimientos añadidos a Boundless Black 2.
//
// Código propio que se añade al final del módulo de movimientos de a/0/6/5 (ver
// docs/movimientos_nuevos.md). Se compila con codigo/compilar.py, que genera
// efectos.bin y efectos.txt; el randomizer incrusta esos dos archivos.
//
// Un efecto es una lista de {evento, función}. El juego la llama con el
// Pokémon que usa el movimiento (`yo`) y 7 palabras de memoria (`w`) propias
// del objeto de evento. Con w[6] != 0 el objeto no se quita al acabar el
// movimiento: dura hasta que el Pokémon sale del combate o se quita a mano.

typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
typedef int s32;
typedef signed char s8;

typedef struct Mon Mon;
typedef struct Item Item;
typedef struct { void *a, *b, *pokeCon, *cola; u32 turno; } Flujo;
typedef void (*Fn)(Item *, Flujo *, u32, s32 *);
typedef struct { u32 evento; Fn fn; } Ev;

// Funciones del juego (Negro 2, ov167 y arm9; no cambian entre versiones)
#define F(dir, ret, ...) ((ret(*)(__VA_ARGS__))((dir) | 1))
#define valor F(0x21bcf70, s32, u32)
#define cambia F(0x21bced0, s32, u32, s32)
#define multiplica F(0x21bcf18, void, u32, s32)
#define abre F(0x21ac3e4, void *, Flujo *, u32, u32)
#define cierra F(0x21ac408, void, Flujo *, void *)
#define texto F(0x21ac378, void, void *, u32, u32)
#define texto_arg F(0x21ac3a0, void, void *, u32)
#define mon F(0x21ab834, Mon *, Flujo *, u32)
#define dato F(0x21bb1b4, s32, Mon *, u32)
#define debilitado F(0x21bb368, s32, Mon *)
#define tiene_estado F(0x21bbac4, s32, Mon *, u32)
#define marca_turno F(0x21bb3b0, s32, Mon *, u32)
#define es_tipo F(0x21bb014, s32, Mon *, u32)
#define parte_ps F(0x21bd388, s32, Mon *, u32)
#define clima F(0x21abdc8, u32, Flujo *)
#define efecto_campo F(0x21d5a74, s32, u32)
#define bando F(0x219d31c, u32, u32)
#define item_nuevo F(0x21bc71c, Item *, u32, u32, u32, u32, u32, const Ev *, u32)
#define item_quita F(0x21bc850, void, Item *)
#define item_busca F(0x21bcb3c, Item *, u32, u32)
#define item_sig F(0x21bcb70, Item *, Item *)
#define item_sub F(0x21bc8b8, u32, Item *)
#define item_salta F(0x21bcb30, void, Item *, void *)
#define flotando F(0x21aaa24, s32, Flujo *, Mon *, s32)
#define presentes F(0x21abaa8, u32, Flujo *, u32, u8 *)
#define puesto F(0x21ab840, u32, Flujo *, u32)
#define azar F(0x21bd0c0, u32, u32)
#define estado_normal F(0x21bd52c, u32, u32)
#define estado_de F(0x21bd5b0, u32, u32)
#define estado_turnos F(0x21ce180, u32, u32)
#define accion_pendiente F(0x21abb8c, s32, Flujo *, u32, u32 *)
#define accion_mov F(0x21bdb68, u32, u32 *)
#define mov_dana F(0x202186c, s32, u32)
#define mov_prioridad F(0x21a0380, u32, Flujo *, u32, Mon *)
#define rompe_sustituto F(0x21a7c70, void, Flujo *, Mon *)
#define hay_sustituto F(0x21bc57c, s32, Mon *)
#define puede_cambiar F(0x21bb514, s32, Mon *, u32, s32)
#define clima_extra F(0x21a76c0, u32, Flujo *, u32, Mon *)
#define mov_marca F(0x2021410, s32, u32, u32)
#define mov_anterior F(0x21bbfa8, u32, Mon *)
#define mov_usado F(0x21bbfb8, u32, Mon *)
#define mov_hueco F(0x21baf78, u32, Mon *, u32)
#define mov_pp F(0x21bad84, u32, Mon *, u32)
#define estado_actual F(0x21bbaa8, u32, Mon *)
#define hay_reserva F(0x21aba64, s32, Flujo *, u32)
#define una_vez F(0x21aba8c, s32, Flujo *)
#define entrenador F(0x219c648, u32, u32)
#define objetivo_de F(0x21abb70, u32, Flujo *, u32, u32)
#define mon_en F(0x219d180, Mon *, void *, u32)
#define id_de F(0x21bac40, u32, Mon *)
#define hHaze F(0x21c6584, void, Item *, Flujo *, u32, s32 *)

// Funciones de Boundless para los campos (módulo 846; 1018 desde la v1.1.0).
// Cambian de sitio entre versiones: el randomizer cambia estas dos palabras
// por la dirección del hueco con la función que lee el campo (la del tipo va
// en el siguiente) y por lo que hay de ella a la de «subió este turno».
static const volatile u32 puente[2] = { 0xB0E50000, 0xB0E50001 };
#define HUECOS ((u32 *)puente[0])
#define campo() (((u32(*)(void))HUECOS[0])())
#define campo_tipo() (((u32(*)(void))HUECOS[1])())
#define subio_este_turno(id) (((s32(*)(u32))(HUECOS[0] + puente[1]))(id))

enum { ELECTRICO = 1, HIERBA, NIEBLA, PSIQUICO };
enum { SOL = 1, LLUVIA, NIEVE, ARENA };
enum { T_VENENO = 3, T_FUEGO = 9, T_PLANTA = 11, T_FANTASMA = 7 };

// Variables de los eventos
enum { V_MON = 2, V_ATAQUE = 3, V_DEFENSA = 4, V_NUM = 5, V_OBJ = 6, V_MOV = 0x12, V_TIPO = 0x16, V_BLANCO = 0x1B,
       V_ESTADO = 0x1D, V_ESTADO_PAR = 0x1E, V_FALLO = 0x22, V_PROB = 0x26, V_GOLPES = 0x2A, V_POT = 0x30,
       V_POT_X = 0x31, V_RATIO = 0x35, V_EFICAZ = 0x38, V_TEXTO = 0x3F, V_SIN_EFECTO = 0x40, V_FALLA = 0x41,
       V_REPITE = 0x42, V_BLOQUEO = 0x47, V_MARCA = 0x51 };

// Eventos
enum { E_INICIO = 3, E_FIN = 4, E_FALLO_TARDE = 0x1F, E_FALLA = 0x21, E_EJECUTA = 0x24, E_EJECUTADO = 0x27,
       E_PARAM = 0x28, E_ATRAE = 0x2A, E_SIN_EFECTO2 = 0x2C, E_GOLPES = 0x35, E_CRITICO = 0x36, E_POT_BASE = 0x37,
       E_POT = 0x38, E_DANO = 0x47, E_TRAS_DANO = 0x4D, E_TEXTO_ESTADO = 0x61, E_ESTADO_SEG = 0x62,
       E_PON_ESTADO = 0x64, E_FIN_TURNO = 0x77, E_GOLPE_PS = 0x83, E_GOLPE = 0x85, E_CAMBIO = 0x86, E_CAMPO = 0x9E,
       E_ESTADO = 0xA0, E_BANDO = 0xA1 };

// Posiciones de un grupo de Pokémon
enum { RIVALES = 6 << 8, EQUIPO = 7 << 8, TODOS = 8 << 8 };

#define H(nombre) static void nombre(Item *it, Flujo *f, u32 yo, s32 *w)
#define SOLO_YO if ((u32)valor(V_ATAQUE) != yo) return

// Mensajes propios, añadidos al final del texto 18 (tres frases cada uno)
enum { M_ALQUITRAN = 1300 };

static void mensaje(Flujo *f, u32 yo, u32 n, u32 quien) {
    u8 *p = abre(f, 4, yo);
    texto(p + 4, 2, n);
    texto_arg(p + 4, quien);
    cierra(f, p);
}

// Sube o baja `n` niveles la estadística `e` de `quien`
static void nivel(Flujo *f, u32 yo, u32 quien, u32 e, s32 n, u32 avisa) {
    u8 *p = abre(f, 14, yo);
    *(u32 *)(p + 4) = e;
    p[12] = n;
    p[14] = avisa;
    p[15] = 1;
    p[16] = quien;
    cierra(f, p);
}

// Sube `n` niveles cada estadística marcada en `cuales` (bit 1 = Ataque, 2 =
// Defensa, 3 = At. Esp., 4 = Def. Esp., 5 = Velocidad)
static void niveles(Flujo *f, u32 yo, u32 cuales, s32 n) {
    u32 e;
    for (e = 1; e < 6; e++)
        if (cuales >> e & 1) nivel(f, yo, yo, e, n, 1);
}

static void pon_estado(Flujo *f, u32 yo, u32 quien, u32 estado, u32 par, u32 msg) {
    u8 *p = abre(f, 12, yo);
    *(u32 *)(p + 4) = estado;
    *(u32 *)(p + 8) = par;
    p[15] = quien;
    if (msg) {
        texto(p + 0x14, 2, msg);
        texto_arg(p + 0x14, quien);
    }
    cierra(f, p);
}

static void cura_estado(Flujo *f, u32 yo, u32 quien, u32 estado) {
    u8 *p = abre(f, 11, yo);
    *(u32 *)(p + 4) = estado;
    p[8] = quien;
    p[20] = 1;
    cierra(f, p);
}

// ¿Está en el suelo? (Volador, Levitación, Gravedad, Globo Helio...)
static s32 en_suelo(Flujo *f, u32 id) {
    Mon *m = mon(f, id);
    u32 hab = dato(m, 0x10);
    s32 vuela = es_tipo(m, 2) || ((hab == 26 || hab == 312) && !tiene_estado(m, 0x10));
    return !flotando(f, m, vuela);
}

static Item *busca(u32 id, u32 sub) {
    Item *i = item_busca(0, id);
    while (i && item_sub(i) != sub) i = item_sig(i);
    return i;
}

// ---- Potencia -----------------------------------------------------------

H(vasta_fuerza_pot) {
    SOLO_YO;
    if (campo() == PSIQUICO && en_suelo(f, yo)) multiplica(V_POT_X, 0x1800);
}
// En campo psíquico golpea a los dos rivales
H(vasta_fuerza_obj) {
    if ((u32)valor(V_MON) == yo && campo() == PSIQUICO && en_suelo(f, yo)) cambia(V_BLANCO, 5);
}
const Ev ev_vasta_fuerza[] = { { E_PARAM, vasta_fuerza_obj }, { E_POT, vasta_fuerza_pot } };

H(alto_voltaje) {
    SOLO_YO;
    if (campo() == ELECTRICO && en_suelo(f, valor(V_DEFENSA))) multiplica(V_POT_X, 0x2000);
}
const Ev ev_alto_voltaje[] = { { E_POT, alto_voltaje } };

H(pulso_tipo) {
    if ((u32)valor(V_MON) == yo && campo() && en_suelo(f, yo)) cambia(V_TIPO, campo_tipo() & 0xFF);
}
H(pulso_pot) {
    SOLO_YO;
    if (campo() && en_suelo(f, yo)) multiplica(V_POT_X, 0x2000);
}
const Ev ev_pulso_campo[] = { { E_PARAM, pulso_tipo }, { E_POT, pulso_pot } };

H(bruma_explosiva) {
    SOLO_YO;
    if (campo() == NIEBLA && en_suelo(f, yo)) multiplica(V_POT_X, 0x1800);
}
// Bruma Explosiva: los tres manejadores de Explosión y el campo de niebla
const Ev ev_bruma_explosiva[] = { { 0x45, (Fn)0x21c7605 }, { E_EJECUTA, (Fn)0x21c762d },
                                  { E_EJECUTADO, (Fn)0x21c7649 }, { E_POT, bruma_explosiva } };

// ---- Tras el golpe ------------------------------------------------------

// Impedir la huida: el estado 0x16 va en los datos; aquí, el mensaje y que no
// afecte a los de tipo Fantasma
H(atrapa_texto) {
    SOLO_YO;
    if (valor(V_ESTADO) == 0x16) {
        void *t = (void *)valor(V_TEXTO);
        texto(t, 2, 0x368);
        texto_arg(t, valor(V_DEFENSA));
    }
}
H(atrapa) {
    SOLO_YO;
    if (es_tipo(mon(f, valor(V_DEFENSA)), T_FANTASMA)) cambia(V_FALLA, 1);
}
const Ev ev_atrapa[] = { { E_PON_ESTADO, atrapa }, { E_TEXTO_ESTADO, atrapa_texto } };

// Canto Encantador: la confusión va en los datos; se anula si el objetivo no
// ha subido ninguna estadística este turno
H(canto_encantador) {
    SOLO_YO;
    if (!subio_este_turno(valor(V_DEFENSA))) cambia(V_FALLA, 1);
}
const Ev ev_canto_encantador[] = { { E_PON_ESTADO, canto_encantador } };

H(psicorruido) {
    u32 id;
    SOLO_YO;
    if (valor(V_BLOQUEO)) return;
    id = valor(V_OBJ);
    if (!debilitado(mon(f, id))) pon_estado(f, yo, id, 0xF, estado_turnos(2), 0x371);
}
const Ev ev_psicorruido[] = { { E_GOLPE_PS, psicorruido } };

// Glaceoprisma, Espeaura, Umbreozona y Sylveotornado: el efecto de Niebla,
// Pantalla de Luz, Reflejo y Aromaterapia después del golpe
const Ev ev_glaceoprisma[] = { { E_GOLPE, (Fn)0x21c6585 } };
const Ev ev_espeaura[] = { { E_GOLPE, (Fn)0x21cab51 } };
const Ev ev_umbreozona[] = { { E_GOLPE, (Fn)0x21cab0d } };
const Ev ev_sylveotornado[] = { { E_GOLPE, (Fn)0x21ca165 } };

// ---- Campo --------------------------------------------------------------

H(allanador_falla) {
    if ((u32)valor(V_MON) == yo && !campo()) cambia(V_FALLO, 0x1A);
}
H(allanador_quita) {
    u32 *p;
    SOLO_YO;
    if (!campo()) return;
    p = abre(f, 28, yo);
    p[1] = 0x100;
    cierra(f, p);
}
const Ev ev_allanador[] = { { E_FALLO_TARDE, allanador_falla }, { E_GOLPE, allanador_quita } };

// ---- Efectos que duran --------------------------------------------------

enum { SUB = 0x2000 }; // para no confundirlos con los movimientos

// Alquitranazo: el objetivo recibe el doble de los ataques de Fuego
H(alquitran_dano) {
    if ((u32)valor(V_DEFENSA) == yo && valor(V_TIPO) == T_FUEGO) multiplica(V_RATIO, 0x2000);
}
static const Ev ev_alquitran[] = { { E_DANO, alquitran_dano } };

static s32 *dura(u32 id, u32 sub, const Ev *e, u32 n) {
    s32 *d;
    Item *i = item_nuevo(0, SUB | sub, 0, 0, id, e, n);
    if (!i) return 0;
    d = (s32 *)((u8 *)i + 0x1C);
    d[6] = 1;
    return d;
}

H(alquitranazo) {
    u32 id;
    SOLO_YO;
    id = valor(V_OBJ);
    nivel(f, yo, id, 5, -1, 1);
    if (!busca(id, SUB | 749) && dura(id, 749, ev_alquitran, 1)) mensaje(f, yo, M_ALQUITRAN, id);
}
const Ev ev_alquitranazo[] = { { E_ESTADO, alquitranazo } };

// Aguzar: crítico seguro hasta que acabe el turno siguiente
H(aguzado) {
    SOLO_YO;
    if (f->turno <= (u32)w[0] + 1) cambia(V_MARCA, 1);
    else item_quita(it);
}
static const Ev ev_aguzado[] = { { E_CRITICO, aguzado } };
H(aguzar) {
    Item *i;
    s32 *d;
    SOLO_YO;
    if ((i = busca(yo, SUB | 673))) item_quita(i);
    d = dura(yo, 673, ev_aguzado, 1);
    if (d) d[0] = f->turno;
    mensaje(f, yo, 616, yo);
}
const Ev ev_aguzar[] = { { E_ESTADO, aguzar } };

// Telatrampa: protección; baja la Velocidad a quien haga contacto
H(tela_inicio) {
    static const u16 otros[] = { 182, 197, 203, 469, 501, 588, 596, 661, 792, 852 };
    u32 m, i;
    u8 *p;
    SOLO_YO;
    m = mov_anterior(mon(f, yo));
    for (i = 0; i < sizeof otros / 2; i++)
        if (m == otros[i]) return;
    p = abre(f, 38, yo);
    p[4] = yo;
    p[5] = 3;
    p[6] = 0;
    cierra(f, p);
}
H(tela_contacto) {
    u32 m;
    if ((u32)valor(V_DEFENSA) != yo || !w[6]) return;
    m = valor(V_MOV);
    if (mov_marca(m, 3) && mov_marca(m, 0) && marca_turno(mon(f, yo), 7)) w[0] = valor(V_ATAQUE) + 1;
}
H(tela_baja) {
    u32 id = valor(V_MON);
    if (!w[0] || (u32)w[0] != id + 1) return;
    w[0] = 0;
    if (id != yo && marca_turno(mon(f, yo), 7) && !debilitado(mon(f, id))) nivel(f, yo, id, 5, -1, 0);
}
H(tela_pon) {
    SOLO_YO;
    F(0x21c942c, void, Item *, Flujo *, u32, s32 *)(it, f, yo, w); // como Protección
    w[0] = 0;
    w[6] = 1;
}
H(tela_fin) {
    if ((u32)valor(V_MON) == yo) item_quita(it);
}
const Ev ev_telatrampa[] = { { E_INICIO, tela_inicio }, { E_FALLO_TARDE, (Fn)0x21c939d }, { E_FALLA, (Fn)0x21c93f5 },
                             { E_ESTADO, tela_pon }, { E_SIN_EFECTO2, tela_contacto }, { E_FIN, tela_baja },
                             { E_FIN_TURNO, tela_fin } };

// ---- Movimientos de estado ----------------------------------------------

H(fertilizante) {
    u8 ids[6];
    u32 i, n;
    SOLO_YO;
    n = presentes(f, TODOS | puesto(f, yo), ids);
    for (i = 0; i < n; i++)
        if (es_tipo(mon(f, ids[i]), T_PLANTA) && en_suelo(f, ids[i])) {
            nivel(f, yo, ids[i], 1, 1, 1);
            nivel(f, yo, ids[i], 3, 1, 1);
        }
}
const Ev ev_fertilizante[] = { { E_CAMPO, fertilizante } };

H(plegaria_lunar) {
    u8 ids[6];
    u32 i, n;
    SOLO_YO;
    n = presentes(f, EQUIPO | puesto(f, yo), ids);
    for (i = 0; i < n; i++) {
        Mon *m = mon(f, ids[i]);
        if (dato(m, 13) < dato(m, 14)) {
            u8 *p = abre(f, 5, yo);
            *(u16 *)(p + 4) = parte_ps(m, 4);
            p[6] = ids[i];
            texto(p + 8, 2, 0x183);
            texto_arg(p + 8, ids[i]);
            cierra(f, p);
        }
        if (estado_actual(m)) cura_estado(f, yo, ids[i], 36);
    }
}
const Ev ev_plegaria_lunar[] = { { E_ESTADO, plegaria_lunar } };

H(balsamo_osado) {
    SOLO_YO;
    if (estado_actual(mon(f, yo))) cura_estado(f, yo, yo, 36);
    niveles(f, yo, 1 << 3 | 1 << 4, 1);
}
const Ev ev_balsamo_osado[] = { { E_ESTADO, balsamo_osado } };

H(decalcomania) {
    static const u16 no[] = { 25, 121, 59, 122, 176, 161, 149, 150, 36 };
    u8 ids[6];
    u32 i, k, n, de, hab;
    SOLO_YO;
    de = valor(V_OBJ);
    hab = dato(mon(f, de), 0x10);
    for (i = 0; i < sizeof no / 2; i++)
        if (hab == no[i]) return;
    n = presentes(f, EQUIPO | puesto(f, yo), ids);
    for (k = 0; k < n; k++) {
        u8 *p;
        if (ids[k] == de) continue;
        p = abre(f, 31, yo);
        *(u16 *)(p + 4) = hab;
        p[6] = ids[k];
        texto(p + 12, 2, 0x26B);
        texto_arg(p + 12, ids[k]);
        texto_arg(p + 12, de);
        texto_arg(p + 12, hab);
        cierra(f, p);
    }
}
const Ev ev_decalcomania[] = { { E_ESTADO, decalcomania } };

static void nieva(Flujo *f, u32 yo) {
    u8 *p = abre(f, 29, yo);
    p[4] = NIEVE;
    p[5] = clima_extra(f, NIEVE, mon(f, yo)) + 5;
    cierra(f, p);
}
H(paisaje_nevado) {
    SOLO_YO;
    nieva(f, yo);
}
const Ev ev_paisaje_nevado[] = { { E_CAMPO, paisaje_nevado } };

H(fria_acogida) {
    u8 *p;
    SOLO_YO;
    nieva(f, yo);
    if (!hay_reserva(f, yo) || !una_vez(f)) return;
    p = abre(f, 41, yo);
    p[4 + 80] = yo;
    texto(p + 4, 2, 0x302);
    texto_arg(p + 4, yo);
    texto_arg(p + 4, entrenador(yo));
    cierra(f, p);
}
const Ev ev_fria_acogida[] = { { E_CAMPO, fria_acogida } };

// Palma Rauda: solo si el objetivo va a atacar con prioridad
H(palma_rauda) {
    u32 id, accion[2], m;
    Mon *o;
    SOLO_YO;
    id = valor(V_DEFENSA);
    o = mon(f, id);
    if (!marca_turno(o, 3) && accion_pendiente(f, id, accion)) {
        m = accion_mov(accion);
        // 7 es la prioridad normal
        if (m && mov_dana(m) && mov_prioridad(f, m, o) > 7) return;
    }
    if (cambia(V_SIN_EFECTO, 1)) texto((void *)valor(V_TEXTO), 1, 0x47);
}
const Ev ev_palma_rauda[] = { { E_SIN_EFECTO2, palma_rauda } };

// Cura Floral: con campo de hierba cura 2/3 en vez de la mitad
H(cura_floral) {
    if (campo() == HIERBA) cambia(V_RATIO, 0xAAB);
}
const Ev ev_cura_floral[] = { { 0x8F, cura_floral } };

// ---- Tabla: {movimiento, n.º de eventos, lista} --------------------------

typedef struct { u16 mov, n; const Ev *e; } Entrada;
#define E(m, l) { m, sizeof(l) / sizeof(Ev), l }
__attribute__((section(".tabla"), used)) const Entrada tabla[] = {
    E(563, ev_fertilizante), E(677, ev_atrapa), E(673, ev_aguzar), E(736, ev_espeaura), E(737, ev_umbreozona),
    E(739, ev_glaceoprisma), E(740, ev_sylveotornado), E(749, ev_alquitranazo), E(797, ev_vasta_fuerza),
    E(798, ev_allanador), E(802, ev_bruma_explosiva), E(804, ev_alto_voltaje), E(805, ev_pulso_campo),
    E(849, ev_plegaria_lunar), E(850, ev_balsamo_osado), E(852, ev_telatrampa), E(867, ev_decalcomania),
    E(881, ev_fria_acogida), E(883, ev_paisaje_nevado), E(914, ev_canto_encantador), E(917, ev_psicorruido),
    E(918, ev_palma_rauda), E(666, ev_cura_floral),
};
