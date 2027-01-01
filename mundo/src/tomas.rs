//! El recorrido: una toma por cada sección de la página y el camino de la cámara entre ellas.

use crate::mates::*;
use crate::praditos::Gesto;
use crate::trazado::*;

pub struct Toma {
    pub ojo: V3,
    pub mira: V3,
    /// Apertura vertical en grados, para pantalla ancha.
    pub fov: f32,
    /// De qué lado va el texto: −1 izquierda, 1 derecha.
    pub lado: f32,
    /// Fuerza del efecto maqueta (desenfoque arriba y abajo).
    pub maqueta: f32,
    /// Punto por donde pasa la cámara camino a la toma siguiente.
    pub via: V3,
    pub amigo: Amigo,
    pub dice: &'static str,
}

/// Praditos en cada toma.
#[derive(Clone, Copy)]
pub struct Amigo {
    pub p: V3,
    /// Hacia dónde mira, en radianes; None = a la cámara.
    pub giro: Option<f32>,
    pub gesto: Gesto,
    /// Lugar en pantallas verticales, donde la losa tapa la parte de abajo.
    pub vertical: V3,
    /// Dónde toca el suelo si el paseo empieza desde esta toma y él va volando.
    pub suelo: V2,
}

const fn amigo(p: V3, vertical: V3, gesto: Gesto) -> Amigo {
    Amigo { p, giro: None, gesto, vertical, suelo: v2(182.0, -58.0) }
}

impl Toma {
    /// Dónde va Praditos. En los vuelos `p` es relativo a la cámara: derecha, arriba y adelante.
    pub fn lugar(&self, vertical: bool) -> V3 {
        let p = if vertical { self.amigo.vertical } else { self.amigo.p };
        if self.amigo.gesto != Gesto::Vuela {
            return p;
        }
        let d = (self.mira - self.ojo).norm();
        let r = d.cross(V3::ARRIBA).norm();
        self.ojo + r * p.x + r.cross(d) * p.y + d * p.z
    }
}

pub const TOMAS: [Toma; 8] = [
    Toma {
        ojo: v3(164.5, 1.75, -53.0),
        mira: v3(191.0, 8.9, -13.0),
        fov: 50.0,
        lado: 0.0,
        maqueta: 0.0,
        via: v3(190.0, 4.5, -58.0),
        amigo: amigo(v3(169.3, 0.0, -47.4), v3(172.8, 0.0, -42.6), Gesto::Saluda),
        dice: "¡Hola! Soy Praditos. Baje y le enseño la residencial.",
    },
    Toma {
        ojo: v3(206.6, 1.45, -31.0),
        mira: v3(194.6, 5.3, -17.0),
        fov: 56.0,
        lado: -1.0,
        maqueta: 0.0,
        via: v3(196.0, 17.0, -142.0),
        amigo: Amigo {
            p: v3(200.45, GRADAS[0].h, -21.55),
            giro: Some(2.55),
            gesto: Gesto::Sentado,
            vertical: v3(200.45, GRADAS[0].h, -21.55),
            suelo: v2(200.45, -21.55),
        },
        dice: "Desde estas gradas se ve todo el parque.",
    },
    Toma {
        // Sobre el final de la calle norte: se ve dónde se parquea, el kiosco grande y los juegos, sin el poste de por medio.
        ojo: v3(123.2, 9.0, -123.2),
        mira: v3(171.3, 1.4, -104.8),
        fov: 48.0,
        lado: 1.0,
        maqueta: 0.35,
        via: v3(110.0, 170.0, -60.0),
        amigo: amigo(v3(138.6, 0.0, -117.0), v3(143.4, 0.0, -116.4), Gesto::Saluda),
        dice: "Aquí me la paso yo.",
    },
    Toma {
        ojo: v3(44.0, 318.0, 208.0),
        mira: v3(18.0, 0.0, -6.0),
        fov: 44.0,
        lado: -1.0,
        maqueta: 0.85,
        via: v3(14.0, 110.0, 330.0),
        amigo: Amigo { p: v3(2.1, 0.7, 12.5), giro: None, gesto: Gesto::Vuela, vertical: v3(0.7, 1.6, 13.0), suelo: v2(18.0, 112.0) },
        dice: "¡Mire! Las calles parecen las venas de una hoja.",
    },
    Toma {
        ojo: v3(10.4, 2.6, 203.0),
        mira: v3(6.6, 3.7, 167.0),
        fov: 44.0,
        lado: 1.0,
        maqueta: 0.0,
        via: v3(-40.0, 26.0, 290.0),
        amigo: amigo(v3(7.95, 0.2, 194.5), v3(5.4, 0.0, 180.4), Gesto::Saluda),
        dice: "Por aquí se entra. A menos de 20, por favor.",
    },
    Toma {
        ojo: v3(-196.0, 84.0, 330.0),
        mira: v3(96.0, 34.0, 10.0),
        fov: 44.0,
        lado: -1.0,
        maqueta: 0.45,
        via: v3(130.0, 130.0, -120.0),
        amigo: amigo(v3(2.0, 0.9, 12.5), v3(0.6, 1.3, 13.0), Gesto::Vuela),
        dice: "Al fondo está la montaña.",
    },
    Toma {
        ojo: v3(200.0, 1.25, -37.6),
        mira: v3(198.5, 2.3, -24.0),
        fov: 46.0,
        lado: -1.0,
        maqueta: 0.0,
        via: v3(170.0, 74.0, -150.0),
        amigo: amigo(v3(198.1, 0.19, -32.6), v3(200.45, GRADAS[0].h, -21.55), Gesto::Quieto),
        dice: "¿Tiene dudas? Escríbanos, con gusto.",
    },
    // Los lotes de la calle norte, entre la calle y el muro.
    Toma {
        ojo: v3(44.0, 5.5, -147.0),
        mira: v3(-13.0, 2.2, -166.0),
        fov: 46.0,
        lado: -1.0,
        maqueta: 0.25,
        via: v3(0.0, 0.0, 0.0),
        amigo: amigo(v3(31.6, 0.0, -154.4), v3(29.0, 0.0, -153.4), Gesto::Saluda),
        dice: "¿Le gustaría ser vecino? Cuéntenos qué busca.",
    },
];

