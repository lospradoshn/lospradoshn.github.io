//! Árboles que crecen solos: las ramas buscan luz dentro de la copa (colonización del espacio)
//! y el grosor sale de cuántas ramas sostiene cada una, como en un árbol de verdad.

use crate::lindero::Piezas;
use crate::malla::*;
use crate::mates::*;

/// Un ramillete de hojas: una tarjeta que el sombreador orienta y mece.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Hoja {
    pub p: [f32; 3],
    pub tam: f32,
    /// Hacia dónde "mira" la copa en ese punto (da el volumen de la luz) y profundidad dentro de la copa.
    pub n: [i8; 4],
    /// Giro, figura del atlas, matiz y fase del viento.
    pub x: [u8; 4],
}

pub struct Arbol {
    pub tronco: Malla,
    pub hojas: Vec<Hoja>,
    pub alto: f32,
    pub radio: f32,
    /// Puntas de ramas gruesas, por si alguien quiere treparse.
    pub ramas: Vec<V3>,
    /// Cuántos índices del tronco dibujar según la distancia: todo, sin ramitas, solo lo grueso.
    pub cortes: [usize; 3],
}

pub struct Especie {
    pub semilla: u64,
    /// Altura donde empieza la copa.
    pub fuste: f32,
    /// Medio ancho y alto de la copa.
    pub copa: V2,
    pub puntos: usize,
    pub paso: f32,
    pub hojas: usize,
    pub hoja: f32,
    pub grosor: f32,
    pub raices: f32,
    pub corteza: u32,
    pub figura: u8,
    /// Qué tanto se aplana la copa por abajo (0 = bola, 1 = sombrilla).
    pub sombrilla: f32,
    /// Cuánto cielo se ve entre las ramas, de 0 a 1.
    pub huecos: f32,
}

struct Nodo {
    p: V3,
    padre: usize,
    hijos: u32,
    r: f32,
}

/// Casillas del tamaño de la distancia mínima entre dos ramas, para saber rápido si ya hay una muy cerca. Se reparten en
/// una cantidad fija de cubetas: si dos casillas caen en la misma no importa, porque siempre se mide la distancia.
struct Casillas {
    lado: f32,
    cubetas: Vec<Vec<V3>>,
}

impl Casillas {
    fn new(lado: f32) -> Casillas {
        Casillas { lado, cubetas: vec![Vec::new(); 4096] }
    }
    fn casilla(&self, p: V3) -> [i32; 3] {
        [p.x, p.y, p.z].map(|v| (v / self.lado).floor() as i32)
    }
    fn cubeta([x, y, z]: [i32; 3]) -> usize {
        (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791)) as usize & 4095
    }
    fn pon(&mut self, p: V3) {
        let i = Casillas::cubeta(self.casilla(p));
        self.cubetas[i].push(p);
    }
    /// ¿Hay algo a menos de un lado de distancia?
    fn hay(&self, p: V3) -> bool {
        let [x, y, z] = self.casilla(p);
        (-1..=1)
            .any(|i| (-1..=1).any(|j| (-1..=1).any(|k| self.cubetas[Casillas::cubeta([x + i, y + j, z + k])].iter().any(|q| (*q - p).len2() < self.lado * self.lado))))
    }
}

/// Un punto de luz: dónde está, cuál es la rama más cercana y a qué distancia (al cuadrado).
struct Luz {
    p: V3,
    rama: usize,
    d2: f32,
}

/// Las ramas ya crecidas no se mueven: cada punto de luz recuerda la suya y solo se compara con las nuevas.
fn compara(luz: &mut [Luz], nodos: &[Nodo], vistos: &mut usize) {
    let nuevas: Vec<V3> = nodos[*vistos..].iter().map(|n| n.p).collect();
    for l in luz {
        for (i, q) in nuevas.iter().enumerate() {
            let d2 = (*q - l.p).len2();
            if d2 < l.d2 {
                (l.rama, l.d2) = (*vistos + i, d2);
            }
        }
    }
    *vistos = nodos.len();
}

