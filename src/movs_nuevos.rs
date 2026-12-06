//! Movimientos que faltan en Boundless (experimental).
//!
//! Boundless ya tiene un hueco por número nacional (920), pero 247 están vacíos
//! («-----»). Aquí se rellenan los que el juego puede hacer solo con los datos
//! del movimiento: se copia un movimiento parecido, se cambian algunos bytes y
//! se le pone nombre y descripción.
//!
//! Animaciones: desde el 561 el juego solo anima los movimientos que están en
//! una tabla de Boundless (ver «Animaciones de los movimientos desde el 561»);
//! cada movimiento nuevo se añade a ella con la animación clásica de uno
//! parecido. Los archivos de animación de cada hueco no se tocan.
//!
//! Datos (a/0/2/1, 36 bytes): 0 tipo, 1 calidad, 2 categoría, 3 potencia,
//! 4 precisión, 5 PP, 6 prioridad, 7 golpes, 8 estado, 0xA prob. del estado,
//! 0xB-0xD duración, 0xE crítico, 0xF retroceso, 0x10 efecto, 0x12 drenaje,
//! 0x14 objetivo, 0x15-0x17 estadísticas, 0x18-0x1A niveles, 0x1B-0x1D prob.,
//! 0x20 marcas.

use crate::rom::{escribir_textos, textos_crudos, Narc, Nds};

pub struct MovNuevo {
    pub id: u16,
    pub es: &'static str,
    pub en: &'static str,
    pub desc_es: &'static str,
    pub desc_en: &'static str,
    /// Movimiento del que se copian los datos
    base: u16,
    /// Bytes que cambian respecto al movimiento base: (posición, valor)
    cambios: &'static [(u8, u8)],
}

// Posiciones
const TIPO: u8 = 0;
const CALIDAD: u8 = 1;
const CAT: u8 = 2;
const POT: u8 = 3;
const PREC: u8 = 4;
const PP: u8 = 5;
const PRIO: u8 = 6;
const GOLPES: u8 = 7;
const ESTADO: u8 = 8;
const PROB: u8 = 0xA;
const DURACION: u8 = 0xB;
const TURNOS_MIN: u8 = 0xC;
const TURNOS_MAX: u8 = 0xD;
const CRIT: u8 = 0xE;
const RETROCESO: u8 = 0xF;
const EFECTO: u8 = 0x10;
const OBJETIVO: u8 = 0x14;
const STAT1: u8 = 0x15;
const STAT2: u8 = 0x16;
const STAT3: u8 = 0x17;
const NIVEL1: u8 = 0x18;
const NIVEL2: u8 = 0x19;
const PROB_STAT: u8 = 0x1B;
const MARCAS: u8 = 0x20;
const MARCAS2: u8 = 0x21;

// Tipos
const NORMAL: u8 = 0;
const LUCHA: u8 = 1;
const VOLADOR: u8 = 2;
const FUEGO: u8 = 9;
const SINIESTRO: u8 = 16;
const VENENO: u8 = 3;
const TIERRA: u8 = 4;
const FANTASMA: u8 = 7;
const ACERO: u8 = 8;
const AGUA: u8 = 10;
const PLANTA: u8 = 11;
const ELECTRICO: u8 = 12;
const PSIQUICO: u8 = 13;
const HIELO: u8 = 14;
const DRAGON: u8 = 15;
const HADA: u8 = 17;

const FISICO: u8 = 1;
const ESPECIAL: u8 = 2;
const AMBOS_RIVALES: u8 = 5;
const ALIADO: u8 = 2;
const TODOS: u8 = 4;
const MENOS1: u8 = 0xFF;

