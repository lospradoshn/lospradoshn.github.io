//! Sonido de ambiente sintetizado: viento, lluvia, grillos y pájaros. Sin archivos de audio.

use mundo::cielo::Clima;
use mundo::mates::*;
use wasm_bindgen::prelude::*;
use web_sys::{AudioBuffer, AudioContext, BiquadFilterType, GainNode};

const HZ: f32 = 22_050.0;

pub struct Sonido {
    ctx: AudioContext,
    salida: GainNode,
    viento: GainNode,
    lluvia: GainNode,
    grillos: GainNode,
    cantos: Vec<AudioBuffer>,
    proximo: f32,
    az: Azar,
    pub activo: bool,
}

/// Curva de volumen de una nota: entra y sale suave.
fn campana(t: f32) -> f32 {
    (sat(t) * PI).sin().max(0.0).powi(2)
}

/// Una nota que se desliza de una frecuencia a otra, con vibrato.
fn nota(v: &mut [f32], ini: f32, dur: f32, f0: f32, f1: f32, vib: (f32, f32), vol: f32) {
    let (i0, n) = ((ini * HZ) as usize, (dur * HZ) as usize);
    let mut fase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let f = mezcla(f0, f1, t) * (1.0 + vib.1 * (t * dur * vib.0 * TAU).sin());
        fase += f / HZ;
        if let Some(s) = v.get_mut(i0 + i) {
            *s += ((fase * TAU).sin() + 0.22 * (fase * 2.0 * TAU).sin()) * campana(t) * vol;
        }
    }
}

fn cantos() -> Vec<Vec<f32>> {
    let nuevo = |s: f32| vec![0.0f32; (s * HZ) as usize];
    // Zanate: silbido que sube, muy de parque.
    let mut a = nuevo(1.1);
    nota(&mut a, 0.0, 0.22, 2500.0, 2100.0, (0.0, 0.0), 0.5);
    nota(&mut a, 0.28, 0.75, 1500.0, 3900.0, (24.0, 0.015), 0.8);
    // Pecho amarillo: tres notas.
    let mut b = nuevo(1.0);
    nota(&mut b, 0.0, 0.18, 2900.0, 2500.0, (40.0, 0.03), 0.7);
    nota(&mut b, 0.26, 0.16, 3300.0, 2700.0, (40.0, 0.03), 0.8);
    nota(&mut b, 0.50, 0.34, 3000.0, 2100.0, (34.0, 0.05), 0.8);
    // Paloma: arrullo grave.
    let mut c = nuevo(1.9);
    for (i, d) in [(0.0, 0.34), (0.48, 0.62), (1.22, 0.42)] {
        nota(&mut c, i, d, 470.0, 430.0, (9.0, 0.012), 0.75);
    }
    // Gorjeo rápido.
    let mut e = nuevo(0.9);
    for k in 0..9 {
        let f = 4200.0 + 700.0 * ((k * 7 % 5) as f32 - 2.0);
        nota(&mut e, k as f32 * 0.085, 0.06, f, f * 1.18, (0.0, 0.0), 0.5);
    }
    vec![a, b, c, e]
}

