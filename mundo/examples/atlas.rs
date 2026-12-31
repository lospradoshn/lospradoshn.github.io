//! Vuelca las texturas generadas en bruto (RGBA) para verlas:  cargo run -p mundo --example atlas -- carpeta
use std::fs::write;
fn main() {
    let d = std::env::args().nth(1).unwrap_or(".".into());
    write(format!("{d}/hojas.rgba"), mundo::texturas::hojas(512)).unwrap();
    write(format!("{d}/ruido.rgba"), mundo::texturas::ruido(256)).unwrap();
    write(format!("{d}/rotulo.r"), mundo::rotulo::textura(1024, 216)).unwrap();
}
