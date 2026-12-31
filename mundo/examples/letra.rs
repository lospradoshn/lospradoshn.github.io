//! Escribe la letra de los títulos en un archivo:  cargo run -p mundo --example letra -- prados.ttf
fn main() {
    let f = mundo::letra::fuente("Prados");
    println!("{} bytes", f.len());
    std::fs::write(std::env::args().nth(1).unwrap_or("prados.ttf".into()), f).unwrap();
}
