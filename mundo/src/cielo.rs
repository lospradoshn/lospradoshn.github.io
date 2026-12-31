//! Sol, luna y luz del cielo sobre El Progreso, Yoro, para cualquier fecha y hora.

use crate::mates::*;

pub const LATITUD: f64 = 15.3725;
pub const LONGITUD: f64 = -87.8050;
/// Honduras usa UTC−6 todo el año.
pub const HUSO_MS: f64 = -6.0 * 3_600_000.0;
const DIA_MS: f64 = 86_400_000.0;

#[derive(Clone, Copy, Debug)]
pub struct Astro {
    /// Hacia dónde está (x este, y arriba, z sur).
    pub dir: V3,
    /// Altura sobre el horizonte, en grados.
    pub alto: f32,
    /// Rumbo desde el norte hacia el este, en grados.
    pub rumbo: f32,
}

fn dias_j2000(ms: f64) -> f64 {
    ms / DIA_MS + 2_440_587.5 - 2_451_545.0
}

fn horizontal(d: f64, ra: f64, dec: f64) -> Astro {
    let g = f64::to_radians;
    let gmst = 18.697_374_558 + 24.065_709_824_419_08 * d;
    let h = g((gmst * 15.0 + LONGITUD).rem_euclid(360.0)) - ra;
    let f = g(LATITUD);
    let alto = (f.sin() * dec.sin() + f.cos() * dec.cos() * h.cos()).asin();
    let rumbo = (-h.sin()).atan2(dec.tan() * f.cos() - f.sin() * h.cos()).rem_euclid(std::f64::consts::TAU);
    let (sa, ca) = (rumbo.sin() as f32, rumbo.cos() as f32);
    let (se, ce) = (alto.sin() as f32, alto.cos() as f32);
    Astro { dir: v3(sa * ce, se, -ca * ce), alto: alto.to_degrees() as f32, rumbo: rumbo.to_degrees() as f32 }
}

fn ecuatorial(l: f64, b: f64, d: f64) -> (f64, f64) {
    let e = (23.439 - 4.0e-7 * d).to_radians();
    ((l.sin() * e.cos() - b.tan() * e.sin()).atan2(l.cos()), (b.sin() * e.cos() + b.cos() * e.sin() * l.sin()).asin())
}

fn sol_ecliptica(d: f64) -> f64 {
    let g = (357.528 + 0.985_600_3 * d).to_radians();
    (280.460 + 0.985_647_4 * d + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians()
}

/// Longitud, latitud eclípticas de la luna (radianes), con los términos más grandes.
fn luna_ecliptica(d: f64) -> (f64, f64) {
    let g = f64::to_radians;
    let l = 218.316 + 13.176_396_47 * d;
    let m = g(134.963 + 13.064_992_95 * d);
    let f = g(93.272 + 13.229_350_24 * d);
    let ms = g(357.529 + 0.985_600_28 * d);
    let e = g(297.850 + 12.190_749_12 * d);
    let lon = l + 6.289 * m.sin() + 1.274 * (2.0 * e - m).sin() + 0.658 * (2.0 * e).sin() + 0.214 * (2.0 * m).sin() - 0.186 * ms.sin();
    let lat = 5.128 * f.sin() + 0.281 * (m + f).sin() + 0.278 * (m - f).sin() + 0.173 * (2.0 * e - f).sin();
    (g(lon), g(lat))
}

pub fn sol(ms: f64) -> Astro {
    let d = dias_j2000(ms);
    let (ra, dec) = ecuatorial(sol_ecliptica(d), 0.0, d);
    horizontal(d, ra, dec)
}

pub fn luna(ms: f64) -> Astro {
    let d = dias_j2000(ms);
    let (l, b) = luna_ecliptica(d);
    let (ra, dec) = ecuatorial(l, b, d);
    horizontal(d, ra, dec)
}

/// Fase de la luna de 0 a 1: 0 nueva, 0.25 creciente, 0.5 llena, 0.75 menguante.
pub fn fase_luna(ms: f64) -> f32 {
    let d = dias_j2000(ms);
    let (l, _) = luna_ecliptica(d);
    ((l - sol_ecliptica(d)).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) as f32
}

/// Nombre de la fase, para la página.
pub fn nombre_fase(f: f32) -> &'static str {
    match (f * 8.0).round() as i32 % 8 {
        0 => "luna nueva",
        1 => "luna creciente",
        2 => "cuarto creciente",
        3 => "gibosa creciente",
        4 => "luna llena",
        5 => "gibosa menguante",
        6 => "cuarto menguante",
        _ => "luna menguante",
    }
}

