//! Servidor mínimo para revisar el sitio en esta computadora. Solo atiende a localhost y solo entrega `dist`.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};

pub fn sirve(dist: &Path, puerto: u16) {
    let l = match TcpListener::bind(("127.0.0.1", puerto)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("El puerto {puerto} no está libre ({e}). Pruebe con --puerto {}", puerto + 1);
            std::process::exit(1);
        }
    };
    println!("Listo: http://localhost:{puerto}   (Ctrl+C para terminar)");
    for c in l.incoming().flatten() {
        let d = dist.to_path_buf();
        std::thread::spawn(move || {
            let _ = atiende(c, &d);
        });
    }
}

fn tipo(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "json" | "webmanifest" => "application/json",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        _ => "application/octet-stream",
    }
}

/// Convierte la ruta pedida en un archivo de `dist`, sin dejar salir de la carpeta.
fn archivo(dist: &Path, ruta: &str) -> Option<PathBuf> {
    let limpia = ruta.split(['?', '#']).next()?.trim_start_matches('/');
    let p = Path::new(limpia);
    if p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let mut f = dist.join(p);
    if f.is_dir() {
        f = f.join("index.html");
    }
    f.is_file().then_some(f)
}

fn atiende(mut c: TcpStream, dist: &Path) -> std::io::Result<()> {
    c.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut l = BufReader::new(c.try_clone()?);
    let mut pide = String::new();
    l.read_line(&mut pide)?;
    let mut linea = String::new();
    while l.read_line(&mut linea)? > 2 {
        linea.clear();
    }
    let mut p = pide.split_whitespace();
    let (metodo, ruta) = (p.next().unwrap_or(""), p.next().unwrap_or("/"));
    let (estado, mime, cuerpo) = match archivo(dist, ruta) {
        _ if metodo != "GET" && metodo != "HEAD" => ("405 Method Not Allowed", "text/plain; charset=utf-8", b"Solo lectura".to_vec()),
        Some(f) => ("200 OK", tipo(&f), std::fs::read(&f)?),
        None => ("404 Not Found", "text/html; charset=utf-8", std::fs::read(dist.join("404.html")).unwrap_or(b"No existe".to_vec())),
    };
    write!(
        c,
        "HTTP/1.1 {estado}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        cuerpo.len()
    )?;
    if metodo != "HEAD" {
        c.write_all(&cuerpo)?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn no_deja_salir_de_la_carpeta() {
        let d = std::env::temp_dir().join("taller_prueba");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("index.html"), "hola").unwrap();
        assert!(archivo(&d, "/").is_some());
        assert!(archivo(&d, "/index.html?x=1").is_some());
        for mala in ["/../Cargo.toml", "/..%2f", "/C:/Windows/win.ini", "//etc/passwd", "/a/../../b"] {
            assert!(archivo(&d, mala).is_none(), "{mala}");
        }
    }
}