pub const GRUPO_A: &[MovNuevo] = &[
    MovNuevo {
        id: 570,
        es: "Carga Parábola",
        en: "ParabolicCharge",
        desc_es: "Ataca a todos los que lo rodean y\nrecupera la mitad del daño causado.",
        desc_en: "The user attacks everything around it.\nThe user's HP is restored by half the\ndamage taken by those hit.",
        base: 202,
        cambios: &[(TIPO, ELECTRICO), (POT, 65), (PP, 20), (OBJETIVO, TODOS)],
    },
    MovNuevo {
        id: 606,
        es: "Celebración",
        en: "Celebrate",
        desc_es: "El Pokémon te felicita en un día\nmuy especial.",
        desc_en: "The Pokémon congratulates you on your\nspecial day!",
        base: 150,
        cambios: &[],
    },
    MovNuevo {
        id: 607,
        es: "Manos Juntas",
        en: "Hold Hands",
        desc_es: "El Pokémon y su aliado se dan la mano.\nLes produce una gran alegría.",
        desc_en: "The user and an ally hold hands. This\nmakes them very happy.",
        base: 270,
        cambios: &[(PRIO, 0), (PP, 40)],
    },
    MovNuevo {
        id: 616,
        es: "Fuerza Telúrica",
        en: "Land's Wrath",
        desc_es: "Acumula energía de la tierra y la\nconcentra para atacar a los rivales.",
        desc_en: "The user gathers the energy of the land\nand focuses that power on opposing\nPokémon to damage them.",
        base: 157,
        cambios: &[(TIPO, TIERRA), (POT, 90), (PREC, 100), (PP, 10), (RETROCESO, 0), (EFECTO, 0)],
    },
    MovNuevo {
        id: 617,
        es: "Luz Aniquilad.",
        en: "Light of Ruin",
        desc_es: "Dispara un potente rayo de luz, pero el\nusuario también recibe la mitad del\ndaño causado.",
        desc_en: "The user fires a powerful beam of light.\nThis also damages the user quite a lot.",
        base: 457,
        cambios: &[(TIPO, HADA), (CAT, ESPECIAL), (POT, 140), (PREC, 90), (PP, 5), (MARCAS, 0x48)],
    },
    MovNuevo {
        id: 665,
        es: "Martillo Hielo",
        en: "Ice Hammer",
        desc_es: "Golpea con su pesado puño. Baja 1 nivel\nla Velocidad del usuario.",
        desc_en: "The user swings and hits with its strong,\nheavy fist. It lowers the user's Speed,\nhowever.",
        base: 359,
        cambios: &[(TIPO, HIELO)],
    },
    MovNuevo {
        id: 672,
        es: "Hilo Venenoso",
        en: "Toxic Thread",
        desc_es: "Lanza hilos venenosos que envenenan al\nobjetivo y bajan 1 nivel su Velocidad.",
        desc_en: "The user shoots poisonous threads to\npoison the target and lower the target's\nSpeed stat.",
        base: 207,
        cambios: &[(TIPO, VENENO), (PREC, 100), (PP, 20), (ESTADO, 5), (DURACION, 1), (TURNOS_MIN, 0), (TURNOS_MAX, 0), (STAT1, 5), (NIVEL1, MENOS1)],
    },
    MovNuevo {
        id: 688,
        es: "Patada Tropical",
        en: "Trop Kick",
        desc_es: "Patada tropical e intensa. Baja 1 nivel\nel Ataque del objetivo.",
        desc_en: "The user lands an intense kick of\ntropical origins on the target. This\nalso lowers the target's Attack stat.",
        base: 490,
        cambios: &[(TIPO, PLANTA), (POT, 70), (PP, 15), (STAT1, 1)],
    },
    MovNuevo {
        id: 691,
        es: "Fragor Escamas",
        en: "Clanging Scales",
        desc_es: "Frota sus escamas con un estruendo que\ndaña a los rivales. Baja 1 nivel la\nDefensa del usuario.",
        desc_en: "The user rubs its scales and makes a huge\nnoise to attack opposing Pokémon. It\nlowers the user's Defense stat.",
        base: 315,
        cambios: &[(TIPO, DRAGON), (POT, 110), (PREC, 100), (PP, 5), (OBJETIVO, AMBOS_RIVALES), (STAT1, 2), (NIVEL1, MENOS1), (MARCAS, 0x48), (MARCAS2, 0x01)],
    },
    MovNuevo {
        id: 708,
        es: "Hueso Sombrío",
        en: "Shadow Bone",
        desc_es: "Golpea con un hueso poseído. Tiene un\n20 % de probabilidad de bajar 1 nivel\nla Defensa del objetivo.",
        desc_en: "The user attacks by beating the target\nwith a bone that contains a spirit. This\nmay also lower the target's Defense stat.",
        base: 242,
        cambios: &[(TIPO, FANTASMA), (POT, 85), (PP, 10), (MARCAS, 0x48)],
    },
    MovNuevo {
        id: 729,
        es: "Pikaturbo",
        en: "Zippy Zap",
        desc_es: "Embestida eléctrica a gran velocidad.\nSiempre ataca primero y siempre asesta\nun golpe crítico.",
        desc_en: "The user attacks the target with bursts\nof electricity at high speed. This move\nalways goes first and is a critical hit.",
        base: 98,
        cambios: &[(TIPO, ELECTRICO), (POT, 50), (PP, 15), (PRIO, 2), (CRIT, 6)],
    },
    MovNuevo {
        id: 730,
        es: "Salpikasurf",
        en: "Splishy Splash",
        desc_es: "Carga una gran ola de electricidad. Tiene\nun 30 % de probabilidad de paralizar\na los rivales.",
        desc_en: "The user charges a huge wave with\nelectricity and hits the foes with it.\nThis may also leave them with paralysis.",
        base: 85,
        cambios: &[(TIPO, AGUA), (POT, 90), (PP, 15), (PROB, 30), (OBJETIVO, AMBOS_RIVALES)],
    },
    MovNuevo {
        id: 731,
        es: "Pikapicado",
        en: "Floaty Fall",
        desc_es: "Flota en el aire y cae en picado. Tiene\nun 30 % de probabilidad de hacer\nretroceder al objetivo.",
        desc_en: "The user floats in the air, and then\ndives at a steep angle to attack. This\nmay also make the target flinch.",
        base: 403,
        cambios: &[(CAT, FISICO), (POT, 90), (PREC, 95), (PP, 15), (MARCAS, 0x49)],
    },
    MovNuevo {
        id: 733,
        es: "Vapodrenaje",
        en: "Bouncy Bubble",
        desc_es: "Lanza burbujas de agua. Recupera la\nmitad del daño causado.",
        desc_en: "The user attacks by shooting water\nbubbles at the target. It then absorbs\nwater and restores its HP.",
        base: 202,
        cambios: &[(TIPO, AGUA), (POT, 60), (PP, 20)],
    },
    MovNuevo {
        id: 734,
        es: "Joltioparálisis",
        en: "Buzzy Buzz",
        desc_es: "Lanza una descarga eléctrica que\nparaliza al objetivo.",
        desc_en: "The user shoots a jolt of electricity\nto attack the target. This also leaves\nthe target with paralysis.",
        base: 85,
        cambios: &[(POT, 60), (PP, 20), (PROB, 100)],
    },
    MovNuevo {
        id: 735,
        es: "Flarembestida",
        en: "Sizzly Slide",
        desc_es: "Se envuelve en llamas y embiste con\nfuerza. Quema al objetivo.",
        desc_en: "The user cloaks itself in fire and\ncharges at the target. This also leaves\nthe target with a burn.",
        base: 172,
        cambios: &[(POT, 60), (PP, 20), (PROB, 100)],
    },
    MovNuevo {
        id: 742,
        es: "Ferropuño Doble",
        en: "DoubleIronBash",
        desc_es: "Golpea dos veces con su tuerca central.\nTiene un 30 % de probabilidad de hacer\nretroceder al objetivo.",
        desc_en: "The user rotates, centering the hex nut\nin its chest, and then strikes twice.\nThis may also make the target flinch.",
        base: 458,
        cambios: &[(TIPO, ACERO), (POT, 60), (PREC, 100), (PP, 5), (RETROCESO, 30), (MARCAS, 0xC9)],
    },
    MovNuevo {
        id: 779,
        es: "Cepo",
        en: "Snap Trap",
        desc_es: "Atrapa al objetivo en un cepo durante\n4 o 5 turnos y le causa daño.",
        desc_en: "The user snares the target in a snap trap\nfor four to five turns.",
        base: 20,
        cambios: &[(TIPO, PLANTA), (POT, 35), (PREC, 100), (PP, 15)],
    },
    MovNuevo {
        id: 787,
        es: "Ácido Málico",
        en: "Apple Acid",
        desc_es: "Ataca con un líquido ácido de manzana.\nBaja 1 nivel la Defensa Especial del\nobjetivo.",
        desc_en: "The user attacks the target with an\nacidic liquid created from tart apples.\nThis also lowers the target's Sp. Def.",
        base: 491,
        cambios: &[(TIPO, PLANTA), (POT, 80), (PP, 10), (NIVEL1, MENOS1)],
    },
    MovNuevo {
        id: 790,
        es: "Cautivapor",
        en: "Strange Steam",
        desc_es: "Emite un vapor extraño. Tiene un 20 %\nde probabilidad de confundir al\nobjetivo.",
        desc_en: "The user attacks the target by emitting\nsteam. This may also confuse the target.",
        base: 60,
        cambios: &[(TIPO, HADA), (POT, 90), (PREC, 95), (PP, 10), (PROB, 20)],
    },
    MovNuevo {
        id: 818,
        es: "Azote Torrenc.",
        en: "Surging Strikes",
        desc_es: "Golpea tres veces seguidas con la\nfuerza del agua. Siempre asesta un\ngolpe crítico.",
        desc_en: "The user strikes the target three times\nin a row with the Water style. This move\nalways results in a critical hit.",
        base: 458,
        cambios: &[(TIPO, AGUA), (POT, 25), (PREC, 100), (PP, 5), (GOLPES, 0x33), (CRIT, 6), (MARCAS, 0xC9)],
    },
    MovNuevo {
        id: 819,
        es: "Electrojaula",
        en: "Thunder Cage",
        desc_es: "Encierra al objetivo en una jaula\neléctrica durante 4 o 5 turnos.",
        desc_en: "The user traps the target in a cage of\nsparking electricity for four to five\nturns.",
        base: 83,
        cambios: &[(TIPO, ELECTRICO), (POT, 80), (PREC, 90), (PP, 15)],
    },
    MovNuevo {
        id: 821,
        es: "Mirada Heladora",
        en: "Freezing Glare",
        desc_es: "Dispara un rayo psíquico con la mirada.\nTiene un 10 % de probabilidad de\ncongelar al objetivo.",
        desc_en: "The user shoots its psychic power from\nits eyes to attack. This may also leave\nthe target frozen.",
        base: 58,
        cambios: &[(TIPO, PSIQUICO)],
    },
    MovNuevo {
        id: 822,
        es: "Furia Candente",
        en: "Fiery Wrath",
        desc_es: "Ataca con un aura de ira ardiente. Tiene\nun 20 % de probabilidad de hacer\nretroceder a los rivales.",
        desc_en: "The user transforms its wrath into a\nfire-like aura to attack. This may also\nmake the opposing Pokémon flinch.",
        base: 399,
        cambios: &[(POT, 90), (PP, 10), (OBJETIVO, AMBOS_RIVALES)],
    },
    MovNuevo {
        id: 823,
        es: "Patada Relámp.",
        en: "Thunderous Kick",
        desc_es: "Patada veloz como el rayo. Baja 1 nivel\nla Defensa del objetivo.",
        desc_en: "The user overwhelms the target with\nlightning-like movement before\ndelivering a kick. Lowers its Defense.",
        base: 490,
        cambios: &[(POT, 90), (PP, 10), (STAT1, 2)],
    },
    MovNuevo {
        id: 824,
        es: "Lanza Glacial",
        en: "Glacial Lance",
        desc_es: "Lanza a los rivales una lanza de hielo\nenorme.",
        desc_en: "The user attacks by hurling a\nblizzard-cloaked icicle lance at\nopposing Pokémon.",
        base: 157,
        cambios: &[(TIPO, HIELO), (POT, 120), (PREC, 100), (PP, 5), (RETROCESO, 0), (EFECTO, 0)],
    },
    MovNuevo {
        id: 825,
        es: "Orbes Espectro",
        en: "Astral Barrage",
        desc_es: "Ataca a los rivales con una multitud de\nfantasmas.",
        desc_en: "The user attacks by sending a frightful\namount of small ghosts at opposing\nPokémon.",
        base: 247,
        cambios: &[(CALIDAD, 0), (POT, 120), (PP, 5), (OBJETIVO, AMBOS_RIVALES), (STAT1, 0), (NIVEL1, 0), (PROB_STAT, 0), (EFECTO, 0)],
    },
    MovNuevo {
        id: 828,
        es: "Asalto Barrera",
        en: "Psyshield Bash",
        desc_es: "Embiste envuelto en energía psíquica.\nSube 1 nivel la Defensa del usuario.",
        desc_en: "Cloaking itself in psychic energy, the\nuser slams into the target. This also\nboosts the user's Defense stat.",
        base: 211,
        cambios: &[(TIPO, PSIQUICO), (POT, 70), (PREC, 90), (PP, 10), (PROB_STAT, 100)],
    },
    MovNuevo {
        id: 832,
        es: "Poder Místico",
        en: "Mystical Power",
        desc_es: "Ataca con un poder misterioso. Sube 1\nnivel el Ataque Especial del usuario.",
        desc_en: "The user attacks by emitting a\nmysterious power. This also boosts the\nuser's Sp. Atk stat.",
        base: 451,
        cambios: &[(TIPO, PSIQUICO), (POT, 70), (PREC, 90), (PP, 10), (PROB_STAT, 100)],
    },
    MovNuevo {
        id: 836,
        es: "Viento Carámb.",
        en: "Mountain Gale",
        desc_es: "Lanza trozos de hielo gigantes. Tiene un\n30 % de probabilidad de hacer\nretroceder al objetivo.",
        desc_en: "The user hurls giant chunks of ice at the\ntarget to inflict damage. This may also\nmake the target flinch.",
        base: 556,
        cambios: &[(POT, 100), (PREC, 85), (PP, 10)],
    },
    MovNuevo {
        id: 893,
        es: "Mart. Colosal",
        en: "Gigaton Hammer",
        desc_es: "Golpea con un martillo enorme. No se
puede usar dos veces seguidas.",
        desc_en: "The user swings its whole body around to
attack with its huge hammer. Can't be
used twice in a row.",
        base: 442,
        cambios: &[(POT, 160), (PP, 5), (RETROCESO, 0), (EFECTO, 0)],
    },
    MovNuevo {
        id: 901,
        es: "Luna Roja",
        en: "Blood Moon",
        desc_es: "Desata el poder de una luna llena roja
como la sangre. No se puede usar dos
veces seguidas.",
        desc_en: "The user unleashes the full brunt of its
spirit from a full moon. Can't be used
twice in a row.",
        base: 129,
        cambios: &[(POT, 140), (PREC, 100), (PP, 5), (OBJETIVO, 0), (EFECTO, 0)],
    },
    MovNuevo {
        id: 593,
        es: "Paso Dimens.",
        en: "Hyperspace Hole",
        desc_es: "Ataca desde un agujero en el espacio.\nNo falla y atraviesa Protección y\nDetección.",
        desc_en: "Using a hyperspace hole, the user\nappears right next to the target and\nstrikes. This also hits through Protect.",
        base: 364,
        cambios: &[(TIPO, PSIQUICO), (CAT, ESPECIAL), (POT, 80), (PREC, 101), (PP, 5), (PRIO, 0)],
    },
    MovNuevo {
        id: 597,
        es: "Niebla Arom.",
        en: "Aromatic Mist",
        desc_es: "Un aroma misterioso sube 1 nivel la\nDefensa Especial de un aliado.",
        desc_en: "The user raises the Sp. Def stat of an\nally Pokémon by using a mysterious\naroma.",
        base: 133,
        cambios: &[(TIPO, HADA), (OBJETIVO, ALIADO), (NIVEL1, 1)],
    },
    MovNuevo {
        id: 603,
        es: "Paga Extra",
        en: "Happy Hour",
        desc_es: "Dobla el dinero que se gana en el\ncombate. No hace nada más.",
        desc_en: "Using Happy Hour doubles the amount of\nprize money received after battle.",
        base: 150,
        cambios: &[(PP, 30)],
    },
    MovNuevo {
        id: 610,
        es: "Clemencia",
        en: "Hold Back",
        desc_es: "Ataca con suavidad y siempre deja al\nobjetivo con al menos 1 PS.",
        desc_en: "The user holds back when it attacks,\nand the target is left with at least\n1 HP.",
        base: 206,
        cambios: &[],
    },
    MovNuevo {
        id: 666,
        es: "Cura Floral",
        en: "Floral Healing",
        desc_es: "Restaura la mitad de los PS máximos del\nobjetivo.",
        desc_en: "The user restores the target's HP by up\nto half of its max HP.",
        base: 505,
        cambios: &[(TIPO, HADA)],
    },
    MovNuevo {
        id: 732,
        es: "Pikatormenta",
        en: "Pika Papow",
        desc_es: "Cuanto más quiere a su Entrenador, más\nfuerte es. Nunca falla.",
        desc_en: "The more Pikachu loves its Trainer, the\ngreater the move's power. It never\nmisses.",
        base: 216,
        cambios: &[(TIPO, ELECTRICO), (CAT, ESPECIAL), (PREC, 101), (PP, 20), (MARCAS, 0x48)],
    },
    MovNuevo {
        id: 741,
        es: "Eevimpacto",
        en: "Veevee Volley",
        desc_es: "Cuanto más quiere a su Entrenador, más\nfuerte es. Nunca falla.",
        desc_en: "The more Eevee loves its Trainer, the\ngreater the move's power. It never\nmisses.",
        base: 216,
        cambios: &[(PREC, 101), (PP, 20)],
    },
    MovNuevo {
        id: 777,
        es: "Decoración",
        en: "Decorate",
        desc_es: "Decora al objetivo y le sube mucho el\nAtaque y el Ataque Especial.",
        desc_en: "The user sharply raises the target's\nAttack and Sp. Atk stats by decorating\nthe target.",
        base: 45,
        cambios: &[(TIPO, HADA), (OBJETIVO, 0), (PREC, 101), (PP, 15), (NIVEL1, 2), (STAT2, 3), (NIVEL2, 2), (MARCAS, 0x48), (MARCAS2, 0)],
    },
    MovNuevo {
        id: 794,
        es: "Asalto Estelar",
        en: "Meteor Assault",
        desc_es: "Un ataque tremendo. El usuario no podrá\nmoverse en el siguiente turno.",
        desc_en: "The user attacks wildly with its thick\nleek. The user can't move on the next\nturn.",
        base: 416,
        cambios: &[(TIPO, LUCHA), (PREC, 100)],
    },
    MovNuevo {
        id: 795,
        es: "Rayo Infinito",
        en: "Eternabeam",
        desc_es: "El ataque más poderoso de Eternatus. El\nusuario no podrá moverse en el\nsiguiente turno.",
        desc_en: "This is Eternatus's most powerful\nattack in its original form. The user\ncan't move on the next turn.",
        base: 63,
        cambios: &[(TIPO, DRAGON), (POT, 160)],
    },
    MovNuevo {
        id: 802,
        es: "Bruma Explosiva",
        en: "Misty Explosion",
        desc_es: "Ataca a todos los que tiene alrededor\ny se debilita al usarlo.",
        desc_en: "The user attacks everything around it\nand faints upon using this move.",
        base: 153,
        cambios: &[(TIPO, HADA), (CAT, ESPECIAL), (POT, 100), (PREC, 100)],
    },
    MovNuevo {
        id: 811,
        es: "Motivación",
        en: "Coaching",
        desc_es: "Entrena a un aliado y le sube 1 nivel\nel Ataque y la Defensa.",
        desc_en: "The user properly coaches its ally\nPokémon, boosting their Attack and\nDefense stats.",
        base: 339,
        cambios: &[(OBJETIVO, ALIADO), (PP, 10)],
    },
    MovNuevo {
        id: 820,
        es: "Dracoenergía",
        en: "Dragon Energy",
        desc_es: "Ataca a los rivales con energía. Cuantos\nmás PS le queden, más potente es.",
        desc_en: "Converting its life-force into power,\nthe user attacks opposing Pokémon. The\nlower the user's HP, the less damage.",
        base: 284,
        cambios: &[(TIPO, DRAGON)],
    },
    MovNuevo {
        id: 829,
        es: "Cambiapoder",
        en: "Power Shift",
        desc_es: "Intercambia su Ataque y su Defensa.",
        desc_en: "The user swaps its Attack and Defense\nstats.",
        base: 379,
        cambios: &[(TIPO, NORMAL)],
    },
    MovNuevo {
        id: 831,
        es: "Ciclón Primav.",
        en: "SpringtideStorm",
        desc_es: "Envuelve a los rivales en un viento de\namor. Puede bajar su Ataque.",
        desc_en: "The user attacks by wrapping opposing\nPokémon in fierce winds brimming with\nlove and hate. May lower their Attack.",
        base: 196,
        cambios: &[(TIPO, HADA), (POT, 100), (PREC, 80), (PP, 5), (STAT1, 1), (PROB_STAT, 30)],
    },
    MovNuevo {
        id: 833,
        es: "Erupción de Ira",
        en: "Raging Fury",
        desc_es: "Ataca con furia durante 2 o 3 turnos y\nluego se queda confuso.",
        desc_en: "The user rampages around spewing flames\nfor two to three turns. The user then\nbecomes confused.",
        base: 200,
        cambios: &[(TIPO, FUEGO)],
    },
    MovNuevo {
        id: 837,
        es: "Danza Triunfal",
        en: "Victory Dance",
        desc_es: "Una danza de victoria que sube 1 nivel\nel Ataque, la Defensa y la Velocidad.",
        desc_en: "The user performs an intense dance to\nusher in victory, boosting its Attack,\nDefense, and Speed stats.",
        base: 489,
        cambios: &[(TIPO, LUCHA), (STAT3, 5), (PP, 10)],
    },
    MovNuevo {
        id: 839,
        es: "Mil Púas Tóx.",
        en: "Barb Barrage",
        desc_es: "Lanza púas. Puede envenenar, y el daño\nse duplica si el objetivo ya lo está.",
        desc_en: "The user launches countless toxic barbs.\nThis may poison the target. Damage\ndoubles if the target is poisoned.",
        base: 474,
        cambios: &[(CALIDAD, 4), (CAT, FISICO), (POT, 60), (PP, 10), (ESTADO, 5), (PROB, 50), (DURACION, 1)],
    },
    MovNuevo {
        id: 840,
        es: "Ala Aural",
        en: "Esper Wing",
        desc_es: "Ataca con alas de aura. Crítico fácil y\nsube 1 nivel la Velocidad del usuario.",
        desc_en: "The user slashes the target with\naura-enriched wings. High crit ratio.\nThis also boosts the user's Speed stat.",
        base: 488,
        cambios: &[(TIPO, PSIQUICO), (CAT, ESPECIAL), (POT, 80), (PREC, 100), (PP, 10), (CRIT, 1), (MARCAS, 0x48)],
    },
    MovNuevo {
        id: 841,
        es: "Rencor Reprim.",
        en: "Bitter Malice",
        desc_es: "Ataca con un rencor helador. Baja 1\nnivel el Ataque del objetivo.",
        desc_en: "The user attacks the target with\nspine-chilling resentment. This also\nlowers the target's Attack stat.",
        base: 62,
        cambios: &[(TIPO, FANTASMA), (POT, 75), (PP, 10), (PROB_STAT, 100)],
    },
    MovNuevo {
        id: 842,
        es: "Retracción",
        en: "Shelter",
        desc_es: "Se vuelve duro como un escudo y sube 2\nniveles su Defensa.",
        desc_en: "The user makes its skin as hard as an\niron shield, sharply boosting its\nDefense stat.",
        base: 334,
        cambios: &[(PP, 10)],
    },
    MovNuevo {
        id: 844,
        es: "Marcha Espect.",
        en: "Infernal Parade",
        desc_es: "Ataca con bolas de fuego. Puede quemar,\ny duplica el daño si el objetivo sufre\nun problema de estado.",
        desc_en: "The user attacks with myriad fireballs.\nMay burn. Power doubles if the target\nhas a status condition.",
        base: 506,
        cambios: &[(CALIDAD, 4), (POT, 60), (PP, 15), (ESTADO, 4), (PROB, 30), (DURACION, 1)],
    },
    MovNuevo {
        id: 846,
        es: "Vendaval Gélido",
        en: "Bleakwind Storm",
        desc_es: "Ataca a los rivales con un viento\nhelador. Puede bajar su Velocidad.",
        desc_en: "The user attacks with savagely cold\nwinds. This may also lower the Speed\nstats of opposing Pokémon.",
        base: 196,
        cambios: &[(TIPO, VOLADOR), (POT, 100), (PREC, 80), (PP, 10), (PROB_STAT, 30)],
    },
    MovNuevo {
        id: 847,
        es: "Electormenta",
        en: "Wildbolt Storm",
        desc_es: "Ataca a los rivales con una tormenta\neléctrica. Puede paralizarlos.",
        desc_en: "The user summons a thunderous tempest\nand attacks. This may also leave\nopposing Pokémon with paralysis.",
        base: 435,
        cambios: &[(OBJETIVO, AMBOS_RIVALES), (POT, 100), (PREC, 80), (PP, 10), (PROB, 20)],
    },
    MovNuevo {
        id: 848,
        es: "Simún de Arena",
        en: "Sandsear Storm",
        desc_es: "Ataca a los rivales con arena ardiente.\nPuede quemarlos.",
        desc_en: "The user attacks with fierce winds and\nscorching sand. This may also burn\nopposing Pokémon.",
        base: 257,
        cambios: &[(TIPO, TIERRA), (POT, 100), (PREC, 80), (PP, 10), (PROB, 20)],
    },
    MovNuevo {
        id: 855,
        es: "Fotocolisión",
        en: "Lumina Crash",
        desc_es: "Libera una luz extraña. Baja 2 niveles\nla Defensa Especial del objetivo.",
        desc_en: "The user attacks by unleashing a\npeculiar light. This also harshly\nlowers the target's Sp. Def stat.",
        base: 465,
        cambios: &[(TIPO, PSIQUICO), (POT, 80), (PREC, 100), (PP, 10), (PROB_STAT, 100)],
    },
    MovNuevo {
        id: 858,
        es: "Extracto Pic.",
        en: "Spicy Extract",
        desc_es: "Un extracto picante que sube 2 niveles\nel Ataque del objetivo y le baja 2 la\nDefensa.",
        desc_en: "The user emits a spicy extract that\nsharply boosts the target's Attack and\nharshly lowers its Defense.",
        base: 45,
        cambios: &[(TIPO, PLANTA), (OBJETIVO, 0), (PREC, 101), (PP, 15), (NIVEL1, 2), (STAT2, 2), (NIVEL2, 0xFE), (MARCAS, 0x48), (MARCAS2, 0)],
    },
    MovNuevo {
        id: 865,
        es: "Triple Inmers.",
        en: "Triple Dive",
        desc_es: "Salta tres veces seguidas sobre el\nobjetivo.",
        desc_en: "The user performs a perfectly timed\ntriple dive, hitting the target with\nsplashes of water three times in a row.",
        base: 458,
        cambios: &[(TIPO, AGUA), (POT, 30), (PREC, 95), (PP, 10), (GOLPES, 0x33)],
    },
    MovNuevo {
        id: 873,
        es: "Furia Taurina",
        en: "Raging Bull",
        desc_es: "Embiste con furia. También rompe\nReflejo y Pantalla de Luz.",
        desc_en: "The user performs a tackle like a\nraging bull. This also breaks barriers\nsuch as Light Screen and Reflect.",
        base: 280,
        cambios: &[(TIPO, NORMAL), (POT, 90), (PP, 10)],
    },
    MovNuevo {
        id: 883,
        es: "Paisaje Nevado",
        en: "Snowscape",
        desc_es: "Provoca una nevada durante 5 turnos.",
        desc_en: "The user summons a snowstorm lasting\nfive turns.",
        base: 258,
        cambios: &[],
    },
    MovNuevo {
        id: 888,
        es: "Láser Doble",
        en: "Twin Beam",
        desc_es: "Dispara rayos místicos por los ojos.\nGolpea dos veces seguidas.",
        desc_en: "The user shoots mystical beams from its\neyes to inflict damage. The target is\nhit twice in a row.",
        base: 458,
        cambios: &[(TIPO, PSIQUICO), (CAT, ESPECIAL), (POT, 40), (PREC, 100), (PP, 10), (MARCAS, 0x48)],
    },
    MovNuevo {
        id: 894,
        es: "Resarcimiento",
        en: "Comeuppance",
        desc_es: "Devuelve con más fuerza el último daño\nque recibió en el turno.",
        desc_en: "The user retaliates with much greater\nforce against the opponent that last\ninflicted damage on it.",
        base: 368,
        cambios: &[(TIPO, SINIESTRO)],
    },
    MovNuevo {
        id: 896,
        es: "Pirochoque",
        en: "Blazing Torque",
        desc_es: "Embiste con un motor ardiente. Puede\nquemar al objetivo.",
        desc_en: "The user revs its blazing engine into\nthe target. This may also leave the\ntarget with a burn.",
        base: 436,
        cambios: &[(CAT, FISICO), (OBJETIVO, 0), (PP, 10)],
    },
    MovNuevo {
        id: 897,
        es: "Ominochoque",
        en: "Wicked Torque",
        desc_es: "Embiste con malas intenciones. Puede\ndormir al objetivo.",
        desc_en: "The user revs its engine into the\ntarget with malicious intent. This may\nput the target to sleep.",
        base: 436,
        cambios: &[(TIPO, SINIESTRO), (CAT, FISICO), (OBJETIVO, 0), (PP, 10), (ESTADO, 2), (PROB, 10), (DURACION, 2), (TURNOS_MIN, 2), (TURNOS_MAX, 4)],
    },
    MovNuevo {
        id: 898,
        es: "Ponzochoque",
        en: "Noxious Torque",
        desc_es: "Embiste con un motor tóxico. Puede\nenvenenar al objetivo.",
        desc_en: "The user revs its poisonous engine into\nthe target. This may also poison the\ntarget.",
        base: 436,
        cambios: &[(TIPO, VENENO), (CAT, FISICO), (OBJETIVO, 0), (POT, 100), (PP, 10), (ESTADO, 5)],
    },
    MovNuevo {
        id: 899,
        es: "Pugnachoque",
        en: "Combat Torque",
        desc_es: "Embiste con todas sus fuerzas. Puede\nparalizar al objetivo.",
        desc_en: "The user revs its engine forcefully\ninto the target. This may also leave\nthe target with paralysis.",
        base: 436,
        cambios: &[(TIPO, LUCHA), (CAT, FISICO), (OBJETIVO, 0), (POT, 100), (PP, 10), (ESTADO, 1)],
    },
    MovNuevo {
        id: 900,
        es: "Feerichoque",
        en: "Magical Torque",
        desc_es: "Embiste con un motor mágico. Puede\nconfundir al objetivo.",
        desc_en: "The user revs its fairy-like engine\ninto the target. This may also confuse\nthe target.",
        base: 436,
        cambios: &[(TIPO, HADA), (CAT, FISICO), (OBJETIVO, 0), (POT, 100), (PP, 10), (ESTADO, 6), (DURACION, 2), (TURNOS_MIN, 2), (TURNOS_MAX, 5)],
    },
    MovNuevo {
        id: 911,
        es: "Tajo Taquión",
        en: "Tachyon Cutter",
        desc_es: "Lanza dos cuchillas de partículas.\nNunca falla.",
        desc_en: "The user attacks by launching particle\nblades at the target twice in a row.\nThis attack never misses.",
        base: 458,
        cambios: &[(TIPO, ACERO), (CAT, ESPECIAL), (POT, 50), (PREC, 101), (PP, 10), (MARCAS, 0x48)],
    },
];

