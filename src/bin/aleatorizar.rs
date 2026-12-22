//! Prueba del randomizer por consola:
//!   aleatorizar <rom.nds> <salida.nds> [semilla]
use boundless::random::{aleatorizar, leer_info, Opciones};
use boundless::rom::Nds;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 3 && a[1] == "--prueba" {
        // Comprueba la compresión BLZ y los textos sin escribir nada
        let nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        let t = std::time::Instant::now();
        let a9 = nds.arm9().expect("arm9");
        let c = boundless::rom::blz_comprimir(&a9, 0x4000);
        let d = boundless::rom::blz_descomprimir(&c).expect("blz");
        let orig = u32::from_le_bytes(nds.datos[0x2C..0x30].try_into().unwrap());
        println!("arm9 {} -> {} (original {orig}) igual={} {:?}", a9.len(), c.len(), d == a9, t.elapsed());
        let o = nds.overlay(36).expect("ovl");
        let c = boundless::rom::blz_comprimir(&o, 0);
        println!("ovl36 {} -> {} igual={}", o.len(), c.len(), boundless::rom::blz_descomprimir(&c).unwrap() == o);
        let txt = boundless::rom::Narc::leer(nds.archivo("a/0/0/2").unwrap()).unwrap();
        for k in [63usize, 64, 402] {
            let f = &txt.archivos[k];
            let cr = boundless::rom::textos_crudos(f).expect("crudos");
            let w = boundless::rom::escribir_textos(f, &cr);
            println!("texto {k}: {} cadenas, idéntico={} ({} / {})", cr.len(), &w == f, w.len(), f.len());
        }
        return;
    }
    if a.len() == 5 && a[1] == "--movs" {
        // Añade los movimientos nuevos sin aleatorizar nada: aleatorizar --movs <rom> <salida> <es|en>
        use boundless::{movs_nuevos, rom};
        let mut nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        let mut movs = rom::Narc::leer(nds.archivo("a/0/2/1").unwrap()).unwrap();
        let mut txt = rom::Narc::leer(nds.archivo("a/0/0/2").unwrap()).unwrap();
        let mut nombres = rom::textos(&txt.archivos[403]);
        let ids: Vec<u16> = movs_nuevos::GRUPO_A.iter().map(|m| m.id).collect();
        let (hechos, _) = movs_nuevos::aplicar(&mut nds, &mut movs, &mut txt, &mut nombres, &ids, a[4] == "es").expect("movimientos");
        nds.reemplazar("a/0/2/1", &movs.escribir()).unwrap();
        nds.reemplazar("a/0/0/2", &txt.escribir()).unwrap();
        nds.finalizar();
        std::fs::write(&a[3], &nds.datos).unwrap();
        println!("{} movimientos", hechos.len());
        return;
    }
    if a.len() == 3 && a[1] == "--huella" {
        // Huella del código del juego que usan los movimientos con efecto programado
        let nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        println!("{:#010x}", boundless::movs_nuevos::huella_motor(&nds).expect("ov167"));
        return;
    }
    if a.len() == 4 && a[1] == "--volcar" {
        // Vuelca el ARM9 y los overlays descomprimidos (para investigar)
        let nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        std::fs::create_dir_all(&a[3]).unwrap();
        std::fs::write(format!("{}/arm9.bin", a[3]), nds.arm9().unwrap()).unwrap();
        for k in 0..400 {
            if let Ok(o) = nds.overlay(k) {
                std::fs::write(format!("{}/ov{k}.bin", a[3]), o).unwrap();
            }
        }
        return;
    }
    if a.len() == 6 && a[1] == "--anim" {
        // Prueba: el archivo de animación (72 bytes) del movimiento a[4] pasa a
        // apuntar al archivo B2MA a[5]. aleatorizar --anim <rom> <salida> <mov> <destino>
        let mut nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        let mut an = boundless::rom::Narc::leer(nds.archivo("a/0/6/5").unwrap()).unwrap();
        let (m, d): (usize, u16) = (a[4].parse().unwrap(), a[5].parse().unwrap());
        let f = &mut an.archivos[m];
        assert!(f.len() == 72 && f[0x3D] == 1, "el movimiento no tiene un archivo de 72 bytes");
        f[0x3E..0x40].copy_from_slice(&d.to_le_bytes());
        nds.reemplazar("a/0/6/5", &an.escribir()).unwrap();
        std::fs::write(&a[3], &nds.datos).unwrap();
        return;
    }
    if a.len() == 4 && a[1] == "--texto" {
        // Imprime las cadenas de un texto de a/0/0/2: aleatorizar --texto <rom> <n>
        let nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        let txt = boundless::rom::Narc::leer(nds.archivo("a/0/0/2").unwrap()).unwrap();
        for (i, c) in boundless::rom::textos(&txt.archivos[a[3].parse::<usize>().unwrap()]).iter().enumerate() {
            println!("{i}	{}	{c}", c.chars().count());
        }
        return;
    }
    if a.len() == 5 && a[1] == "--volcar" {
        // Guarda el ARM9 o un overlay descomprimido: aleatorizar --volcar <rom> <arm9|n> <salida>
        let nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        let d = if a[3] == "arm9" { nds.arm9().unwrap() } else { nds.overlay(a[3].parse().unwrap()).unwrap() };
        std::fs::write(&a[4], d).unwrap();
        return;
    }
    if a.len() == 4 && a[1] == "--buscar" {
        // Busca un texto en todos los archivos de a/0/0/2: aleatorizar --buscar <rom> <texto>
        let nds = Nds::abrir(std::fs::read(&a[2]).expect("ROM")).expect("ROM");
        let txt = boundless::rom::Narc::leer(nds.archivo("a/0/0/2").unwrap()).unwrap();
        for (k, f) in txt.archivos.iter().enumerate() {
            for (i, c) in boundless::rom::textos(f).iter().enumerate() {
                if c.contains(a[3].as_str()) {
                    println!("{k}	{i}	{c}");
                }
            }
        }
        return;
    }
    if a.len() < 3 {
        eprintln!("uso: aleatorizar <rom.nds> <salida.nds> [semilla]");
        std::process::exit(2);
    }
    if std::path::Path::new(&a[1]).canonicalize().ok() == std::path::Path::new(&a[2]).canonicalize().ok() {
        eprintln!("La salida no puede ser la ROM original");
        std::process::exit(2);
    }
    let semilla: u64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(12345);
    let datos = std::fs::read(&a[1]).expect("no se puede leer la ROM");
    let mut nds = Nds::abrir(datos).expect("ROM no válida");
    let info = leer_info(&nds, &[]).expect("info");
    println!("{} [{}] ases {:?}", info.nombre(), info.codigo, info.ases_lideres);
    let nacional = boundless::datos::Datos::cargar().nacional;
    let mut op = Opciones::default();
    op.aprendizaje = boundless::random::ModoMovs::MismoTipo;
    op.habilidades = true;
    op.entr_objetos = true;
    op.mt_movs = true;
    op.mt_compat = boundless::random::ModoMt::PorTipo;
    op.tutor_movs = true;
    op.tutor_compat = boundless::random::ModoMt::PorTipo;
    op.objetos_suelo = boundless::random::Modo3::Aleatorio;
    op.objetos_salvajes = true;
    op.obj_megapiedras = true;
    op.obj_mts = true;
    op.movs_nuevos_activo = std::env::var("MOVS_NUEVOS").is_ok();
    op.iniciales = boundless::random::ModoIniciales::DosEvoluciones;
    op.estaticos = boundless::random::ModoEstaticos::Similar;
    op.intercambios = boundless::random::ModoIntercambios::Ambos;
    op.inter_ivs = true;
    op.tiendas = true;
    op.tiendas_mt = true;
    // Objetos de NPC: OBJ_NPC=1 aleatorios, OBJ_NPC=mezclar
    let npc = std::env::var("OBJ_NPC").ok().map(|v| if v == "mezclar" { boundless::random::Modo3::Mezclar } else { boundless::random::Modo3::Aleatorio });
    op.objetos_npc = npc.unwrap_or(boundless::random::Modo3::SinCambios);
    op.mochila_entrenadores = true;
    // Las opciones con las que se abre la app (para comparar con ella)
    if std::env::var("POR_DEFECTO").is_ok() {
        op = Opciones::default();
        op.aprendizaje = boundless::random::ModoMovs::MismoTipo;
    }
    if std::env::var("SOLO_TIENDAS").is_ok() {
        // Solo las tiendas, para probar con una ROM ya preparada
        op = Opciones::default();
        op.tiendas = true;
        op.tiendas_mt = true;
    }
    if std::env::var("SOLO_MOCHILA").is_ok() {
        op = Opciones::default();
        op.mochila_entrenadores = true;
    }
    if std::env::var("SOLO_NPC").is_ok() {
        op = Opciones::default();
        op.entrenadores = false;
        op.entr_tam_importantes = false;
        op.salvajes = boundless::random::ModoSalvajes::SinCambios;
        op.objetos_npc = boundless::random::Modo3::Aleatorio;
    }
    let log = aleatorizar(&mut nds, &op, semilla, &nacional).expect("aleatorizar");
    std::fs::write(&a[2], &nds.datos).expect("escribir");
    println!("{log}");
}