/// Salida y puesta del sol del día local que contiene `ms`. En milisegundos Unix.
pub fn sale_y_se_pone(ms: f64) -> (f64, f64) {
    let inicio = ((ms + HUSO_MS) / DIA_MS).floor() * DIA_MS - HUSO_MS;
    let cruce = |mut a: f64, mut b: f64| {
        let sube = sol(b).alto > sol(a).alto;
        for _ in 0..26 {
            let m = (a + b) * 0.5;
            if (sol(m).alto > -0.833) == sube { b = m } else { a = m }
        }
        (a + b) * 0.5
    };
    let medio = inicio + DIA_MS * 0.5;
    (cruce(inicio, medio), cruce(medio, inicio + DIA_MS))
}

/// Hora local como número (13.5 = 1:30 p. m.).
pub fn hora_local(ms: f64) -> f32 {
    ((ms + HUSO_MS).rem_euclid(DIA_MS) / 3_600_000.0) as f32
}

/// El mismo día, a otra hora local.
pub fn a_la_hora(ms: f64, hora: f32) -> f64 {
    ((ms + HUSO_MS) / DIA_MS).floor() * DIA_MS - HUSO_MS + hora as f64 * 3_600_000.0
}

// ---------------------------------------------------------------- luz

#[derive(Clone, Copy, Debug)]
pub struct Clima {
    /// Cielo cubierto, de 0 a 1.
    pub nubes: f32,
    /// Lluvia, de 0 a 1.
    pub lluvia: f32,
    /// Metros por segundo.
    pub viento: f32,
    /// De dónde viene, en grados desde el norte.
    pub rumbo: f32,
    /// Neblina, de 0 a 1.
    pub niebla: f32,
    /// Suelo mojado, de 0 a 1.
    pub mojado: f32,
}

impl Default for Clima {
    fn default() -> Self {
        Clima { nubes: 0.35, lluvia: 0.0, viento: 2.5, rumbo: 20.0, niebla: 0.0, mojado: 0.0 }
    }
}

impl Clima {
    pub fn mezcla(&self, o: &Clima, t: f32) -> Clima {
        Clima {
            nubes: mezcla(self.nubes, o.nubes, t),
            lluvia: mezcla(self.lluvia, o.lluvia, t),
            viento: mezcla(self.viento, o.viento, t),
            rumbo: mezcla(self.rumbo, o.rumbo, t),
            niebla: mezcla(self.niebla, o.niebla, t),
            mojado: mezcla(self.mojado, o.mojado, t),
        }
    }
}

/// Todo lo que la escena necesita saber de la luz. Colores lineales.
#[derive(Clone, Copy, Debug)]
pub struct Ambiente {
    pub sol: Astro,
    pub luna: Astro,
    pub fase: f32,
    /// La luz que da sombra: el sol de día, la luna de noche.
    pub luz_dir: V3,
    pub luz: V3,
    /// Qué tan marcadas son las sombras.
    pub sombra: f32,
    pub cenit: V3,
    pub horizonte: V3,
    pub horizonte_sol: V3,
    pub cielo: V3,
    pub suelo: V3,
    /// Color del resplandor alrededor del sol.
    pub halo: V3,
    pub niebla: f32,
    /// 0 de día, 1 de noche cerrada. Enciende lámparas y ventanas.
    pub noche: f32,
    pub exposicion: f32,
}