pub fn crece(e: &Especie) -> Arbol {
    let mut az = Azar::new(e.semilla);
    let alcance = (e.copa.x * 0.55).max(e.paso * 3.5);
    let muerte = e.paso * 1.9;
    let centro = v3(0.0, e.fuste + e.copa.y * mezcla(0.42, 0.12, e.sombrilla), 0.0);

    // Puntos de luz repartidos en la copa, con racimos para que no quede una bola perfecta.
    let mut luz: Vec<V3> = Vec::with_capacity(e.puntos);
    let giro = az.en(0.0, 100.0);
    let mut intentos = 0;
    while luz.len() < e.puntos && intentos < e.puntos * 60 {
        intentos += 1;
        let q = v3(az.en(-1.0, 1.0), az.en(-1.0, 1.0), az.en(-1.0, 1.0));
        let r = q.len();
        if r > 1.0 {
            continue;
        }
        let abajo = if q.y < 0.0 { mezcla(1.0, 0.34, e.sombrilla) } else { 1.0 };
        let borde = 0.80 + 0.36 * (ruido3(q.norm() * 2.3 + v3(giro, 3.0, 7.0)) - 0.35);
        if r > borde || (r < 0.35 && az.si(0.7)) {
            continue;
        }
        if ruido3(q * 3.3 + v3(giro, 0.0, 40.0)) < 0.22 + 0.36 * e.huecos {
            continue;
        }
        luz.push(centro + v3(q.x * e.copa.x, q.y * e.copa.y * abajo, q.z * e.copa.x));
    }

    // Tronco hasta donde empieza la copa.
    let mut nodos: Vec<Nodo> = vec![Nodo { p: V3::CERO, padre: usize::MAX, hijos: 0, r: 0.0 }];
    let mut juntas = Casillas::new(e.paso * 0.35);
    let ladeo = v3(az.en(-0.07, 0.07), 0.0, az.en(-0.07, 0.07));
    let mut p = V3::CERO;
    while p.y < e.fuste {
        let d = (V3::ARRIBA + ladeo + v3(az.en(-0.08, 0.08), 0.0, az.en(-0.08, 0.08))).norm();
        p += d * e.paso;
        nodos.push(Nodo { p, padre: nodos.len() - 1, hijos: 0, r: 0.0 });
    }
    // Solo la punta del tronco echa ramas.
    let mut vistos = nodos.len().saturating_sub(3);
    nodos[vistos..].iter().for_each(|n| juntas.pon(n.p));
    let mut luz: Vec<Luz> = luz.into_iter().map(|p| Luz { p, rama: 0, d2: f32::MAX }).collect();
    compara(&mut luz, &nodos, &mut vistos);

    // Cada punto de luz jala a la rama más cercana; al llegar, se apaga.
    for vuelta in 0..260 {
        let mut jalon: Vec<(u32, V3)> = vec![(0, V3::CERO); nodos.len()];
        for l in luz.iter().filter(|l| l.d2 < alcance * alcance) {
            let j = &mut jalon[l.rama];
            j.0 += 1;
            j.1 += (l.p - nodos[l.rama].p).norm();
        }
        if jalon.iter().all(|j| j.0 == 0) {
            // Todavía no alcanza la copa: sigue hacia el centro.
            if vuelta < 40 && !luz.is_empty() {
                let u = nodos.len() - 1;
                let q = nodos[u].p + (centro - nodos[u].p + v3(0.0, 0.5, 0.0)).norm() * e.paso;
                nodos.push(Nodo { p: q, padre: u, hijos: 0, r: 0.0 });
                juntas.pon(q);
                compara(&mut luz, &nodos, &mut vistos);
                continue;
            }
            break;
        }
        let antes = nodos.len();
        for (i, (_, d)) in jalon.into_iter().enumerate().filter(|(_, j)| j.0 > 0) {
            let o = nodos[i].p;
            let atras = if nodos[i].padre != usize::MAX { (o - nodos[nodos[i].padre].p).norm() } else { V3::ARRIBA };
            let dir = (d.norm() + atras * 0.45 + az.dir() * 0.22).norm();
            let q = o + dir * e.paso;
            if nodos[i].hijos >= 3 || juntas.hay(q) {
                continue;
            }
            nodos[i].hijos += 1;
            nodos.push(Nodo { p: q, padre: i, hijos: 0, r: 0.0 });
            juntas.pon(q);
        }
        compara(&mut luz, &nodos, &mut vistos);
        luz.retain(|l| l.d2 > muerte * muerte);
        if nodos.len() == antes || nodos.len() > 14_000 {
            break;
        }
    }

    // Grosor de abajo hacia arriba: r^k del padre = suma de r^k de los hijos.
    const K: f32 = 2.35;
    let punta = e.paso * 0.035;
    let mut suma = vec![0.0f32; nodos.len()];
    for i in (0..nodos.len()).rev() {
        if suma[i] == 0.0 {
            suma[i] = punta.powf(K);
        }
        nodos[i].r = suma[i].powf(1.0 / K);
        let padre = nodos[i].padre;
        if padre != usize::MAX {
            let s = suma[i];
            suma[padre] += s;
        }
    }
    let k = e.grosor / nodos[0].r;
    for n in &mut nodos {
        // Las ramas finas casi no cambian; el tronco toma el grosor pedido.
        let f = suave(punta * 1.5, punta * 14.0, n.r);
        n.r *= mezcla(1.0, k, f);
    }
    // Suaviza los quiebres.
    for _ in 0..2 {
        for i in 1..nodos.len() {
            let a = nodos[nodos[i].padre].p;
            nodos[i].p = nodos[i].p.lerp(a, 0.12);
        }
    }

    let mut hijos: Vec<Vec<usize>> = vec![Vec::new(); nodos.len()];
    for i in 1..nodos.len() {
        hijos[nodos[i].padre].push(i);
    }

    let mut m = Malla::new();
    let corteza = pinta(e.corteza, 0.95, Mat::Corteza);
    let mut pend = vec![(0usize, 0usize)];
    let mut ramas = Vec::new();
    let fase = az.en(0.0, TAU);
    let mut tramos: Vec<(bool, f32, Vec<V3>, Vec<f32>)> = Vec::new();
    while let Some((desde, ini)) = pend.pop() {
        let (mut camino, mut radio) = (Vec::new(), Vec::new());
        if desde != ini {
            camino.push(nodos[desde].p);
            radio.push(nodos[ini].r * 1.05);
        }
        let mut i = ini;
        loop {
            camino.push(nodos[i].p);
            radio.push(nodos[i].r);
            let Some(&sig) = hijos[i].iter().max_by(|a, b| nodos[**a].r.total_cmp(&nodos[**b].r)) else { break };
            for &h in &hijos[i] {
                if h != sig {
                    pend.push((i, h));
                }
            }
            i = sig;
        }
        let r0 = radio[radio.len().min(2) - 1];
        if r0 < e.paso * 0.022 {
            continue;
        }
        if r0 > e.grosor * 0.16 && camino.len() > 6 {
            ramas.push(camino[camino.len() / 2]);
        }
        tramos.push((ini == 0, r0, camino, radio));
    }
    tramos.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)));
    let mut cortes = [0usize; 3];
    for (es_tronco, r0, mut camino, mut radio) in tramos {
        let lados = if r0 > e.grosor * 0.5 {
            20
        } else if r0 > e.grosor * 0.16 {
            9
        } else if r0 > e.paso * 0.09 {
            6
        } else {
            4
        };
        if es_tronco && e.raices > 0.0 {
            // Más anillos abajo para que las raíces abran con suavidad.
            let (c1, r1) = (camino[1], radio[1]);
            for f in [0.72f32, 0.48, 0.28, 0.12] {
                camino.insert(1, camino[0].lerp(c1, f));
                radio.insert(1, mezcla(radio[0], r1, f));
            }
            camino[0].y -= 0.25;
        }
        let ys: Vec<f32> = camino.iter().map(|c| c.y.max(0.0)).collect();
        let (rz, g) = (e.raices, e.grosor);
        m.tubo_con(
            &camino,
            &radio,
            lados,
            corteza,
            false,
            |i, a, r| {
                if !es_tronco || rz == 0.0 {
                    return r;
                }
                // Contrafuertes: costillas que se ensanchan hacia el suelo.
                let onda = (0.5 + 0.5 * (a * 5.0 + fase + (a * 2.0).sin() * 0.7).cos()).powi(2);
                let y = ys[i] / (g * 2.1);
                r * (1.0 + 0.10 * onda) + g * rz * (0.22 + onda) * (-y * 2.6).exp() * 0.9
            },
            0.55,
        );
        cortes[0] = m.i.len();
        if r0 > e.paso * 0.085 || es_tronco {
            cortes[1] = m.i.len();
        }
        if r0 > e.grosor * 0.30 || es_tronco {
            cortes[2] = m.i.len();
        }
    }

    // Hojas en las ramas finas, repartidas entre las puntas.
    let finas: Vec<usize> = (1..nodos.len()).filter(|&i| nodos[i].r < e.paso * 0.16 && nodos[i].p.y > e.fuste * 0.6).collect();
    let mut hojas = Vec::with_capacity(e.hojas);
    if !finas.is_empty() {
        let peso: Vec<f32> = finas.iter().map(|&i| if hijos[i].is_empty() { 3.0 } else { 1.0 }).collect();
        let total: f32 = peso.iter().sum();
        let mut acum = 0.0;
        let mut puestas = 0.0;
        for (j, &i) in finas.iter().enumerate() {
            acum += peso[j] / total * e.hojas as f32;
            while puestas < acum {
                puestas += 1.0;
                let q = nodos[i].p + az.dir() * (e.hoja * az.en(0.05, 0.62)) + v3(0.0, e.hoja * 0.08, 0.0);
                let rel = q - centro;
                let n = v3(rel.x / e.copa.x, rel.y / e.copa.y * 1.15 + 0.28, rel.z / e.copa.x);
                let prof = sat(1.25 - (rel / v3x(e.copa)).len());
                let nn = (n.norm() * 0.85 + az.dir() * 0.30).norm();
                let mut n8 = n8(nn);
                n8[3] = (prof * 127.0) as i8;
                hojas.push(Hoja { p: q.arr(), tam: e.hoja * az.en(0.72, 1.22), n: n8, x: [az.n(256) as u8, e.figura, az.n(256) as u8, az.n(256) as u8] });
            }
        }
    }
    // Barajadas: dibujar las primeras deja la copa pareja, solo más rala.
    for i in (1..hojas.len()).rev() {
        hojas.swap(i, az.n(i + 1));
    }
    let alto = nodos.iter().fold(0.0f32, |a, n| a.max(n.p.y));
    Arbol { tronco: m, hojas, alto, radio: e.copa.x, ramas, cortes }
}