/// Movimiento del grupo A con ese número.
pub fn buscar(id: u16) -> Option<&'static MovNuevo> {
    GRUPO_A.iter().find(|m| m.id == id)
}

/// Tipo, categoría, potencia, precisión y PP del movimiento para el editor,
/// a partir de los del movimiento base (`base`, en ese mismo orden).
pub fn resumen(m: &MovNuevo, base: [u8; 5]) -> [u8; 5] {
    let mut r = base;
    for &(p, v) in m.cambios {
        match p {
            TIPO => r[0] = v,
            CAT => r[1] = v,
            POT => r[2] = v,
            PREC => r[3] = v,
            PP => r[4] = v,
            _ => {}
        }
    }
    r
}

/// ¿Es `id` uno de los movimientos nuevos?
pub fn es_nuevo(id: u16) -> bool {
    buscar(id).is_some()
}

/// Movimiento del que se copian los datos.
pub fn base(m: &MovNuevo) -> u16 {
    m.base
}

/// Archivo de texto (a/0/0/2) con las frases «¡X ha usado Y!».
const TEXTO_USADO: usize = 16;

/// Las tres frases «¡X ha usado Y!» del movimiento `i`: las del movimiento
/// `base` con su nombre cambiado por `nombre`. `None` si no se encuentran.
fn frases_usado(usado: &[Vec<u16>], nombres: &[Vec<u16>], base: usize, i: usize, nombre: &str) -> Option<Vec<Vec<u16>>> {
    if usado.len() < (i + 1) * 3 {
        return None;
    }
    let sin_fin = |v: &[u16]| v.iter().copied().take_while(|&c| c != 0xFFFF).collect::<Vec<u16>>();
    let viejo = sin_fin(nombres.get(base)?);
    let mut nuevo = cadena(nombre);
    nuevo.pop();
    if viejo.is_empty() {
        return None;
    }
    (0..3)
        .map(|k| {
            let f = usado.get(base * 3 + k)?;
            let p = f.windows(viejo.len()).position(|w| w == viejo.as_slice())?;
            let mut r = f[..p].to_vec();
            r.extend_from_slice(&nuevo);
            r.extend_from_slice(&f[p + viejo.len()..]);
            Some(r)
        })
        .collect()
}

