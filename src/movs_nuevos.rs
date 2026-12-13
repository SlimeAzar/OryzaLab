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
const NIVEL1: u8 = 0x18;
const NIVEL2: u8 = 0x19;
const PROB_STAT: u8 = 0x1B;
const MARCAS: u8 = 0x20;
const MARCAS2: u8 = 0x21;

// Tipos
const NORMAL: u8 = 0;
const LUCHA: u8 = 1;
const VOLADOR: u8 = 2;
const SINIESTRO: u8 = 16;
const VENENO: u8 = 3;
const TIERRA: u8 = 4;
const ROCA: u8 = 5;
const BICHO: u8 = 6;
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
const MENOS1: u8 = 0xFF;

pub const GRUPO_A: &[MovNuevo] = &[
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
        id: 672,
        es: "Hilo Venenoso",
        en: "Toxic Thread",
        desc_es: "Lanza hilos venenosos que envenenan al\nobjetivo y bajan 1 nivel su Velocidad.",
        desc_en: "The user shoots poisonous threads to\npoison the target and lower the target's\nSpeed stat.",
        base: 207,
        cambios: &[(TIPO, VENENO), (PREC, 100), (PP, 20), (ESTADO, 5), (DURACION, 1), (TURNOS_MIN, 0), (TURNOS_MAX, 0), (STAT1, 5), (NIVEL1, MENOS1)],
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
        id: 779,
        es: "Cepo",
        en: "Snap Trap",
        desc_es: "Atrapa al objetivo en un cepo durante\n4 o 5 turnos y le causa daño.",
        desc_en: "The user snares the target in a snap trap\nfor four to five turns.",
        base: 20,
        cambios: &[(TIPO, PLANTA), (POT, 35), (PREC, 100), (PP, 15)],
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
        id: 829,
        es: "Cambiapoder",
        en: "Power Shift",
        desc_es: "Intercambia su Ataque y su Defensa.",
        desc_en: "The user swaps its Attack and Defense\nstats.",
        base: 379,
        cambios: &[(TIPO, NORMAL)],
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
        id: 883,
        es: "Paisaje Nevado",
        en: "Snowscape",
        desc_es: "Provoca una nevada durante 5 turnos.",
        desc_en: "The user summons a snowstorm lasting\nfive turns.",
        base: 258,
        cambios: &[],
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
    // Con efectos programados (ver codigo/efectos.c)
    MovNuevo {
        id: 563,
        es: "Fertilizante",
        en: "Rototiller",
        desc_es: "Remueve la tierra y sube el Ataque y\nel Ataque Especial de los Pokémon de\ntipo Planta.",
        desc_en: "Tills the soil, raising the Attack\nand Sp. Atk of Grass-type Pokémon.",
        base: 114,
        cambios: &[(TIPO, TIERRA), (PP, 10), (EFECTO, 10)],
    },
    MovNuevo {
        id: 673,
        es: "Aguzar",
        en: "Laser Focus",
        desc_es: "Se concentra para que sus ataques\nsean golpes críticos hasta el final\ndel próximo turno.",
        desc_en: "Concentrates so that its attacks\nland critical hits until the end of\nthe next turn.",
        base: 187,
        cambios: &[(PP, 30), (EFECTO, 0x2F)],
    },
    MovNuevo {
        id: 677,
        es: "Anclaje",
        en: "Anchor Shot",
        desc_es: "Enreda al objetivo con un ancla y ya\nno puede huir.",
        desc_en: "Entangles the target with an anchor\nso it can't escape.",
        base: 34,
        cambios: &[(TIPO, ACERO), (CAT, FISICO), (POT, 80), (PREC, 100), (PP, 20), (CALIDAD, 4), (ESTADO, 0x16), (PROB, 100), (DURACION, 3), (EFECTO, 0x6A)],
    },
    MovNuevo {
        id: 736,
        es: "Espeaura",
        en: "Glitzy Glow",
        desc_es: "Ataca con telequinesis y levanta una\nPantalla de Luz para su equipo.",
        desc_en: "Attacks with telekinesis and raises\na Light Screen for the user's team.",
        base: 540,
        cambios: &[(TIPO, PSIQUICO), (CAT, ESPECIAL), (POT, 80), (PREC, 95), (PP, 15), (EFECTO, 0)],
    },
    MovNuevo {
        id: 737,
        es: "Umbreozona",
        en: "Baddy Bad",
        desc_es: "Ataca con maldad y levanta un\nReflejo para su equipo.",
        desc_en: "Acts bad and attacks, raising a\nReflect for the user's team.",
        base: 540,
        cambios: &[(TIPO, SINIESTRO), (CAT, ESPECIAL), (POT, 80), (PREC, 95), (PP, 15), (EFECTO, 0)],
    },
    MovNuevo {
        id: 738,
        es: "Leafitobombas",
        en: "Sappy Seed",
        desc_es: "Hace crecer un tallo gigante que\nsuelta semillas y le pone Drenadoras\nal objetivo.",
        desc_en: "Grows a giant stalk that scatters\nseeds, planting Leech Seed on the\ntarget.",
        base: 34,
        cambios: &[(TIPO, PLANTA), (CAT, FISICO), (POT, 100), (PREC, 90), (PP, 10), (CALIDAD, 4), (ESTADO, 0x12), (PROB, 100), (DURACION, 1), (MARCAS, 0x48), (EFECTO, 0x54)],
    },
    MovNuevo {
        id: 739,
        es: "Glaceoprisma",
        en: "Freezy Frost",
        desc_es: "Ataca con niebla negra helada y\nelimina los cambios de estadísticas\nde todos.",
        desc_en: "Attacks with frozen black haze and\nresets everyone's stat changes.",
        base: 540,
        cambios: &[(TIPO, HIELO), (CAT, ESPECIAL), (POT, 100), (PREC, 90), (PP, 10), (EFECTO, 0)],
    },
    MovNuevo {
        id: 740,
        es: "Sylveotornado",
        en: "Sparkly Swirl",
        desc_es: "Un torbellino perfumado que cura los\nproblemas de estado de todo su\nequipo.",
        desc_en: "A fragrant whirlwind that heals the\nstatus conditions of the user's\nparty.",
        base: 540,
        cambios: &[(TIPO, HADA), (CAT, ESPECIAL), (POT, 120), (PREC, 85), (PP, 5), (EFECTO, 0)],
    },
    MovNuevo {
        id: 749,
        es: "Alquitranazo",
        en: "Tar Shot",
        desc_es: "Cubre al objetivo de alquitrán: baja\nsu Velocidad y lo hace débil al\nFuego.",
        desc_en: "Covers the target in tar, lowering\nits Speed and making it weak to\nFire.",
        base: 511,
        cambios: &[(TIPO, ROCA), (PP, 15), (MARCAS, 0x58), (EFECTO, 0x14)],
    },
    MovNuevo {
        id: 797,
        es: "Vasta Fuerza",
        en: "Expanding Force",
        desc_es: "En un campo psíquico es más potente\ny golpea a los dos rivales.",
        desc_en: "On Psychic Terrain, its power goes\nup and it hits both foes.",
        base: 540,
        cambios: &[(TIPO, PSIQUICO), (CAT, ESPECIAL), (POT, 80), (PREC, 100), (PP, 10), (EFECTO, 0)],
    },
    MovNuevo {
        id: 798,
        es: "Allanador Férr.",
        en: "Steel Roller",
        desc_es: "Ataca y destruye el campo activo.\nFalla si no hay ninguno.",
        desc_en: "Attacks and destroys the terrain.\nFails if there is no terrain.",
        base: 1,
        cambios: &[(TIPO, ACERO), (CAT, FISICO), (POT, 130), (PREC, 100), (PP, 5)],
    },
    MovNuevo {
        id: 804,
        es: "Alto Voltaje",
        en: "Rising Voltage",
        desc_es: "Electricidad que sale del suelo. La\npotencia se duplica si el objetivo\nestá en un campo eléctrico.",
        desc_en: "Electricity rises from the ground.\nPower doubles if the target is on\nElectric Terrain.",
        base: 540,
        cambios: &[(TIPO, ELECTRICO), (CAT, ESPECIAL), (POT, 70), (PREC, 100), (PP, 20), (EFECTO, 0)],
    },
    MovNuevo {
        id: 805,
        es: "Pulso de Campo",
        en: "Terrain Pulse",
        desc_es: "Usa la energía del campo activo:\ncambia de tipo y se duplica la\npotencia.",
        desc_en: "Uses the power of the terrain, which\nchanges its type and doubles its\npower.",
        base: 406,
        cambios: &[(TIPO, NORMAL), (CAT, ESPECIAL), (POT, 50), (PREC, 100), (PP, 10)],
    },
    MovNuevo {
        id: 849,
        es: "Plegaria Lunar",
        en: "Lunar Blessing",
        desc_es: "Una oración a la luna que cura PS y\nproblemas de estado al usuario y a\nsu aliado.",
        desc_en: "A prayer to the moon that restores\nHP and cures the status of the user\nand its ally.",
        base: 187,
        cambios: &[(TIPO, PSIQUICO), (PP, 5), (MARCAS2, 0x10), (EFECTO, 0x20)],
    },
    MovNuevo {
        id: 850,
        es: "Bálsamo Osado",
        en: "Take Heart",
        desc_es: "Cura sus problemas de estado y sube\nel Ataque y la Defensa Especiales.",
        desc_en: "Cures the user's status condition\nand raises its Sp. Atk and Sp. Def.",
        base: 187,
        cambios: &[(TIPO, PSIQUICO), (PP, 10), (EFECTO, 0xD3)],
    },
    MovNuevo {
        id: 852,
        es: "Telatrampa",
        en: "Silk Trap",
        desc_es: "Se protege con una trampa de seda\nque baja la Velocidad de quien haga\ncontacto.",
        desc_en: "Protects itself with a silken trap\nthat lowers the Speed of attackers\nmaking contact.",
        base: 182,
        cambios: &[(TIPO, BICHO), (PP, 10)],
    },
    MovNuevo {
        id: 856,
        es: "Pedido Listo",
        en: "Order Up",
        desc_es: "Ataca con soltura y elegancia.",
        desc_en: "Attacks with elegant poise.",
        base: 1,
        cambios: &[(TIPO, DRAGON), (CAT, FISICO), (POT, 80), (PREC, 100), (PP, 10), (MARCAS, 0x48)],
    },
    MovNuevo {
        id: 867,
        es: "Decalcomanía",
        en: "Doodle",
        desc_es: "Copia la habilidad del objetivo para\nsí mismo y para su aliado.",
        desc_en: "Gives the user and its ally the\ntarget's Ability.",
        base: 272,
        cambios: &[(TIPO, NORMAL), (PP, 10)],
    },
    MovNuevo {
        id: 881,
        es: "Fría Acogida",
        en: "ChillyReception",
        desc_es: "Cuenta un chiste tan malo que\nempieza a granizar, y se cambia por\notro Pokémon.",
        desc_en: "Tells a chillingly bad joke that\nmakes it hail, then switches with a\nparty Pokémon.",
        base: 258,
        cambios: &[(PP, 10)],
    },
    MovNuevo {
        id: 914,
        es: "Canto Encantad.",
        en: "Alluring Voice",
        desc_es: "Un canto angelical que confunde al\nobjetivo si subió sus estadísticas\neste turno.",
        desc_en: "An angelic song that confuses the\ntarget if its stats went up this\nturn.",
        base: 34,
        cambios: &[(TIPO, HADA), (CAT, ESPECIAL), (POT, 80), (PREC, 100), (PP, 10), (CALIDAD, 4), (ESTADO, 6), (PROB, 100), (DURACION, 2), (TURNOS_MIN, 2), (TURNOS_MAX, 5), (MARCAS, 0x48), (MARCAS2, 1), (EFECTO, 0)],
    },
    MovNuevo {
        id: 917,
        es: "Psicorruido",
        en: "Psychic Noise",
        desc_es: "Ondas molestas que impiden al\nobjetivo recuperar PS durante dos\nturnos.",
        desc_en: "Unpleasant sound waves that keep the\ntarget from recovering HP for two\nturns.",
        base: 540,
        cambios: &[(TIPO, PSIQUICO), (CAT, ESPECIAL), (POT, 75), (PREC, 100), (PP, 10), (MARCAS2, 1), (EFECTO, 0)],
    },
    MovNuevo {
        id: 918,
        es: "Palma Rauda",
        en: "Upper Hand",
        desc_es: "Se adelanta y hace retroceder al\nobjetivo. Falla si este no va a\natacar con prioridad.",
        desc_en: "Makes the target flinch. Fails if\nthe target is not readying a\npriority move.",
        base: 1,
        cambios: &[(TIPO, LUCHA), (CAT, FISICO), (POT, 65), (PREC, 100), (PP, 15), (PRIO, 3), (RETROCESO, 100)],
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
        return match m.id {
            878 => "Collision Course",
            881 => "Chilly Reception",
            _ => m.en,
        };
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
        775 => "Estruendo Escama",
        798 => "Allanador Férreo",
        882 => "Limpieza General",
        914 => "Canto Encantador",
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
/// entrada en la tabla de animaciones de Boundless (a/0/6/5).
/// Devuelve los nombres añadidos y si cambió el texto.
pub fn aplicar(nds: &mut Nds, movs: &mut Narc, txt: &mut Narc, movs_n: &mut [String], ids: &[u16], espanol: bool) -> Result<(Vec<String>, bool), String> {
    let mut an = Narc::leer(nds.archivo("a/0/6/5")?)?;
    // Sin poder ampliar la tabla de animaciones, el juego da error al usarlos
    let Some((arch, sitios)) = buscar_modulo(&an.archivos) else {
        return Ok((Vec::new(), false));
    };
    let mut tabla = leer_tabla(&an.archivos[arch], &sitios).ok_or("tabla de animaciones")?;
    let valido = |n: &[String], m: usize| n.get(m).map(|s| !s.is_empty() && !s.starts_with('-')).unwrap_or(false);
    let mut nombres = textos_crudos(txt.archivos.get(403).ok_or("texto 403")?).ok_or("texto 403")?;
    let mut descs = textos_crudos(txt.archivos.get(402).ok_or("texto 402")?).ok_or("texto 402")?;
    // Frases «¡X ha usado Y!» (tuyo, salvaje y rival): tres por movimiento.
    // En los huecos sin publicar están vacías y el juego da error al usarlo.
    let mut usado = textos_crudos(txt.archivos.get(TEXTO_USADO).ok_or("texto 16")?).ok_or("texto 16")?;
    let mut hechos = Vec::new();
    let mut puestos = Vec::new();
    // Sin reconocer el código del juego no se pueden añadir los que lo usan
    let puentes = buscar_puentes(nds, &an.archivos);
    let con_efectos = puentes.is_some() && motor_conocido(nds);
    let propios = con_efectos && mensajes_propios(txt, espanol);
    let originales = tabla.clone();
    for &id in ids {
        let Some(m) = buscar(id) else { continue };
        if (en_blob(id) && !propios) || (alias(id).is_some() && !con_efectos) {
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
        let extra = animacion_extra(m.id, &originales, &mut an.archivos);
        tabla.push([m.id, animacion(m), extra]);
        puestos.push(m.id);
        nombres[i] = cadena(nom);
        descs[i] = cadena(desc);
        movs_n[i] = nom.to_string();
        hechos.push(nom.to_string());
    }
    if hechos.is_empty() {
        return Ok((hechos, false));
    }
    let nuevo = ampliar_tabla(&an.archivos[arch], &sitios, &tabla).ok_or("tabla de animaciones")?;
    let nuevo = match puentes.filter(|_| con_efectos) {
        Some(p) => poner_efectos(&nuevo, &sitios, &puestos, p).ok_or("tabla de efectos")?,
        None => nuevo,
    };
    an.archivos[arch] = nuevo;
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
// está en a/0/6/6 en la posición (número - 561). Boundless guarda en un
// archivo de a/0/6/5 (844 hasta la v1.0.9, 1016 en la v1.1.0) un trozo de código propio («SCN1») con una tabla de entradas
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

/// Overlay con el motor de combate.
const OV_COMBATE: u32 = 167;
/// Archivo de texto (a/0/0/2) con los mensajes de combate.
const TEXTO_MENSAJES: usize = 18;

// Efectos programados
//
// El juego busca el efecto de un movimiento por su número: primero en su tabla
// (ov167) y, si no está, en la de Boundless, en el mismo archivo que la tabla
// de animaciones (entradas {movimiento, función}, acabada en 0). La función deja
// en *r0 el número de manejadores y devuelve la lista {evento, manejador}.
// Aquí se copia esa tabla al final del código con las entradas nuevas:
// - los que hacen lo mismo que otro movimiento apuntan a la función de ese
//   (`alias`), porque al copiar solo los datos se pierde el efecto;
// - los demás van en codigo/efectos.c, compilado en efectos.bin, que se añade
//   entero detrás, con una función mínima por movimiento.
const EFECTOS: &[u8] = include_bytes!("../codigo/efectos.bin");
/// Tamaño del archivo con el módulo: no conviene que crezca.
const TAM_MODULO: usize = 0x6000;

/// Función del juego (de ov167) cuyo efecto usa.
fn alias(id: u16) -> Option<u32> {
    Some(match id {
        610 => 0x21c_9275,       // Falso Tortazo
        732 | 741 => 0x21c_82ad, // Retribución
        829 => 0x21c_a821,       // Truco Fuerza
        894 => 0x21c_71ed,       // Represión Metal
        779 => 0x21c_6b4d,       // Atadura
        603 | 606 => 0x21c_65e9, // Salpicadura
        607 => 0x21c_b745,       // Refuerzo
        738 => 0x21c_7831,       // Drenadoras
        _ => return None,
    })
}

fn blob_u32(p: usize) -> usize {
    u32_en(EFECTOS, p).unwrap_or(0) as usize
}

/// (movimiento, n.º de manejadores, posición de la lista) de efectos.bin.
fn entradas_blob() -> impl Iterator<Item = (u16, u8, u32)> {
    (0..blob_u32(8)).map(|k| {
        let p = 16 + 8 * k;
        (u16::from_le_bytes([EFECTOS[p], EFECTOS[p + 1]]), EFECTOS[p + 2], blob_u32(p + 4) as u32)
    })
}

fn en_blob(id: u16) -> bool {
    entradas_blob().any(|e| e.0 == id)
}

/// Huella del código del juego que se usa: los 8 bytes de cada función de
/// ov167 a la que se llama. Si no coincide, el juego no es el esperado.
pub fn huella_motor(nds: &Nds) -> Option<u32> {
    let o = nds.overlay(OV_COMBATE).ok()?;
    let mut dirs: Vec<u32> = (16..16 + blob_u32(4)).step_by(4).filter_map(|p| u32_en(EFECTOS, p)).collect();
    dirs.extend(GRUPO_A.iter().filter_map(|m| alias(m.id)));
    dirs.retain(|d| d & 1 == 1 && (RAM_OV167..RAM_OV167 + o.len() as u32 - 8).contains(d));
    dirs.sort_unstable();
    dirs.dedup();
    let mut h = 0x811c_9dc5u32;
    for d in dirs {
        let p = (d - 1 - RAM_OV167) as usize;
        for &b in &o[p..p + 8] {
            h = (h ^ b as u32).wrapping_mul(0x0100_0193);
        }
    }
    Some(h)
}

const RAM_OV167: u32 = 0x0219_98c0;
const HUELLA_MOTOR: u32 = 0x52a2_3c3e;

fn motor_conocido(nds: &Nds) -> bool {
    huella_motor(nds) == Some(HUELLA_MOTOR)
}

/// Los efectos llaman al código de campos de Boundless (archivo 846 de a/0/6/5
/// hasta la v1.0.9, 1018 en la v1.1.0) por unos puentes del ARM9: uno de 16
/// bytes por cada entrada del módulo, con la dirección de su hueco en una lista.
/// Devuelve lo que necesita efectos.c: la dirección del hueco con la función que
/// lee el campo (la del tipo va en el siguiente) y la distancia de esa función
/// a la de «le subió una estadística este turno».
fn buscar_puentes(nds: &Nds, archivos: &[Vec<u8>]) -> Option<[u32; 2]> {
    const PUENTE: [u8; 12] = [0x01, 0xb4, 0x02, 0x48, 0x00, 0x68, 0x84, 0x46, 0x01, 0xbc, 0x60, 0x47];
    const CAMPO: u32 = 0x1DD;
    const CAMPO_TIPO: u32 = 0x1E9;
    const SUBIO: [u8; 20] = [0x02, 0, 0, 0x20, 0x17, 0x2a, 0x04, 0xd8, 0x02, 0x4b, 0x9b, 0x18, 0xd8, 0x7f, 0x43, 0x1e, 0x98, 0x41, 0x70, 0x47];
    let (f, entradas, k) = archivos.iter().filter(|f| f.starts_with(b"SCN1")).find_map(|f| {
        let (tam, n) = (u32_en(f, 4)? as usize, u32_en(f, 8)? as usize);
        let e: Vec<u32> = (0..n).map(|k| u32_en(f, 0x10 + tam + 4 * k)).collect::<Option<_>>()?;
        let k = e.windows(2).position(|w| w == [CAMPO, CAMPO_TIPO])?;
        Some((f, e, k))
    })?;
    let cod = f.get(0x10..0x10 + u32_en(f, 4)? as usize)?;
    let mut s = cod.windows(SUBIO.len()).enumerate().filter(|(_, w)| *w == SUBIO).map(|(p, _)| p as u32);
    let subio = s.next().filter(|_| s.next().is_none())?;
    let a9 = nds.arm9().ok()?;
    let lista = (0..a9.len().saturating_sub(16 * entradas.len())).step_by(4).find_map(|p| {
        if !a9[p..].starts_with(&PUENTE) {
            return None;
        }
        let lista = u32_en(&a9, p + 12)?;
        (0..entradas.len())
            .all(|k| a9[p + 16 * k..].starts_with(&PUENTE) && u32_en(&a9, p + 16 * k + 12) == Some(lista.wrapping_add(4 * k as u32)))
            .then_some(lista)
    })?;
    Some([lista + 4 * k as u32, (subio | 1).wrapping_sub(CAMPO)])
}

/// Entradas (movimiento, función, ¿se recoloca?) de la tabla de efectos.
fn leer_efectos(f: &[u8], dir_efectos: usize) -> Option<Vec<(u32, u32, bool)>> {
    let tam = u32_en(f, 4)? as usize;
    let rel = recolocaciones(f)?;
    let es_rel = |p: usize| rel.contains(&(((p - 0x10) / 4) as u16));
    let mut p = u32_en(f, dir_efectos)?.checked_sub(BASE_ENLACE)? as usize + 0x10;
    let mut v = Vec::new();
    loop {
        if p % 4 != 0 || p + 8 > 0x10 + tam || v.len() > 360 {
            return None;
        }
        let m = u32_en(f, p)?;
        if m == 0 {
            break;
        }
        if !(560..920).contains(&m) {
            return None;
        }
        v.push((m, u32_en(f, p + 4)?, es_rel(p + 4)));
        p += 8;
    }
    (!v.is_empty()).then_some(v)
}

fn recolocaciones(f: &[u8]) -> Option<Vec<u16>> {
    let ini = 0x10 + u32_en(f, 4)? as usize + 4 * u32_en(f, 8)? as usize;
    let n = u32_en(f, 12)? as usize;
    Some(f.get(ini..ini + 2 * n)?.chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect())
}

/// Añade al módulo los efectos de los movimientos `ids`.
fn poner_efectos(f: &[u8], sitios: &Sitios, ids: &[u16], puentes: [u32; 2]) -> Option<Vec<u8>> {
    let mut tabla = leer_efectos(f, sitios.efectos)?;
    let mut rel = recolocaciones(f)?;
    let tam = u32_en(f, 4)? as usize;
    let n_ent = u32_en(f, 8)? as usize;
    let mut cod = f[0x10..0x10 + tam].to_vec();
    tabla.retain(|e| !ids.contains(&(e.0 as u16)));
    tabla.extend(ids.iter().filter_map(|&id| Some((id as u32, alias(id)?, false))));
    let usados: Vec<_> = entradas_blob().filter(|e| ids.contains(&e.0)).collect();
    if !usados.is_empty() {
        // Código de efectos.bin, enlazado en 0: se suma su posición final
        let base = BASE_ENLACE + cod.len() as u32;
        let largo = blob_u32(4);
        let p0 = cod.len();
        for p in (16..16 + largo).step_by(4) {
            let v = u32_en(EFECTOS, p)?;
            let v = match v {
                0xB0E5_0000 => puentes[0],
                0xB0E5_0001 => puentes[1],
                _ => v,
            };
            cod.extend_from_slice(&v.to_le_bytes());
        }
        for r in EFECTOS[16 + largo..].chunks(2).take(blob_u32(12)) {
            let p = p0 + 4 * u16::from_le_bytes([r[0], r[1]]) as usize;
            let v = u32_en(&cod, p)? + base;
            cod[p..p + 4].copy_from_slice(&v.to_le_bytes());
            rel.push((p / 4) as u16);
        }
        for (id, n, lista) in usados {
            // movs r1,#n; str r1,[r0]; ldr r0,[pc]; bx lr; dirección
            tabla.push((id as u32, BASE_ENLACE + cod.len() as u32 + 1, true));
            for h in [0x2100 | n as u16, 0x6001, 0x4800, 0x4770] {
                cod.extend_from_slice(&h.to_le_bytes());
            }
            rel.push((cod.len() / 4) as u16);
            cod.extend_from_slice(&(base + lista).to_le_bytes());
        }
    }
    let dir = BASE_ENLACE + cod.len() as u32;
    for (m, g, r) in tabla {
        cod.extend_from_slice(&m.to_le_bytes());
        if r {
            rel.push((cod.len() / 4) as u16);
        }
        cod.extend_from_slice(&g.to_le_bytes());
    }
    cod.extend_from_slice(&[0; 8]);
    cod[sitios.efectos - 0x10..sitios.efectos - 0xC].copy_from_slice(&dir.to_le_bytes());
    let mut r = b"SCN1".to_vec();
    for v in [cod.len(), n_ent, rel.len()] {
        r.extend_from_slice(&(v as u32).to_le_bytes());
    }
    r.extend_from_slice(&cod);
    r.extend_from_slice(&f[0x10 + tam..0x10 + tam + 4 * n_ent]);
    for v in rel {
        r.extend_from_slice(&v.to_le_bytes());
    }
    if r.len() > TAM_MODULO.max(f.len()) {
        return None;
    }
    r.resize(TAM_MODULO.max(f.len()), 0);
    Some(r)
}

/// Primer mensaje de los efectos en el texto 18 (ver el enum M_ de efectos.c).
/// Muy por detrás de los del juego (1189 en la v1.0.9 y 1216 en la v1.1.0).
const MENSAJES_EFECTOS: usize = 1300;
/// «¡X ya no puede escaparse!»: de él se copia cómo se nombra al Pokémon.
const MENSAJE_HUIDA: usize = 872;

/// Añade al texto 18 los mensajes de los efectos (tuyo, salvaje, rival).
fn mensajes_propios(txt: &mut Narc, espanol: bool) -> bool {
    let Some(mut t) = txt.archivos.get(TEXTO_MENSAJES).and_then(|f| textos_crudos(f)) else { return false };
    let frase = if espanol { "ahora es débil\na los ataques de Fuego!" } else { "became\nweaker to Fire!" };
    let mut corte = cadena(if espanol { "ya no" } else { "can no" });
    corte.pop();
    let mut nuevas = Vec::new();
    for k in 0..3 {
        let Some(f) = t.get(MENSAJE_HUIDA + k) else { return false };
        let Some(p) = f.windows(corte.len()).position(|w| w == corte.as_slice()) else { return false };
        let mut r = f[..p].to_vec();
        r.extend(cadena(frase));
        nuevas.push(r);
    }
    let fin = MENSAJES_EFECTOS + nuevas.len();
    if t.len() >= fin && t[MENSAJES_EFECTOS..fin] == nuevas[..] {
        return true;
    }
    if t.len() > MENSAJES_EFECTOS {
        return false;
    }
    // Relleno hasta MENSAJES_EFECTOS: nunca se muestra
    while t.len() < MENSAJES_EFECTOS {
        t.push(nuevas[0].clone());
    }
    t.extend(nuevas);
    txt.archivos[TEXTO_MENSAJES] = escribir_textos(&txt.archivos[TEXTO_MENSAJES], &t);
    true
}

// Animaciones de Boundless
//
// Boundless tiene animaciones propias: la tercera columna de la tabla es un
// guion de a/0/6/5 que muestra un paquete de gráficos («B2MA», el archivo
// siguiente). Un movimiento nuevo puede usar el guion de otro. Para cambiarle
// el color se añaden al final del narc una copia del paquete con otra paleta
// (posición en +0x24, tamaño en +0x28) y otra del guion (número del paquete en
// +0x3E).
const SIN_TONO: u16 = 0xFFFF;

/// (movimiento, movimiento de Boundless cuya animación usa, tono en grados)
const ANIMACIONES_BOUNDLESS: &[(u16, u16, u16)] = &[
    (677, 684, SIN_TONO), // Anclaje
    (736, 605, SIN_TONO), // Espeaura
    (737, 808, SIN_TONO), // Umbreozona
    (738, 870, SIN_TONO), // Leafitobombas
    (739, 573, SIN_TONO), // Glaceoprisma
    (740, 584, SIN_TONO), // Sylveotornado
    (798, 859, SIN_TONO), // Allanador Férr.
    (804, 909, SIN_TONO), // Alto Voltaje
    (805, 618, SIN_TONO), // Pulso de Campo
    (852, 596, SIN_TONO), // Telatrampa
    (856, 692, SIN_TONO), // Pedido Listo
    (914, 574, SIN_TONO), // Canto Encantad.
    (917, 586, 300), // Psicorruido
    (918, 612, SIN_TONO), // Palma Rauda
];

/// Guion de Boundless para el movimiento `id`, o 0 si usa uno clásico.
fn animacion_extra(id: u16, tabla: &[[u16; 3]], archivos: &mut Vec<Vec<u8>>) -> u16 {
    let Some(&(_, de, tono)) = ANIMACIONES_BOUNDLESS.iter().find(|a| a.0 == id) else { return 0 };
    let Some(guion) = tabla.iter().find(|e| e[0] == de).map(|e| e[2]).filter(|&g| g != 0) else { return 0 };
    if tono == SIN_TONO {
        return guion;
    }
    recolorear(guion, tono, archivos).unwrap_or(guion)
}

fn recolorear(guion: u16, tono: u16, archivos: &mut Vec<Vec<u8>>) -> Option<u16> {
    let mut g = archivos.get(guion as usize).filter(|g| g.len() == 72)?.clone();
    let mut b = archivos.get(u32_en(&g, 0x3E)? as usize).filter(|b| b.starts_with(b"B2MA"))?.clone();
    let (ini, tam) = (u32_en(&b, 0x24)? as usize, u32_en(&b, 0x28)? as usize);
    if tam > 0x200 {
        return None;
    }
    for c in b.get_mut(ini..ini + tam)?.chunks_exact_mut(2) {
        let v = tinte(u16::from_le_bytes([c[0], c[1]]), tono);
        c.copy_from_slice(&v.to_le_bytes());
    }
    let n = archivos.len();
    g[0x3E..0x42].copy_from_slice(&(n as u32 + 1).to_le_bytes());
    archivos.push(g);
    archivos.push(b);
    u16::try_from(n).ok()
}

/// El color (RGB de 5 bits) con otro tono, la misma luz y bastante saturación.
fn tinte(c: u16, tono: u16) -> u16 {
    let v = [c & 31, c >> 5 & 31, c >> 10 & 31].map(|x| x as f32 / 31.0);
    let (max, min) = (v.iter().cloned().fold(0.0, f32::max), v.iter().cloned().fold(1.0, f32::min));
    let luz = (max + min) / 2.0;
    let croma = (1.0 - (2.0 * luz - 1.0).abs()) * 0.85;
    let h = tono as f32 / 60.0;
    let x = croma * (1.0 - (h % 2.0 - 1.0).abs());
    let rgb = match h as u32 {
        0 => [croma, x, 0.0],
        1 => [x, croma, 0.0],
        2 => [0.0, croma, x],
        3 => [0.0, x, croma],
        4 => [x, 0.0, croma],
        _ => [croma, 0.0, x],
    };
    let m = luz - croma / 2.0;
    let q = rgb.map(|k| ((k + m) * 31.0).round().clamp(0.0, 31.0) as u16);
    q[0] | q[1] << 5 | q[2] << 10 | c & 0x8000
}

/// Dirección en la que está enlazado el código.
const BASE_ENLACE: u32 = 0x0240_0000;
/// Qué hay que cambiar en el módulo (posiciones en el archivo).
pub struct Sitios {
    /// Las dos funciones que recorren la tabla de animaciones: (dirección de
    /// la tabla, «cmp rX, #n» con su número de entradas)
    animaciones: [(usize, usize); 2],
    /// Dirección de la tabla de efectos
    efectos: usize,
}

/// Busca el módulo de los movimientos: su número y sus posiciones cambian entre
/// versiones. Las dos funciones que recorren la tabla de animaciones tienen el
/// `cmp` 6 y 0x1E bytes antes de la dirección de la tabla.
pub fn buscar_modulo(archivos: &[Vec<u8>]) -> Option<(usize, Sitios)> {
    archivos.iter().enumerate().filter(|(_, f)| f.starts_with(b"SCN1")).find_map(|(k, f)| {
        let dirs: Vec<usize> = recolocaciones(f)?.iter().map(|&r| 0x10 + 4 * r as usize).collect();
        let efectos = dirs.iter().copied().find(|&d| leer_efectos(f, d).is_some_and(|t| t.len() >= 20))?;
        dirs.iter().filter(|&&a| a >= 0x30).find_map(|&a| {
            dirs.iter().filter(|&&b| b >= 0x30 && b != a).find_map(|&b| {
                let s = Sitios { animaciones: [(a, a - 6), (b, b - 0x1E)], efectos };
                leer_tabla(f, &s).filter(|t| t.len() >= 20 && t.iter().all(|e| (560..920).contains(&e[0])))?;
                Some((k, s))
            })
        })
    })
}

/// Animación clásica que usa cada movimiento nuevo: la de un movimiento
/// parecido (por defecto, la de su movimiento base).
fn animacion(m: &MovNuevo) -> u16 {
    match m.id {
        672 => 81,  // Hilo Venenoso: Disparo Demora
        729 => 209, // Pikaturbo: Chispa
        730 => 57,  // Salpikasurf: Surf
        731 => 332, // Pikapicado: Golpe Aéreo
        733 => 61,  // Vapodrenaje: Rayo Burbuja
        832 => 94,  // Poder Místico: Psíquico
        597 => 230, // Niebla Aromática
        732 => 85, // Pikatormenta
        777 => 204, // Decoración
        846 => 542, // Vendaval Gélido
        847 => 87, // Electormenta
        848 => 328, // Simún de Arena
        896 => 488, // Pirochoque
        897 => 400, // Ominochoque
        898 => 441, // Ponzochoque
        899 => 370, // Pugnachoque
        900 => 186, // Feerichoque
        563 => 414, // Fertilizante
        673 => 116, // Aguzar
        677 => 442, // Anclaje
        736 => 94, // Espeaura
        737 => 399, // Umbreozona
        738 => 402, // Leafitobombas
        739 => 58, // Glaceoprisma
        740 => 239, // Sylveotornado
        749 => 124, // Alquitranazo
        797 => 94, // Vasta Fuerza
        798 => 360, // Allanador Férr.
        804 => 435, // Alto Voltaje
        805 => 406, // Pulso de Campo
        849 => 236, // Plegaria Lunar
        850 => 347, // Bálsamo Osado
        852 => 182, // Telatrampa
        856 => 337, // Pedido Listo
        867 => 166, // Decalcomanía
        881 => 258, // Fría Acogida
        914 => 304, // Canto Encantad.
        917 => 304, // Psicorruido
        918 => 395, // Palma Rauda
        _ => m.base,
    }
}

fn u32_en(f: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(f.get(p..p + 4)?.try_into().ok()?))
}

/// Tamaño del código y la tabla de un archivo «SCN1». `None` si no tiene el
/// formato esperado (otra versión de Boundless): entonces no se toca nada.
fn leer_tabla(f: &[u8], sitios: &Sitios) -> Option<Vec<[u16; 3]>> {
    if f.get(..4)? != b"SCN1" {
        return None;
    }
    let tam = u32_en(f, 4)? as usize;
    let fin = 0x10 + tam + 4 * u32_en(f, 8)? as usize + 2 * u32_en(f, 12)? as usize;
    if fin > f.len() {
        return None;
    }
    let dir = u32_en(f, sitios.animaciones[0].0)?;
    let n = *f.get(sitios.animaciones[0].1)? as usize;
    for &(d, c) in &sitios.animaciones {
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

/// El archivo con `tabla` añadida al final del código.
fn ampliar_tabla(f: &[u8], sitios: &Sitios, tabla: &[[u16; 3]]) -> Option<Vec<u8>> {
    leer_tabla(f, sitios)?;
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
    for &(d, c) in &sitios.animaciones {
        r[d..d + 4].copy_from_slice(&dir.to_le_bytes());
        r[c] = tabla.len() as u8;
    }
    Some(r)
}