fn v3x(c: V2) -> DivV3 {
    DivV3(v3(c.x, c.y, c.x))
}
struct DivV3(V3);
impl std::ops::Div<DivV3> for V3 {
    type Output = V3;
    fn div(self, o: DivV3) -> V3 {
        v3(self.x / o.0.x, self.y / o.0.y, self.z / o.0.z)
    }
}

// ---------------------------------------------------------------- especies

/// El árbol grande del parque, el del logo: copa muy ancha, tronco grueso con raíces altas.
pub fn arbol_grande(calidad: f32) -> Arbol {
    crece(&Especie {
        semilla: 1804,
        fuste: 6.2,
        copa: v2(18.6, 12.4),
        puntos: 3100,
        paso: 0.74,
        hojas: (19_000.0 * calidad) as usize,
        hoja: 1.02 / calidad.sqrt(),
        grosor: 1.30,
        raices: 1.05,
        corteza: 0x8c7a6b,
        figura: 0,
        sombrilla: 0.92,
        huecos: 0.72,
    })
}

/// Árboles grandes de las calles y la entrada, unos metros más pequeños.
pub fn arbol_mayor(semilla: u64, calidad: f32) -> Arbol {
    crece(&Especie {
        semilla,
        fuste: 6.4,
        copa: v2(11.8, 10.2),
        puntos: 1500,
        paso: 0.78,
        hojas: (6_800.0 * calidad) as usize,
        hoja: 1.08 / calidad.sqrt(),
        grosor: 0.78,
        raices: 0.8,
        corteza: 0x8f7b69,
        figura: 0,
        sombrilla: 0.60,
        huecos: 0.62,
    })
}