/// Nombre entero para las frases de combate. En el menú de combate los nombres
/// de más de 15 caracteres salen vacíos: estos van abreviados en el texto 403,
/// como hace Boundless con «Cadena Virul.», pero en las frases van enteros.
fn nombre_frase(m: &MovNuevo, espanol: bool) -> &'static str {
    if !espanol {
        return m.en;
    }
    match m.id {
        818 => "Azote Torrencial",
        823 => "Patada Relámpago",
        836 => "Viento Carámbano",
        617 => "Luz Aniquiladora",
        893 => "Martillo Colosal",
        593 => "Paso Dimensional",
        597 => "Niebla Aromática",
        831 => "Ciclón Primavera",
        839 => "Mil Púas Tóxicas",
        841 => "Rencor Reprimido",
        844 => "Marcha Espectral",
        858 => "Extracto Picante",
        865 => "Triple Inmersión",
        _ => m.es,
    }
}

fn cadena(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = Vec::new();
    for c in s.chars() {
        if c == '\n' {
            v.push(0xFFFE);
        } else {
            let mut b = [0u16; 2];
            v.extend_from_slice(c.encode_utf16(&mut b));
        }
    }
    v.push(0xFFFF);
    v
}

/// Escribe en la ROM los movimientos elegidos: datos (en `movs`), nombre,
/// descripción y frases de combate (en `txt`, archivos 403, 402 y 16) y su
/// entrada en la tabla de animaciones de Boundless (a/0/6/5, archivo 844).
/// Devuelve los nombres añadidos y si cambió el texto.
pub fn aplicar(nds: &mut Nds, movs: &mut Narc, txt: &mut Narc, movs_n: &mut [String], ids: &[u16], espanol: bool) -> Result<(Vec<String>, bool), String> {
    let mut an = Narc::leer(nds.archivo("a/0/6/5")?)?;
    // Sin poder ampliar la tabla de animaciones, el juego da error al usarlos
    let Some(mut tabla) = an.archivos.get(ARCH_TABLA).and_then(|f| leer_tabla(f)) else {
        return Ok((Vec::new(), false));
    };
    let valido = |n: &[String], m: usize| n.get(m).map(|s| !s.is_empty() && !s.starts_with('-')).unwrap_or(false);
    let mut nombres = textos_crudos(txt.archivos.get(403).ok_or("texto 403")?).ok_or("texto 403")?;
    let mut descs = textos_crudos(txt.archivos.get(402).ok_or("texto 402")?).ok_or("texto 402")?;
    // Frases «¡X ha usado Y!» (tuyo, salvaje y rival): tres por movimiento.
    // En los huecos sin publicar están vacías y el juego da error al usarlo.
    let mut usado = textos_crudos(txt.archivos.get(TEXTO_USADO).ok_or("texto 16")?).ok_or("texto 16")?;
    let mut hechos = Vec::new();
    for &id in ids {
        let Some(m) = buscar(id) else { continue };
        // Sin el parche no tendrían su restricción
        if DOS_SEGUIDAS.contains(&id) && !(mensaje_dos_seguidas(txt, espanol) && parche_dos_seguidas(nds)) {
            continue;
        }
        let i = m.id as usize;
        // Solo se rellenan huecos vacíos
        if valido(movs_n, i) || i >= movs.archivos.len() || i >= nombres.len() || i >= descs.len() || tabla.len() >= 255 {
            continue;
        }
        let (nom, desc) = if espanol { (m.es, m.desc_es) } else { (m.en, m.desc_en) };
        // Sin sus frases de combate no se puede añadir
        // Las frases son iguales para todos salvo el nombre: si no se encuentra
        // el del movimiento base (p. ej. va abreviado), se usa otro
        let Some(frases) = std::iter::once(m.base as usize).chain(1..nombres.len().min(560)).find_map(|b| frases_usado(&usado, &nombres, b, i, nombre_frase(m, espanol))) else { continue };
        for (k, f) in frases.into_iter().enumerate() {
            usado[i * 3 + k] = f;
        }
        let Some(base) = movs.archivos.get(m.base as usize).filter(|b| b.len() >= 36).cloned() else { continue };
        let mut x = base;
        for &(p, v) in m.cambios {
            x[p as usize] = v;
            if p == EFECTO {
                x[p as usize + 1] = 0;
            }
        }
        movs.archivos[i] = x;
        tabla.retain(|e| e[0] != m.id);
        let mut anim = animacion(m);
        // Animación propia, si el hueco libre sigue siendo la copia de Destructor
        if m.id == ORBES_ESPECTRO && an.archivos.get(ARCH_PROPIA) == an.archivos.get(1) {
            if let Some(g) = an.archivos.get(BOLA_SOMBRA).and_then(|b| orbes_espectro(b)) {
                an.archivos[ARCH_PROPIA] = g;
                anim = ARCH_PROPIA as u16;
            }
        }
        tabla.push([m.id, anim, 0]);
        nombres[i] = cadena(nom);
        descs[i] = cadena(desc);
        movs_n[i] = nom.to_string();
        hechos.push(nom.to_string());
    }
    if hechos.is_empty() {
        return Ok((hechos, false));
    }
    let nuevo = ampliar_tabla(&an.archivos[ARCH_TABLA], &tabla).ok_or("tabla de animaciones")?;
    an.archivos[ARCH_TABLA] = nuevo;
    nds.reemplazar("a/0/6/5", &an.escribir())?;
    txt.archivos[403] = escribir_textos(&txt.archivos[403], &nombres);
    txt.archivos[402] = escribir_textos(&txt.archivos[402], &descs);
    txt.archivos[TEXTO_USADO] = escribir_textos(&txt.archivos[TEXTO_USADO], &usado);
    Ok((hechos, true))
}

