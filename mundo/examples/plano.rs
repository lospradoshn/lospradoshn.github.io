//! Dibuja el plano en SVG para revisarlo a ojo:  cargo run -p mundo --example plano > plano.svg
use mundo::{mates::*, trazado::*};
fn main() {
    println!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-270 -300 640 640" width="1000" height="1000"><rect x="-270" y="-300" width="640" height="640" fill="#dfe8cf"/>"##
    );
    for v in VIAS {
        println!(r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#9a9a96" stroke-width="{}"/>"##, v.a.x, v.a.y, v.b.x, v.b.y, v.m * 2.0);
    }
    let poli = |p: &[V2]| p.iter().map(|q| format!("{},{}", q.x, q.y)).collect::<Vec<_>>().join(" ");
    println!(r##"<polygon points="{}" fill="#c9dca8" stroke="#333" stroke-width="1"/>"##, poli(&CONTORNO));
    for q in parques() {
        println!(r##"<polygon points="{}" fill="#a9cf7c"/>"##, poli(q));
    }
    for i in 0..320 {
        for j in 0..320 {
            let p = v2(-270.0 + i as f32 * 2.0 + 1.0, -300.0 + j as f32 * 2.0 + 1.0);
            if dist_calle(p) < 0.0 {
                println!(r##"<rect x="{}" y="{}" width="2.1" height="2.1" fill="#c9c5ba"/>"##, p.x - 1.0, p.y - 1.0);
            } else if dist_sendero(p) < 0.0 {
                println!(r##"<rect x="{}" y="{}" width="2.1" height="2.1" fill="#fff"/>"##, p.x - 1.0, p.y - 1.0);
            }
        }
    }
    for l in parcelas() {
        let (f, s) = (l.frente * (l.fondo * 0.5), l.frente.perp() * 6.0);
        let c = l.centro;
        println!(
            r##"<polygon points="{}" fill="{}" stroke="#555" stroke-width=".4"/>"##,
            poli(&[c + f + s, c + f - s, c - f - s, c - f + s]),
            if l.orden < 0.5 { "#e9b9a0" } else { "none" }
        );
    }
    for p in postes() {
        println!(r##"<circle cx="{}" cy="{}" r="1.4" fill="#d90"/>"##, p.p.x, p.p.y);
    }
    for (p, _) in altos() {
        println!(r##"<circle cx="{}" cy="{}" r="1.2" fill="#c00"/>"##, p.x, p.y);
    }
    for r in rampas() {
        let p: Vec<V2> = r.iter().map(|q| q.0).collect();
        println!(r##"<polyline points="{}" fill="none" stroke="#06c" stroke-width="1"/>"##, poli(&p));
    }
    for (p, r) in ARBOLES.iter().chain(std::iter::once(&(ARBOL, 18.0))) {
        println!(r##"<circle cx="{}" cy="{}" r="{r}" fill="#2c6b2f" fill-opacity=".45"/>"##, p.x, p.y);
    }
    for p in [KIOSCO, PABELLON, JARDINERA, PLAZA, PORTICO] {
        println!(r##"<circle cx="{}" cy="{}" r="3" fill="#c22"/>"##, p.x, p.y);
    }
    let (lado, c, m) = SALIDA;
    let u = (CONTORNO[lado + 1] - CONTORNO[lado]).norm() * m;
    println!(r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#1f4437" stroke-width="2.5"/>"##, (c - u).x, (c - u).y, (c + u).x, (c + u).y);
    println!("</svg>");
    eprintln!("{} parcelas, {} postes, {} rampas", parcelas().len(), postes().len(), rampas().len());
}