/// El del redondel del este: tronco muy grueso con contrafuertes, y la copa empieza alta.
pub fn arbol_redondel(calidad: f32) -> Arbol {
    crece(&Especie {
        semilla: 23,
        fuste: 7.6,
        copa: v2(9.6, 9.0),
        puntos: 900,
        paso: 0.86,
        hojas: (5_600.0 * calidad) as usize,
        hoja: 1.08 / calidad.sqrt(),
        grosor: 1.62,
        raices: 0.72,
        corteza: 0x8b7a6e,
        figura: 0,
        sombrilla: 0.45,
        huecos: 0.60,
    })
}

/// El de la esquina sur: bota casi todas las hojas en la época seca, así que se ven sus ramas.
pub fn arbol_ralo(calidad: f32) -> Arbol {
    crece(&Especie {
        semilla: 12,
        fuste: 6.6,
        copa: v2(11.4, 9.4),
        puntos: 1150,
        paso: 0.80,
        hojas: (900.0 * calidad.max(0.6)) as usize,
        hoja: 0.86,
        grosor: 0.98,
        raices: 0.8,
        corteza: 0x857468,
        figura: 0,
        sombrilla: 0.72,
        huecos: 0.55,
    })
}

/// Bombillos colgados del árbol grande: una tira enrollada al tronco y otra que va de rama en rama alrededor.
/// Sale en el marco del árbol.
pub fn guirnalda(a: &Arbol) -> Piezas {
    let mut o = Piezas::new();
    // Solo el tronco: lo que queda cerca del eje y debajo de la copa.
    let tronco: Vec<V3> = a.tronco.v.iter().filter(|v| v.p[1] < 7.0 && v.p[0].abs() < 2.6 && v.p[2].abs() < 2.6).map(|v| v3(v.p[0], v.p[1], v.p[2])).collect();
    // Por dónde pasa la corteza a cierta altura y en cierta dirección.
    let corteza = |y: f32, g: f32| {
        let anillo: Vec<V2> = tronco.iter().filter(|v| (v.y - y).abs() < 0.55).map(|v| v.xz()).collect();
        let c = anillo.iter().fold(V2::default(), |s, p| s + *p) / anillo.len().max(1) as f32;
        let d = v2(g.cos(), g.sin());
        let r = anillo.iter().map(|p| *p - c).filter(|q| q.norm().dot(d) > 0.93).fold(0.0f32, |m, q| m.max(q.len()));
        (c + d * (r.max(0.6) + 0.07)).y(y)
    };
    let mut tiras: Vec<Vec<V3>> = Vec::new();
    let n = 54;
    tiras.push((0..=n).map(|i| i as f32 / n as f32).map(|t| corteza(mezcla(1.9, 6.0, t), t * TAU * 3.0)).collect());
    // De rama en rama: en cada rumbo, la ramita que cuelga más bajo a buena distancia del tronco.
    let k = 9usize;
    let mut puntos = vec![(f32::MAX, V3::CERO); k];
    for v in &a.tronco.v {
        let p = v3(v.p[0], v.p[1], v.p[2]);
        let r = p.xz().len();
        if p.y > 4.2 && p.y < 12.0 && r > 4.0 && r < 9.5 {
            let i = ((p.z.atan2(p.x) / TAU).rem_euclid(1.0) * k as f32) as usize % k;
            let peso = p.y + 0.5 * (r - 6.4).abs();
            if peso < puntos[i].0 {
                puntos[i] = (peso, p);
            }
        }
    }
    let puntos: Vec<V3> = puntos.into_iter().filter(|p| p.0 < f32::MAX).map(|p| p.1).collect();
    for i in 0..puntos.len() {
        let (p, q) = (puntos[i], puntos[(i + 1) % puntos.len()]);
        let baja = (p - q).len() * 0.13;
        let n = 12;
        tiras.push((0..=n).map(|j| j as f32 / n as f32).map(|t| p.lerp(q, t) - v3(0.0, baja * 4.0 * t * (1.0 - t) + 0.05, 0.0)).collect());
    }
    let (negro, vidrio) = (pinta(0x1b1c1e, 0.6, Mat::Mate), pinta(0xffd9a2, 0.2, Mat::Luz).con_luz(255));
    for t in tiras {
        // Un bombillo cada 65 cm de cable, aunque cambie de tramo.
        let mut falta = 0.3;
        for w in t.windows(2) {
            o.hilo(w[0], w[1], 0.016, 0.06);
            let largo = (w[1] - w[0]).len();
            while falta < largo {
                let p = w[0].lerp(w[1], falta / largo);
                o.m.caja_caras(p - v3(0.018, 0.075, 0.018), p + v3(0.018, 0.0, 0.018), negro, 0b110011);
                o.m.esfera(p - v3(0.0, 0.125, 0.0), v3(0.048, 0.062, 0.048), 6, vidrio);
                falta += 0.65;
            }
            falta -= largo;
        }
    }
    o
}