// Animaciones de los movimientos desde el 561
//
// En el juego original, los números desde el 561 no son movimientos sino
// efectos del combate (estados, cambios de estadísticas...), cuya animación
// está en a/0/6/6 en la posición (número - 561). Boundless guarda en el archivo
// 844 de a/0/6/5 un trozo de código propio («SCN1») con una tabla de entradas
// de 6 bytes (movimiento, animación clásica, archivo extra de a/0/6/5 o 0): un
// movimiento que no esté en la tabla se toma por efecto, se busca fuera de
// a/0/6/6 y el juego da error. Por eso cada movimiento nuevo se añade a la
// tabla con la animación clásica de un movimiento parecido.
//
// Formato del archivo: "SCN1", tamaño del código, n.º de entradas, n.º de
// recolocaciones; el código (enlazado en 0x02400000); las entradas (u32) y las
// recolocaciones (u16, en palabras desde el inicio del código). El juego
// reserva memoria solo para el código, así que la tabla ampliada va al final
// del código y su dirección (que ya se recoloca) se cambia en las dos
// funciones que la recorren, junto con su número de entradas.

// Movimientos que no se pueden usar dos veces seguidas
//
// En ov167+0x1AEF8 está la función que dice si un movimiento no se puede
// elegir (r5 = movimiento, r6 = Pokémon, r4 = mensaje): elección, Mofa,
// Tormento, Anulación... La parte de Tormento (+0x1AFF4) es «si sufre Tormento
// (estado 0xC) y es el movimiento del turno anterior, no se puede, con el
// mensaje 580 del texto 18». Se reescribe en el mismo sitio para que también
// valga sin Tormento si el movimiento es 893 o 901 (893 + 8), con un mensaje
// propio sin «debido a Tormento» (MENSAJE, añadido al final del texto 18; es
// 149 << 3 para que quepa en dos instrucciones). El número del mensaje se
// guarda en [sp] durante la llamada; el mensaje se arma saltando al trozo
// igual de la comprobación anterior (+0x1AFD0). Tormento no cambia.

