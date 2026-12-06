//! Prueba del randomizer por consola:
//!   aleatorizar <rom.nds> <salida.nds> [semilla]
use boundless::random::{aleatorizar, leer_info, Opciones};
use boundless::rom::Nds;

fn main() {
    let a: Vec<String> = std::env::args().collect();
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
    let info = leer_info(&nds).expect("info");
    println!("{} [{}] ases {:?}", info.nombre(), info.codigo, info.ases_lideres);
    let nacional = boundless::datos::Datos::cargar().nacional;
    let mut op = Opciones::default();
    op.aprendizaje = boundless::random::ModoMovs::MismoTipo;
    op.habilidades = true;
    op.entr_objetos = true;
    let log = aleatorizar(&mut nds, &op, semilla, &nacional).expect("aleatorizar");
    std::fs::write(&a[2], &nds.datos).expect("escribir");
    println!("{log}");
}