/// Hojas secas en el suelo, alrededor de un árbol.
pub fn hojarasca(m: &mut Malla, c: V2, radio: f32, cuantas: usize, semilla: u64, suelo: impl Fn(V2) -> Option<f32>) {
    let mut az = Azar::new(semilla);
    for _ in 0..cuantas {
        let (a, r) = (az.en(0.0, TAU), radio * az.f().powf(0.62));
        let p = c + v2(a.cos(), a.sin()) * r;
        let Some(y) = suelo(p) else { continue };
        let k = pinta(az.de(&[0x8a4f24, 0xa9652c, 0x6e4022, 0xb98a30, 0x94562a, 0x5f3a22]), 0.9, Mat::Mate);
        let (l, w, g) = (az.en(0.10, 0.17), az.en(0.06, 0.10), az.en(0.0, TAU));
        // Lámina apenas doblada por el nervio.
        m.en(M4::coloca(p.y(y + 0.012), g, 1.0), |m| {
            let (e, f) = (az.en(0.01, 0.045), az.en(0.01, 0.045));
            m.quad(v3(-l, 0.0, 0.0), v3(0.0, e, w), v3(l, 0.01, 0.0), v3(0.0, 0.0, 0.0), k);
            m.quad(v3(-l, 0.0, 0.0), v3(0.0, 0.0, 0.0), v3(l, 0.01, 0.0), v3(0.0, f, -w), k.tono(0.9));
        });
    }
}

