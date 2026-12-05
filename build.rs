// Pone el logo de OryzaLab como icono del .exe de Windows.
fn main() {
    println!("cargo:rerun-if-changed=assets/OryzaLab.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/OryzaLab.ico");
        r.set("ProductName", "OryzaLab");
        r.set("FileDescription", "OryzaLab - Editor de partidas de Pokémon Boundless Black 2");
        if let Err(e) = r.compile() {
            println!("cargo:warning=No se ha podido poner el icono al .exe: {e}");
        }
    }
}