impl Sonido {
    pub fn new() -> Result<Sonido, JsValue> {
        let ctx = AudioContext::new()?;
        let salida = ctx.create_gain()?;
        salida.gain().set_value(0.0);
        salida.connect_with_audio_node(&ctx.destination())?;
        let bufer = |v: &[f32]| -> Result<AudioBuffer, JsValue> {
            let b = ctx.create_buffer(1, v.len() as u32, HZ)?;
            b.copy_to_channel(v, 0)?;
            Ok(b)
        };
        let mut az = Azar::new(12);
        // Ruido café, y su final se funde con el principio para que no se note la vuelta.
        let n = (HZ * 5.0) as usize;
        let m = (HZ * 0.5) as usize;
        let mut x = 0.0f32;
        let crudo: Vec<f32> = (0..n + m)
            .map(|_| {
                x = x * 0.985 + az.en(-1.0, 1.0) * 0.12;
                x
            })
            .collect();
        let cafe: Vec<f32> = (0..n)
            .map(|i| {
                if i < m {
                    let t = i as f32 / m as f32;
                    crudo[i] * t.sqrt() + crudo[n + i] * (1.0 - t).sqrt()
                } else {
                    crudo[i]
                }
            })
            .collect();
        let blanco: Vec<f32> = (0..n).map(|_| az.en(-0.6, 0.6)).collect();
        // Grillos: pulsos cortos en grupos de tres, dos insectos con distinto ritmo.
        let mut g = vec![0.0f32; (HZ * 6.0) as usize];
        for (f, cada, vol, corre) in [(4150.0, 0.40, 0.5, 0.0), (3700.0, 0.50, 0.30, 0.17), (4620.0, 0.75, 0.22, 0.31)] {
            let mut t = corre;
            while t < 5.8 {
                for k in 0..3 {
                    nota(&mut g, t + k as f32 * 0.034, 0.022, f, f * 1.01, (0.0, 0.0), vol);
                }
                t += cada;
            }
        }
        let cinta = |v: &[f32], filtro: (BiquadFilterType, f32, f32)| -> Result<GainNode, JsValue> {
            let f = ctx.create_buffer_source()?;
            f.set_buffer(Some(&bufer(v)?));
            f.set_loop(true);
            let q = ctx.create_biquad_filter()?;
            q.set_type(filtro.0);
            q.frequency().set_value(filtro.1);
            q.q().set_value(filtro.2);
            let gan = ctx.create_gain()?;
            gan.gain().set_value(0.0);
            f.connect_with_audio_node(&q)?.connect_with_audio_node(&gan)?.connect_with_audio_node(&salida)?;
            f.start()?;
            Ok(gan)
        };
        let viento = cinta(&cafe, (BiquadFilterType::Lowpass, 520.0, 0.4))?;
        let lluvia = cinta(&blanco, (BiquadFilterType::Highpass, 1500.0, 0.3))?;
        let grillos = cinta(&g, (BiquadFilterType::Lowpass, 7000.0, 0.3))?;
        let cantos = cantos().iter().map(|v| bufer(v)).collect::<Result<_, _>>()?;
        Ok(Sonido { ctx, salida, viento, lluvia, grillos, cantos, proximo: 1.0, az, activo: false })
    }

    pub fn enciende(&mut self, si: bool) {
        self.activo = si;
        let _ = self.ctx.resume();
        let _ = self.salida.gain().set_target_at_time(if si { 0.85 } else { 0.0 }, self.ctx.current_time(), 0.35);
    }

    /// Ajusta el ambiente a la hora y al clima.
    pub fn cuadro(&mut self, dt: f32, noche: f32, c: &Clima, t: f32) {
        if !self.activo {
            return;
        }
        let ahora = self.ctx.current_time();
        let racha = 0.75 + 0.25 * (t * 0.31).sin() * (t * 0.13 + 1.0).cos();
        for (g, v) in
            [(&self.viento, (0.05 + c.viento * 0.055).min(0.5) * racha), (&self.lluvia, c.lluvia * 0.13), (&self.grillos, noche * noche * 0.050 * (1.0 - c.lluvia * 0.9))]
        {
            let _ = g.gain().set_target_at_time(v, ahora, 0.5);
        }
        self.proximo -= dt;
        if self.proximo < 0.0 {
            self.proximo = self.az.en(1.6, 6.5);
            if noche < 0.35 && c.lluvia < 0.3 {
                let _ = self.canta();
            }
        }
    }

