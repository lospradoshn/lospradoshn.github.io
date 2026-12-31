//! Lo que rodea la residencial: bosque al norte, árboles de carretera y potreros. Todo repartido al azar.

use crate::casas::Copia;
use crate::mates::*;
use crate::trazado::*;

fn arbolito(az: &mut Azar, p: V2, tam: f32) -> Copia {
    let k = az.en(0.72, 1.12);
    Copia { p: p.y(-0.05), giro: az.en(0.0, TAU), tam, tinte: [k * az.en(0.86, 1.16), k, k * az.en(0.75, 1.05)], orden: 0.0 }
}

/// Árboles vistos de lejos.
pub fn bosque() -> Vec<Copia> {
    let mut az = Azar::new(2025);
    let mut v: Vec<Copia> = Vec::new();
    let libre = |p: V2, m: f32| dist_via(p) > m && !dentro(p, &CONTORNO) && dist_poli(p, &CONTORNO) > m && dist_calle(p) > m;
    // Franja de bosque al norte.
    let (a, b) = (v2(-175.0, -224.0), v2(300.0, -108.0));
    let u = (b - a).norm();
    let n = v2(u.y, -u.x);
    for _ in 0..420 {
        let p = a + u * az.en(-40.0, (b - a).len()) + n * (7.0 + 78.0 * az.f().powf(1.3));
        if libre(p, 5.0) {
            let t = az.en(0.85, 1.55);
            v.push(arbolito(&mut az, p, t));
        }
    }
    // Hileras junto a la carretera y al bulevar.
    for s in VIAS {
        let largo = (s.b - s.a).len();
        let u = (s.b - s.a) / largo;
        let mut t = az.en(0.0, 14.0);
        while t < largo {
            for lado in [-1.0f32, 1.0] {
                let p = s.a + u * t + u.perp() * (lado * (s.m + az.en(4.0, 13.0)));
                if az.si(if s.m < 6.0 { 0.62 } else { 0.22 }) && libre(p, 3.5) {
                    let e = az.en(0.7, 1.35);
                    v.push(arbolito(&mut az, p, e));
                }
            }
            t += az.en(9.0, 19.0);
        }
    }
    // Sueltos en los potreros, y cercas vivas más lejos.
    for _ in 0..150 {
        let g = az.en(0.0, TAU);
        let p = v2(40.0, 0.0) + v2(g.cos(), g.sin()) * az.en(230.0, 900.0);
        if libre(p, 12.0) {
            let e = az.en(0.8, 1.7);
            v.push(arbolito(&mut az, p, e));
        }
    }
    for _ in 0..34 {
        let g = az.en(0.0, TAU);
        let c = v2(g.cos(), g.sin()) * az.en(420.0, 1250.0);
        let d = v2(0.956, -0.292).gira(if az.si(0.5) { PI * 0.5 } else { 0.0 });
        for i in 0..az.n(9) + 8 {
            let p = c + d * (i as f32 * az.en(9.0, 14.0)) + v2(az.en(-3.0, 3.0), az.en(-3.0, 3.0));
            if libre(p, 14.0) {
                let e = az.en(1.0, 1.9);
                v.push(arbolito(&mut az, p, e));
            }
        }
    }
    v
}

/// Arbolitos sembrados dentro de las áreas verdes.
pub fn siembra() -> Vec<Copia> {
    let mut az = Azar::new(88);
    let mut v = Vec::new();
    // A lo largo del lado este del parque.
    let (a, b) = (v2(199.0, 38.0), v2(251.0, -103.0));
    for i in 0..19 {
        let p = a.lerp(b, i as f32 / 18.0) + v2(az.en(-1.2, 0.6), az.en(-1.0, 1.0));
        if (p - ARBOL).len() > 15.0 {
            let e = az.en(0.62, 0.95);
            v.push(arbolito(&mut az, p, e));
        }
    }
    for (p, e) in [
        (JARDINERA, 0.9),
        (v2(141.0, -96.0), 1.0),
        (v2(150.0, -72.0), 0.85),
        (v2(214.0, -97.0), 0.8),
        (v2(176.0, -40.0), 0.9),
        (v2(222.0, -66.0), 0.75),
        (v2(148.0, -24.0), 0.8),
        (v2(12.0, -38.0), 0.95),
        (v2(21.0, -27.0), 0.8),
        (v2(-49.0, -44.0), 1.0),
        (v2(-172.0, -34.0), 1.0),
        (v2(-160.0, 2.0), 0.8),
        (v2(14.0, 112.0), 0.8),
        (v2(37.0, 96.0), 0.7),
    ] {
        v.push(arbolito(&mut az, p, e));
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nada_crece_en_la_calle() {
        let (b, s) = (bosque(), siembra());
        println!("bosque {} siembra {}", b.len(), s.len());
        assert!((400..1300).contains(&b.len()));
        for c in b.iter().chain(&s) {
            assert!(dist_calle(c.p.xz()) > 2.0 && dist_via(c.p.xz()) > 1.0);
        }
        assert!(s.iter().all(|c| dist_sendero(c.p.xz()) > 0.6), "un arbolito quedó sobre un sendero");
    }
}