const PARCHE_OV: u32 = 167;
const PARCHE_POS: usize = 0x1AFF4;
const PARCHE_ORIG: &str = "301c0c2107f004f900281ad0301c07f079fb854215d1002c10d09122201c022192001cf009f9301c06f0b0f9011c201c1cf01ef9201c291c1cf01af905b00120f0bd";
const PARCHE_NUEVO: &str = "0e4885420bd00830854208d0301c0c2107f0fef8002814d09122920001e09522d2000092301c07f06dfb854209d1002c01d0009ad2e705b00120f0bd7d030000c046";
/// Texto de los mensajes de combate y mensajes que se usan.
const TEXTO_MENSAJES: usize = 18;
const MENSAJE_TORMENTO: usize = 580;
const MENSAJE: usize = 1192;
/// Mensajes que tiene el texto 18 en v1.0.9.
const MENSAJES_ORIG: usize = 1189;
/// Movimientos a los que se aplica (el segundo es el primero + 8).
const DOS_SEGUIDAS: [u16; 2] = [893, 901];

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// Añade al texto 18 las tres frases «¡X no puede usar el mismo movimiento dos
/// veces seguidas!» (tuyo, salvaje, rival): las de Tormento sin su final.
/// `false` si el texto no es el esperado.
fn mensaje_dos_seguidas(txt: &mut Narc, espanol: bool) -> bool {
    let Some(mut t) = txt.archivos.get(TEXTO_MENSAJES).and_then(|f| textos_crudos(f)) else { return false };
    let quitar = {
        let mut v = cadena(if espanol { "debido a Tormento" } else { "due to the torment" });
        v.pop();
        v
    };
    let nuevas: Option<Vec<Vec<u16>>> = (0..3)
        .map(|k| {
            let f = t.get(MENSAJE_TORMENTO + k)?;
            let p = f.windows(quitar.len()).position(|w| w == quitar.as_slice())?;
            // En el juego va «...seguidas[F000 BE00 0000][FFFE]debido a
            // Tormento!»: se quita también la pausa y el salto de línea
            let mut q = p;
            while q > 0 && matches!(f[q - 1], 0x20 | 0xFFFE) {
                q -= 1;
            }
            if q >= 3 && f[q - 3] == 0xF000 && f[q - 1] == 0 {
                q -= 3;
            }
            let mut r = f[..q].to_vec();
            r.extend_from_slice(&f[p + quitar.len()..]);
            Some(r)
        })
        .collect();
    let Some(nuevas) = nuevas else { return false };
    if t.len() >= MENSAJE + 3 && t[MENSAJE..MENSAJE + 3] == nuevas[..] {
        return true;
    }
    if t.len() != MENSAJES_ORIG {
        return false;
    }
    // Relleno hasta MENSAJE (nunca se muestra) y las tres frases
    while t.len() < MENSAJE {
        t.push(nuevas[0].clone());
    }
    t.extend(nuevas);
    txt.archivos[TEXTO_MENSAJES] = escribir_textos(&txt.archivos[TEXTO_MENSAJES], &t);
    true
}

