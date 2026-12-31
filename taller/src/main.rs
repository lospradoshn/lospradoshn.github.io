//! Taller del sitio: compila la maqueta a WebAssembly, arma `dist` y la sirve en localhost.
//!
//!   cargo run -p taller                construye y sirve en http://localhost:8018
//!   cargo run -p taller -- construir   solo arma dist (versión final, optimizada)
//!   cargo run -p taller -- servir      solo sirve lo que ya está en dist
//!   opciones: --rapido (compila en segundos, para trabajar)   --puerto 8020

mod pagina;
mod servidor;

use std::path::{Path, PathBuf};
use std::process::{Command, exit};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tiene = |a: &str| args.iter().any(|x| x == a);
    let puerto = args.iter().position(|a| a == "--puerto").and_then(|i| args.get(i + 1)).and_then(|p| p.parse().ok()).unwrap_or(8018);
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let dist = raiz.join("dist");
    if !tiene("servir")
        && let Err(e) = construir(&raiz, &dist, tiene("--rapido"))
    {
        eprintln!("No se pudo construir: {e}");
        exit(1);
    }
    if !tiene("construir") {
        servidor::sirve(&dist, puerto);
    }
}

fn construir(raiz: &Path, dist: &Path, rapido: bool) -> Result<(), String> {
    let perfil = if rapido { "rapido" } else { "release" };
    let cargo = std::env::var("CARGO").unwrap_or("cargo".into());
    let bien = Command::new(cargo)
        .current_dir(raiz)
        .args(["build", "-p", "web", "--target", "wasm32-unknown-unknown", "--profile", perfil])
        .status()
        .map_err(|e| e.to_string())?
        .success();
    if !bien {
        return Err("falló la compilación de la maqueta (¿falta `rustup target add wasm32-unknown-unknown`?)".into());
    }
    let destino = std::env::var("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or(raiz.join("target"));
    let wasm = destino.join("wasm32-unknown-unknown").join(perfil).join("web.wasm");
    std::fs::create_dir_all(dist).map_err(|e| e.to_string())?;
    let mut b = wasm_bindgen_cli_support::Bindgen::new();
    b.input_path(&wasm).out_name("maqueta").web(true).map_err(|e| e.to_string())?.typescript(false).remove_name_section(!rapido).remove_producers_section(true);
    b.generate(dist).map_err(|e| format!("{e:?}"))?;
    pagina::escribe(raiz, dist)?;
    let kb = |n: &str| std::fs::metadata(dist.join(n)).map(|m| m.len() / 1024).unwrap_or(0);
    println!("dist lista: maqueta_bg.wasm {} KB, maqueta.js {} KB", kb("maqueta_bg.wasm"), kb("maqueta.js"));
    Ok(())
}