/// Meseta: la cámara descansa en cada toma y acelera suave entre una y otra.
pub fn meseta(t: f32) -> f32 {
    let x = sat((t - 0.16) / 0.68);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

pub struct Vista {
    pub ojo: V3,
    pub mira: V3,
    pub fov: f32,
    pub lado: f32,
    pub maqueta: f32,
}

/// Dónde está la cámara en el avance `p` (0 = primera toma).
pub fn camino(p: f32) -> Vista {
    let p = p.clamp(0.0, TOMAS.len() as f32 - 1.0);
    let i = (p.floor() as usize).min(TOMAS.len() - 2);
    let t = meseta(p - i as f32);
    let (a, b) = (&TOMAS[i], &TOMAS[i + 1]);
    let u = 1.0 - t;
    Vista {
        ojo: a.ojo * (u * u) + a.via * (2.0 * u * t) + b.ojo * (t * t),
        mira: a.mira.lerp(b.mira, t),
        fov: mezcla(a.fov, b.fov, t),
        lado: mezcla(a.lado, b.lado, t),
        maqueta: mezcla(a.maqueta, b.maqueta, t * t * (3.0 - 2.0 * t)),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::vida::piso;

    #[test]
    fn la_camara_nunca_se_entierra_ni_da_saltos() {
        let mut antes = camino(0.0).ojo;
        for i in 0..=(TOMAS.len() - 1) * 1000 {
            let v = camino(i as f32 / 1000.0);
            assert!(v.ojo.y > piso(v.ojo.xz()) + 0.8, "paso {i}: {:?}", v.ojo);
            assert!((v.ojo - antes).len() < 2.4, "salto en {i}");
            // Fuera de la copa del árbol grande.
            let c = v.ojo - ARBOL.y(12.0);
            assert!(v3(c.x / 20.0, c.y / 11.0, c.z / 20.0).len() > 1.0 || v.ojo.y < 4.0, "dentro del árbol en {i}: {:?}", v.ojo);
            antes = v.ojo;
        }
    }

    #[test]
    fn en_cada_toma_descansa() {
        for i in 0..TOMAS.len() {
            let a = camino(i as f32);
            let b = camino((i as f32 + 0.12).min(TOMAS.len() as f32 - 1.0));
            assert!((a.ojo - b.ojo).len() < 1e-3);
            assert!((a.ojo - TOMAS[i].ojo).len() < 1e-3);
        }
    }

    #[test]
    fn praditos_pisa_firme_y_queda_a_la_vista() {
        for t in &TOMAS {
            for vertical in [false, true] {
                let p = t.lugar(vertical);
                if t.amigo.gesto != Gesto::Vuela {
                    assert!((p.y - piso(p.xz())).abs() < 0.13, "{p:?} piso {}", piso(p.xz()));
                } else {
                    assert!(p.y > 20.0);
                }
                let d = (p + v3(0.0, 0.6, 0.0) - t.ojo).norm();
                assert!(d.dot((t.mira - t.ojo).norm()) > 0.80, "{}", t.dice);
            }
        }
    }
}