struct Clave {
    alto: f32,
    cenit: [f32; 3],
    horiz: [f32; 3],
    hsol: [f32; 3],
    luz: [f32; 3],
    cielo: [f32; 3],
    suelo: [f32; 3],
}

#[rustfmt::skip]
const CLAVES: [Clave; 9] = [
    Clave { alto: -16.0, cenit: [0.0050, 0.0095, 0.0290], horiz: [0.0200, 0.0320, 0.0660], hsol: [0.0210, 0.0325, 0.0660], luz: [0.0, 0.0, 0.0],    cielo: [0.0470, 0.0680, 0.1260], suelo: [0.0170, 0.0200, 0.0270] },
    Clave { alto:  -9.0, cenit: [0.0090, 0.0190, 0.0620], horiz: [0.0520, 0.0640, 0.1200], hsol: [0.1500, 0.0850, 0.0900], luz: [0.0, 0.0, 0.0],    cielo: [0.0560, 0.0790, 0.1480], suelo: [0.0200, 0.0230, 0.0310] },
    Clave { alto:  -4.0, cenit: [0.0300, 0.0680, 0.2000], horiz: [0.2300, 0.2050, 0.2800], hsol: [0.7800, 0.3100, 0.1700], luz: [0.0, 0.0, 0.0],    cielo: [0.1000, 0.1300, 0.2300], suelo: [0.0320, 0.0320, 0.0380] },
    Clave { alto:   0.0, cenit: [0.0620, 0.1500, 0.3700], horiz: [0.5200, 0.4100, 0.4200], hsol: [1.4500, 0.6200, 0.2500], luz: [0.95, 0.34, 0.11], cielo: [0.1900, 0.2200, 0.3300], suelo: [0.0780, 0.0670, 0.0600] },
    Clave { alto:   5.0, cenit: [0.0850, 0.2150, 0.5000], horiz: [0.6600, 0.5900, 0.5600], hsol: [1.4000, 0.8600, 0.4700], luz: [2.35, 1.22, 0.50], cielo: [0.2500, 0.3000, 0.4200], suelo: [0.1250, 0.1080, 0.0820] },
    Clave { alto:  14.0, cenit: [0.0880, 0.2400, 0.5700], horiz: [0.5700, 0.6500, 0.7300], hsol: [0.9800, 0.8600, 0.6900], luz: [2.90, 2.06, 1.22], cielo: [0.2750, 0.3650, 0.5100], suelo: [0.1700, 0.1550, 0.1080] },
    Clave { alto:  30.0, cenit: [0.0780, 0.2300, 0.5900], horiz: [0.4900, 0.6500, 0.8000], hsol: [0.7300, 0.7800, 0.7900], luz: [3.05, 2.60, 1.98], cielo: [0.2800, 0.3950, 0.5600], suelo: [0.2000, 0.1900, 0.1300] },
    Clave { alto:  55.0, cenit: [0.0680, 0.2100, 0.5800], horiz: [0.4400, 0.6250, 0.8100], hsol: [0.5700, 0.7000, 0.8200], luz: [3.10, 2.82, 2.36], cielo: [0.2850, 0.4050, 0.5800], suelo: [0.2150, 0.2080, 0.1450] },
    Clave { alto:  90.0, cenit: [0.0620, 0.1950, 0.5600], horiz: [0.4200, 0.6100, 0.8100], hsol: [0.5200, 0.6700, 0.8200], luz: [3.10, 2.88, 2.48], cielo: [0.2850, 0.4050, 0.5800], suelo: [0.2200, 0.2150, 0.1500] },
];

fn clave(alto: f32, de: impl Fn(&Clave) -> [f32; 3]) -> V3 {
    let i = CLAVES.iter().rposition(|k| k.alto <= alto).unwrap_or(0).min(CLAVES.len() - 2);
    let (a, b) = (&CLAVES[i], &CLAVES[i + 1]);
    let t = sat((alto - a.alto) / (b.alto - a.alto));
    let (p, q) = (de(a), de(b));
    v3(p[0], p[1], p[2]).lerp(v3(q[0], q[1], q[2]), t)
}