    fn canta(&mut self) -> Result<(), JsValue> {
        let i = self.az.n(self.cantos.len());
        let f = self.ctx.create_buffer_source()?;
        f.set_buffer(Some(&self.cantos[i]));
        f.playback_rate().set_value(self.az.en(0.92, 1.08));
        let p = self.ctx.create_stereo_panner()?;
        p.pan().set_value(self.az.en(-0.9, 0.9));
        let g = self.ctx.create_gain()?;
        g.gain().set_value(self.az.en(0.018, 0.060));
        f.connect_with_audio_node(&p)?.connect_with_audio_node(&g)?.connect_with_audio_node(&self.salida)?;
        f.start()
    }

    /// Dos notas al encontrar una semilla.
    pub fn premio(&self) {
        if !self.activo {
            return;
        }
        let mut v = vec![0.0f32; (HZ * 0.7) as usize];
        for (i, f) in [(0.0, 784.0), (0.11, 988.0), (0.22, 1318.0)] {
            nota(&mut v, i, 0.38, f, f, (0.0, 0.0), 0.35);
        }
        let _ = self.toca(&v, 0.22);
    }

    /// Suena una vez lo que se acaba de sintetizar.
    fn toca(&self, v: &[f32], vol: f32) -> Result<(), JsValue> {
        let b = self.ctx.create_buffer(1, v.len() as u32, HZ)?;
        b.copy_to_channel(v, 0)?;
        let f = self.ctx.create_buffer_source()?;
        f.set_buffer(Some(&b));
        let g = self.ctx.create_gain()?;
        g.gain().set_value(vol);
        f.connect_with_audio_node(&g)?.connect_with_audio_node(&self.salida)?;
        f.start()
    }

    /// Golpe seco y grave, más fuerte mientras más rápido sale.
    pub fn patada(&self, fuerza: f32) {
        if self.activo {
            let mut v = vec![0.0f32; (HZ * 0.14) as usize];
            nota(&mut v, 0.0, 0.11, 210.0, 75.0, (0.0, 0.0), 0.9);
            nota(&mut v, 0.0, 0.03, 900.0, 300.0, (0.0, 0.0), 0.25);
            let _ = self.toca(&v, (0.05 + fuerza * 0.016).min(0.30));
        }
    }

    /// El tubo de la portería.
    pub fn poste(&self) {
        if self.activo {
            let mut v = vec![0.0f32; (HZ * 0.6) as usize];
            for (f, d, k) in [(620.0, 0.5, 0.5), (1490.0, 0.32, 0.3), (2710.0, 0.18, 0.2)] {
                nota(&mut v, 0.0, d, f, f, (0.0, 0.0), k);
            }
            let _ = self.toca(&v, 0.12);
        }
    }

    /// La gente grita el gol y suena una fanfarria corta.
    pub fn gol(&self) {
        if !self.activo {
            return;
        }
        let mut az = Azar::new(7);
        let n = (HZ * 3.0) as usize;
        // Ruido que pasa por dos resonancias, como una «o» gritada por muchos.
        let mut v = vec![0.0f32; n];
        for (f, q, k) in [(480.0f32, 0.994f32, 0.030f32), (860.0, 0.992, 0.018), (2500.0, 0.97, 0.010)] {
            let (a, b) = (2.0 * q * (TAU * f / HZ).cos(), -q * q);
            let (mut y1, mut y2) = (0.0f32, 0.0f32);
            for (i, s) in v.iter_mut().enumerate() {
                let t = i as f32 / HZ;
                let y = az.en(-1.0, 1.0) + a * y1 + b * y2;
                (y2, y1) = (y1, y);
                *s += y * k * suave(0.0, 0.25, t) * suave(3.0, 1.1, t) * (0.85 + 0.15 * (t * 21.0).sin());
            }
        }
        for (i, d, f) in [(0.10, 0.20, 523.0), (0.27, 0.20, 659.0), (0.44, 0.20, 784.0), (0.61, 0.75, 1047.0)] {
            nota(&mut v, i, d, f, f, (6.0, 0.004), 0.45);
        }
        let _ = self.toca(&v, 0.20);
    }
}