/// Aplica el parche (o comprueba que ya está). `false` si ov167 no es el esperado.
fn parche_dos_seguidas(nds: &mut Nds) -> bool {
    let Ok(mut o) = nds.overlay(PARCHE_OV) else { return false };
    let (orig, nuevo) = (hex(PARCHE_ORIG), hex(PARCHE_NUEVO));
    let Some(trozo) = o.get(PARCHE_POS..PARCHE_POS + orig.len()) else { return false };
    if trozo == nuevo.as_slice() {
        return true;
    }
    if trozo != orig.as_slice() {
        return false;
    }
    o[PARCHE_POS..PARCHE_POS + nuevo.len()].copy_from_slice(&nuevo);
    nds.escribir_overlay(PARCHE_OV, &o).is_ok()
}

/// Archivo de a/0/6/5 con la tabla.
const ARCH_TABLA: usize = 844;
/// Dirección en la que está enlazado el código.
const BASE_ENLACE: u32 = 0x0240_0000;
/// Las dos funciones que recorren la tabla: (posición de la dirección de la
/// tabla, posición de «cmp rX, #n»).
const USOS_TABLA: [(usize, usize); 2] = [(0x1B1C, 0x1B16), (0x1BB4, 0x1B96)];

/// Animación clásica que usa cada movimiento nuevo: la de un movimiento
/// parecido (por defecto, la de su movimiento base).
fn animacion(m: &MovNuevo) -> u16 {
    match m.id {
        570 => 435, // Carga Parábola: Chispazo
        616 => 414, // Fuerza Telúrica: Tierra Viva
        617 => 63,  // Luz Aniquiladora: Hiperrayo
        672 => 81,  // Hilo Venenoso: Disparo Demora
        691 => 304, // Fragor Escamas: Vozarrón
        708 => 125, // Hueso Sombrío: Hueso Palo
        729 => 209, // Pikaturbo: Chispa
        730 => 57,  // Salpikasurf: Surf
        731 => 332, // Pikapicado: Golpe Aéreo
        733 => 61,  // Vapodrenaje: Rayo Burbuja
        742 => 309, // Ferropuño Doble: Puño Meteoro
        818 => 453, // Azote Torrencial: Acua Jet
        819 => 86,  // Electrojaula: Onda Trueno
        824 => 556, // Lanza Glacial: Chuzos
        828 => 428, // Asalto Barrera: Cabezazo Zen
        832 => 94,  // Poder Místico: Psíquico
        893 => 152, // Martillo Colosal: Martillazo
        901 => 236, // Luna Roja: Luz Lunar
        593 => 467, // Paso Dimensional
        597 => 230, // Niebla Aromática
        732 => 85, // Pikatormenta
        777 => 204, // Decoración
        820 => 225, // Dracoenergía
        831 => 542, // Ciclón Primavera
        833 => 394, // Erupción de Ira
        837 => 14, // Danza Triunfal
        839 => 42, // Mil Púas Tóxicas
        840 => 403, // Ala Aural
        841 => 506, // Rencor Reprimido
        846 => 542, // Vendaval Gélido
        847 => 87, // Electormenta
        848 => 328, // Simún de Arena
        855 => 94, // Fotocolisión
        858 => 445, // Extracto Picante
        865 => 453, // Triple Inmersión
        873 => 36, // Furia Taurina
        888 => 60, // Láser Doble
        896 => 488, // Pirochoque
        897 => 400, // Ominochoque
        898 => 441, // Ponzochoque
        899 => 370, // Pugnachoque
        900 => 186, // Feerichoque
        911 => 430, // Tajo Taquión
        _ => m.base,
    }
}

// Animaciones propias
//
// Los guiones de animación de a/0/6/5 (los clásicos, hasta el 559) empiezan
// con un u32 (1) y 14 posiciones de guion (u32; casi siempre todas 0x3C). Cada
// orden es un u16 seguido de un número fijo de parámetros u32, que se sacó de
// la tabla de órdenes de ov168 (+0x15654, 78 funciones): cuántas veces llama
// cada función a la que lee un parámetro (0x02015A04). La 0x4D termina.
// Órdenes vistas: 0x06 carga partículas, 0x07/0x08 las lanza en un Pokémon,
// 0x0D las lanza de uno a otro, 0x34 sonido (id, canal, lado, retraso...),
// 0x39 espera n fotogramas, 0x38 espera a que acabe todo.
//
// El archivo 560 es una copia de Destructor que no usa ningún movimiento (los
// clásicos llegan al 559 y desde el 561 son efectos): ahí va la animación
// propia de Orbes Espectro.