fn gris(c: V3) -> f32 {
    c.dot(v3(0.2126, 0.7152, 0.0722))
}

pub fn ambiente(ms: f64, clima: &Clima) -> Ambiente {
    let (s, l) = (sol(ms), luna(ms));
    let fase = fase_luna(ms);
    let e = s.alto;
    let noche = 1.0 - suave(-6.5, 1.5, e);
    let mut cenit = clave(e, |k| k.cenit);
    let mut horizonte = clave(e, |k| k.horiz);
    let mut horizonte_sol = clave(e, |k| k.hsol);
    let mut luz = clave(e, |k| k.luz) * suave(-2.1, 3.2, e);
    let mut cielo = clave(e, |k| k.cielo);
    let mut suelo = clave(e, |k| k.suelo);

    // Luna: alumbra según su fase y su altura, cuando el sol ya no manda.
    let llena = 1.0 - (fase * 2.0 - 1.0).abs();
    let luz_luna = v3(0.115, 0.155, 0.260) * (0.28 + 1.05 * llena * llena) * suave(-2.0, 14.0, l.alto) * (1.0 - suave(-9.0, -3.0, e));
    let de_luna = e < -2.2;
    let (mut dir, mut sombra) = if de_luna { (l.dir, 0.9) } else { (s.dir, 1.0) };
    if de_luna {
        luz = luz_luna;
        // Sin luna, una luz tenue desde arriba para que la escena se lea.
        if l.alto < 2.0 {
            let t = suave(2.0, -4.0, l.alto);
            dir = l.dir.lerp(v3(0.35, 0.86, 0.36), t).norm();
            luz += v3(0.048, 0.064, 0.108) * t;
        }
        let k = 1.0 + 1.3 * llena * suave(0.0, 25.0, l.alto);
        cielo = cielo * mezcla(1.0, k, noche);
        cenit = cenit * mezcla(1.0, k * 0.8 + 0.2, noche);
    }
    // Una luz rasante haría sombras infinitas.
    dir = v3(dir.x, dir.y.max(0.055), dir.z).norm();

    // Cielo cubierto: menos sol directo, todo más parejo y gris.
    let n = suave(0.35, 1.0, clima.nubes);
    let cub = |c: V3, k: f32, m: f32| {
        let g = gris(c);
        c.lerp(v3(g * 0.93, g * 0.99, g * 1.08) * k, n * m)
    };
    let dia = suave(-4.0, 10.0, e);
    cenit = cub(cenit, mezcla(1.0, 1.55, dia), 0.92);
    horizonte = cub(horizonte, 0.92, 0.85);
    horizonte_sol = cub(horizonte_sol, 0.75, 0.9);
    luz = luz * mezcla(1.0, 0.10, n);
    sombra *= mezcla(1.0, 0.62, n);
    cielo = cub(cielo, mezcla(1.0, 1.42, dia), 0.8);
    suelo = cub(suelo, 1.0, 0.6);
    // Con lluvia fuerte oscurece un poco más.
    let ll = clima.lluvia * dia;
    cenit = cenit * (1.0 - 0.32 * ll);
    horizonte = horizonte * (1.0 - 0.22 * ll);
    cielo = cielo * (1.0 - 0.20 * ll);

    let halo = luz * if de_luna { 0.5 } else { 1.0 };
    let niebla = 0.000_072 * (1.0 + 1.6 * n + 5.0 * clima.lluvia + 26.0 * clima.niebla);
    let exposicion = mezcla(1.16, 1.85, noche) * mezcla(1.0, 1.10, n * dia);
    Ambiente { sol: s, luna: l, fase, luz_dir: dir, luz, sombra, cenit, horizonte, horizonte_sol, cielo, suelo, halo, niebla, noche, exposicion }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Milisegundos Unix de una fecha local de Honduras.
    fn local(a: i64, m: i64, d: i64, h: f64) -> f64 {
        // Días desde 1970 (algoritmo civil de Howard Hinnant).
        let y = if m <= 2 { a - 1 } else { a };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        (era * 146_097 + doe - 719_468) as f64 * DIA_MS + h * 3_600_000.0 - HUSO_MS
    }

    #[test]
    fn sol_del_equinoccio_y_del_solsticio() {
        // Equinoccio: sale casi al este exacto y al mediodía llega a 90 − latitud.
        let (sale, pone) = sale_y_se_pone(local(2026, 3, 20, 12.0));
        assert!((sol(sale).rumbo - 90.0).abs() < 1.2, "{}", sol(sale).rumbo);
        assert!((sol(pone).rumbo - 270.0).abs() < 1.2);
        let medio = (sale + pone) * 0.5;
        assert!((sol(medio).alto - (90.0 - 15.37)).abs() < 0.8, "{}", sol(medio).alto);
        // Solsticio de diciembre: día corto, sol al sur.
        let (s2, p2) = sale_y_se_pone(local(2026, 12, 21, 12.0));
        let horas = (p2 - s2) / 3_600_000.0;
        assert!((11.0..11.5).contains(&horas), "{horas}");
        let m = sol((s2 + p2) * 0.5);
        assert!((m.alto - (90.0 - 15.37 - 23.44)).abs() < 0.8 && (m.rumbo - 180.0).abs() < 3.0);
    }

    #[test]
    fn salida_del_sol_a_una_hora_creible() {
        // El 31 de diciembre en El Progreso amanece poco después de las 6:15 y anochece cerca de las 5:30.
        let (s, p) = sale_y_se_pone(local(2026, 12, 31, 9.0));
        let (hs, hp) = (hora_local(s), hora_local(p));
        assert!((6.15..6.45).contains(&hs), "{hs}");
        assert!((17.35..17.65).contains(&hp), "{hp}");
    }

    #[test]
    fn fases_conocidas_de_la_luna() {
        // Luna llena del 3 de marzo de 2026 (11:38 UTC) y nueva del 12 de agosto de 2026 (17:37 UTC, eclipse).
        let llena = fase_luna(local(2026, 3, 3, 5.63));
        assert!((llena - 0.5).abs() < 0.012, "{llena}");
        let nueva = fase_luna(local(2026, 8, 12, 11.62));
        assert!(nueva.min(1.0 - nueva) < 0.012, "{nueva}");
        assert_eq!(nombre_fase(0.5), "luna llena");
        assert_eq!(nombre_fase(0.98), "luna nueva");
    }

    #[test]
    fn la_luz_cambia_sin_saltos() {
        let c = Clima::default();
        let t0 = local(2026, 12, 31, 0.0);
        let mut antes = ambiente(t0, &c);
        for i in 1..1440 {
            let a = ambiente(t0 + i as f64 * 60_000.0, &c);
            for (x, y) in [(a.luz, antes.luz), (a.cenit, antes.cenit), (a.cielo, antes.cielo), (a.horizonte, antes.horizonte)] {
                // En el trópico el sol sube rápido: hasta 0.11 por minuto es natural; más sería un salto.
                assert!((x - y).len() < 0.14, "minuto {i}: {x:?} {y:?}");
                assert!(x.x >= 0.0 && x.y >= 0.0 && x.z >= 0.0);
            }
            antes = a;
        }
    }

    #[test]
    fn hora_local_y_de_regreso() {
        let t = local(2026, 12, 31, 15.5);
        assert!((hora_local(t) - 15.5).abs() < 1e-3);
        assert!((hora_local(a_la_hora(t, 5.25)) - 5.25).abs() < 1e-3);
        assert!((a_la_hora(t, 15.5) - t).abs() < 1.0);
    }
}