/// Árbol de jardín.
pub fn arbol_jardin(semilla: u64, calidad: f32) -> Arbol {
    crece(&Especie {
        semilla,
        fuste: 1.7,
        copa: v2(2.3, 2.9),
        puntos: 260,
        paso: 0.42,
        hojas: (620.0 * calidad) as usize,
        hoja: 0.66 / calidad.sqrt(),
        grosor: 0.12,
        raices: 0.0,
        corteza: 0x7a6652,
        figura: 1,
        sombrilla: 0.2,
        huecos: 0.3,
    })
}

/// Árbol de bosque visto de lejos: pocas tarjetas grandes.
pub fn arbol_bosque(semilla: u64) -> Arbol {
    crece(&Especie {
        semilla,
        fuste: 3.2,
        copa: v2(3.6, 5.6),
        puntos: 150,
        paso: 0.95,
        hojas: 170,
        hoja: 2.15,
        grosor: 0.2,
        raices: 0.0,
        corteza: 0x6d5c4a,
        figura: 1,
        sombrilla: 0.0,
        huecos: 0.35,
    })
}

/// Arbusto o tramo de seto: solo hojas. Mide un metro de ancho; la escena lo estira.
pub fn arbusto(semilla: u64, cuantas: usize, figura: u8, tam: f32) -> Vec<Hoja> {
    let mut az = Azar::new(semilla);
    let mut v: Vec<Hoja> = (0..cuantas)
        .map(|i| {
            // Reparto parejo sobre media esfera, un poco hacia adentro.
            let t = (i as f32 + 0.5) / cuantas as f32;
            let y = mezcla(-0.25, 1.0, t);
            let a = i as f32 * 2.399_963;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let d = v3(r * a.cos(), y, r * a.sin());
            let k = az.en(0.30, 0.46);
            let mut n = n8((d + az.dir() * 0.25 + v3(0.0, 0.25, 0.0)).norm());
            n[3] = (sat((0.46 - k) * 5.0) * 100.0) as i8;
            Hoja { p: [d.x * k, 0.40 + d.y * k * 0.95, d.z * k], tam: tam * az.en(0.8, 1.2), n, x: [az.n(256) as u8, figura, az.n(256) as u8, az.n(256) as u8] }
        })
        .collect();
    for i in (1..v.len()).rev() {
        v.swap(i, az.n(i + 1));
    }
    v
}