/// Parámetros de cada orden de los guiones de animación.
const ARGS_ORDEN: [u8; 78] = [
    5, 10, 6, 6, 2, 0, 1, 11, 15, 11, 10, 1, 11, 13, 11, 13, 0, 0, 7, 9, 6, 7, 6, 6, 6, 4, 2, 5, 2, 2, 7, 1, 5, 8, 2, 1, 1, 6, 6, 2, 1,
    6, 5, 2, 7, 7, 7, 7, 2, 5, 1, 2, 9, 1, 8, 9, 1, 1, 1, 4, 4, 3, 1, 1, 2, 3, 0, 7, 1, 6, 3, 0, 1, 0, 1, 1, 1, 0,
];
const FIN_GUION: u16 = 0x4D;
/// Hueco libre de a/0/6/5 para la animación propia.
const ARCH_PROPIA: usize = 560;
const ORBES_ESPECTRO: u16 = 825;
const BOLA_SOMBRA: usize = 247;

/// Órdenes del guion que empieza en `p`: (orden, bytes con sus parámetros).
fn ordenes(f: &[u8], mut p: usize) -> Option<Vec<(u16, &[u8])>> {
    let mut v = Vec::new();
    loop {
        let op = u16::from_le_bytes(f.get(p..p + 2)?.try_into().ok()?);
        let n = 2 + 4 * *ARGS_ORDEN.get(op as usize)? as usize;
        v.push((op, f.get(p..p + n)?));
        p += n;
        if op == FIN_GUION {
            return Some(v);
        }
    }
}

/// Orbes Espectro: la animación de Bola Sombra, pero forma y lanza tres orbes
/// uno detrás de otro. `None` si Bola Sombra no es la esperada.
fn orbes_espectro(bola: &[u8]) -> Option<Vec<u8>> {
    if bola.len() < 0x3C || u32_en(bola, 0)? != 1 || (1..15).any(|k| u32_en(bola, 4 * k) != Some(0x3C)) {
        return None;
    }
    let o = ordenes(bola, 0x3C)?;
    // Guion de Bola Sombra (v1.0.9): 0-12 sonidos de carga, 13 carga las
    // partículas, 14-16 forman el orbe, 17 espera 80, 18 oscurece el fondo,
    // 19 lanza el orbe, 20 espera 10, 21 impacto, 22-26 el rival parpadea y
    // tiembla, 27 espera a que acabe, 28-29 restaura, 30 aclara el fondo,
    // 31 espera, 32 fin.
    let esperado: [u16; 33] = [
        0x01, 0x1A, 0x34, 0x3A, 0x34, 0x34, 0x37, 0x37, 0x36, 0x3A, 0x3A, 0x34, 0x3A, 0x06, 0x08, 0x08, 0x08, 0x39, 0x00, 0x0D,
        0x39, 0x07, 0x1A, 0x1B, 0x12, 0x39, 0x1B, 0x38, 0x1A, 0x1A, 0x00, 0x38, 0x4D,
    ];
    if o.len() != esperado.len() || o.iter().zip(esperado).any(|(a, b)| a.0 != b) {
        return None;
    }
    let orden = |op: u16, args: &[i32]| {
        let mut v = op.to_le_bytes().to_vec();
        for a in args {
            v.extend_from_slice(&a.to_le_bytes());
        }
        v
    };
    // Sonido del lanzamiento: el de Bola Sombra (orden 11) con otro retraso
    let sonido = |retraso: i32| {
        let mut s = o[11].1.to_vec();
        s[2 + 12..2 + 16].copy_from_slice(&retraso.to_le_bytes());
        s
    };
    let mut g: Vec<u8> = Vec::new();
    // Primer orbe, como Bola Sombra
    for (_, b) in &o[..=18] {
        g.extend_from_slice(b);
    }
    for k in 0..3 {
        if k > 0 {
            // Forma el siguiente orbe
            for (_, b) in &o[14..=16] {
                g.extend_from_slice(b);
            }
            g.extend(orden(0x39, &[45]));
            g.extend(orden(0x3A, &[0]));
            g.extend(sonido(30));
            g.extend(orden(0x3A, &[1]));
        }
        // Lanzamiento, impacto y temblor del rival
        for (_, b) in &o[19..=27] {
            g.extend_from_slice(b);
        }
        g.extend_from_slice(o[29].1);
    }
    for i in [28, 30, 31, 32] {
        g.extend_from_slice(o[i].1);
    }
    let mut f = bola[..0x3C].to_vec();
    f.extend(g);
    while f.len() % 4 != 0 {
        f.push(0);
    }
    Some(f)
}

fn u32_en(f: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(f.get(p..p + 4)?.try_into().ok()?))
}

/// Tamaño del código y la tabla de un archivo «SCN1». `None` si no tiene el
/// formato esperado (otra versión de Boundless): entonces no se toca nada.
fn leer_tabla(f: &[u8]) -> Option<Vec<[u16; 3]>> {
    if f.get(..4)? != b"SCN1" {
        return None;
    }
    let tam = u32_en(f, 4)? as usize;
    let fin = 0x10 + tam + 4 * u32_en(f, 8)? as usize + 2 * u32_en(f, 12)? as usize;
    if fin > f.len() {
        return None;
    }
    let dir = u32_en(f, USOS_TABLA[0].0)?;
    let n = *f.get(USOS_TABLA[0].1)? as usize;
    for &(d, c) in &USOS_TABLA {
        // «cmp r0-r7, #n» en Thumb: 0x28-0x2F en el segundo byte
        if u32_en(f, d)? != dir || *f.get(c)? as usize != n || f.get(c + 1)? & 0xF8 != 0x28 || d >= 0x10 + tam {
            return None;
        }
    }
    let ini = (dir.checked_sub(BASE_ENLACE)? as usize) + 0x10;
    if n == 0 || ini + 6 * n > 0x10 + tam {
        return None;
    }
    Some((0..n).map(|k| {
        let p = ini + 6 * k;
        [0, 2, 4].map(|o| u16::from_le_bytes([f[p + o], f[p + o + 1]]))
    }).collect())
}

/// Pruebas: cambia el archivo extra (tercera columna) de movimientos que ya
/// están en la tabla. `None` si el formato no es el esperado o falta alguno.
pub fn poner_extras(f: &[u8], pares: &[(u16, u16)]) -> Option<Vec<u8>> {
    let dir = u32_en(f, USOS_TABLA[0].0)?;
    let n = leer_tabla(f)?.len();
    let ini = (dir - BASE_ENLACE) as usize + 0x10;
    let mut r = f.to_vec();
    for &(m, e) in pares {
        let k = (0..n).find(|&k| u16::from_le_bytes([r[ini + 6 * k], r[ini + 6 * k + 1]]) == m)?;
        r[ini + 6 * k + 4..ini + 6 * k + 6].copy_from_slice(&e.to_le_bytes());
    }
    Some(r)
}

/// El archivo con `tabla` añadida al final del código.
fn ampliar_tabla(f: &[u8], tabla: &[[u16; 3]]) -> Option<Vec<u8>> {
    leer_tabla(f)?;
    if tabla.is_empty() || tabla.len() > 255 {
        return None;
    }
    let tam = u32_en(f, 4)? as usize;
    let fin = 0x10 + tam + 4 * u32_en(f, 8)? as usize + 2 * u32_en(f, 12)? as usize;
    let mut t: Vec<u8> = tabla.iter().flat_map(|e| e.iter().flat_map(|v| v.to_le_bytes())).collect();
    while t.len() % 4 != 0 {
        t.push(0);
    }
    let mut r = f[..0x10 + tam].to_vec();
    r.extend_from_slice(&t);
    r.extend_from_slice(&f[0x10 + tam..fin]);
    let largo = f.len().max((r.len() + 3) & !3);
    r.resize(largo, 0);
    r[4..8].copy_from_slice(&((tam + t.len()) as u32).to_le_bytes());
    let dir = BASE_ENLACE + tam as u32;
    for &(d, c) in &USOS_TABLA {
        r[d..d + 4].copy_from_slice(&dir.to_le_bytes());
        r[c] = tabla.len() as u8;
    }
    Some(r)
}