/// Palmera: tronco curvo y hojas en penacho, cada una una tarjeta larga doblada.
pub fn palmera(semilla: u64) -> (Malla, Malla) {
    let mut az = Azar::new(semilla);
    let (mut tronco, mut hojas) = (Malla::new(), Malla::new());
    let alto = az.en(5.5, 7.5);
    let ladeo = az.en(0.3, 0.9);
    let giro = az.en(0.0, TAU);
    let n = 11;
    let camino: Vec<V3> = (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            v3(giro.cos() * ladeo * t * t, alto * t - 0.1, giro.sin() * ladeo * t * t)
        })
        .collect();
    let radio: Vec<f32> = (0..n).map(|i| mezcla(0.19, 0.11, i as f32 / (n - 1) as f32) + if i == 0 { 0.09 } else { 0.0 }).collect();
    tronco.tubo(&camino, &radio, 9, pinta(0x9b8a72, 0.95, Mat::Corteza), false);
    let cima = camino[n - 1];
    let k = pinta(0x5f8f3a, 0.55, Mat::Seto);
    for h in 0..17 {
        let a = h as f32 / 17.0 * TAU * 3.0 + az.en(-0.2, 0.2);
        let sube = az.en(-0.25, 1.0);
        let largo = az.en(2.3, 3.1);
        let d = v3(a.cos(), 0.0, a.sin());
        let l = v3(-a.sin(), 0.0, a.cos());
        let puntos: Vec<V3> = (0..7)
            .map(|i| {
                let t = i as f32 / 6.0;
                cima + d * (largo * t * (1.0 - 0.16 * t)) + v3(0.0, sube * t * 1.5 - 2.1 * t * t, 0.0)
            })
            .collect();
        // Folíolos a los lados del nervio.
        for i in 0..6 {
            let (p, q) = (puntos[i], puntos[i + 1]);
            for s in [-1.0f32, 1.0] {
                for f in 0..3 {
                    let b = p.lerp(q, f as f32 / 3.0);
                    let c = p.lerp(q, (f as f32 + 0.62) / 3.0);
                    let t = (i as f32 + f as f32 / 3.0) / 6.0;
                    let w = 0.72 * (1.0 - t * t) * (0.4 + t).min(1.0) + 0.06;
                    let punta = b + (q - p).norm() * (w * 0.55) + l * (s * w) + v3(0.0, -w * 0.38, 0.0);
                    if s > 0.0 {
                        hojas.triangulo(b, punta, c, k);
                    } else {
                        hojas.triangulo(b, c, punta, k);
                    }
                }
            }
        }
    }
    (tronco, hojas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_arbol_grande_tiene_porte() {
        let a = arbol_grande(0.5);
        assert!((14.0..24.0).contains(&a.alto), "alto {}", a.alto);
        assert!(a.hojas.len() > 5000, "{}", a.hojas.len());
        let ancho = a.hojas.iter().fold(0.0f32, |m, h| m.max(v2(h.p[0], h.p[2]).len()));
        assert!((12.0..21.0).contains(&ancho), "copa {ancho}");
        assert!(a.hojas.iter().all(|h| h.p[1] > 1.8), "hojas a ras de suelo");
        assert!(a.tronco.v.len() < 60_000, "{} vértices", a.tronco.v.len());
        assert!(!a.ramas.is_empty());
    }

    #[test]
    fn los_bombillos_cuelgan_del_arbol() {
        let a = arbol_grande(0.5);
        let o = guirnalda(&a);
        let luces: Vec<V3> = o.m.v.iter().filter(|v| v.m[0] == Mat::Luz as u8).map(|v| v3(v.p[0], v.p[1], v.p[2])).collect();
        println!("{} bombillos, {} hilos", luces.len() / 28, o.hilos.len());
        assert!(luces.len() > 28 * 70);
        // Altos para que nadie tropiece, y debajo de la copa.
        assert!(luces.iter().all(|p| p.y > 1.6 && p.y < 9.5 && p.xz().len() < 11.0));
    }

    #[test]
    fn el_del_redondel_cabe_en_su_jardinera() {
        let a = arbol_redondel(0.5);
        let base = a.tronco.v.iter().filter(|v| v.p[1] < 0.4).fold(0.0f32, |m, v| m.max(v2(v.p[0], v.p[2]).len()));
        assert!((1.5..3.0).contains(&base), "el tronco mide {base} m de radio en el suelo");
        assert!(a.hojas.iter().all(|h| h.p[1] > 3.5), "estorba a los vehículos");
    }

    #[test]
    fn misma_semilla_mismo_arbol() {
        let (a, b) = (arbol_jardin(3, 1.0), arbol_jardin(3, 1.0));
        assert_eq!(a.hojas.len(), b.hojas.len());
        assert_eq!(a.hojas[9].p, b.hojas[9].p);
        assert!(a.alto > 2.5 && a.alto < 7.5, "{}", a.alto);
    }
}
