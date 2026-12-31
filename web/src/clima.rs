//! El clima de este momento en El Progreso, de Open-Meteo (gratis, sin clave y sin datos de quien visita).

use crate::dom::*;
use js_sys::Reflect;
use mundo::cielo::Clima;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

const DIRECCION: &str = "https://api.open-meteo.com/v1/forecast?latitude=15.37&longitude=-87.81&current=temperature_2m,precipitation,weather_code,cloud_cover,wind_speed_10m,wind_direction_10m&wind_speed_unit=ms&timezone=America%2FTegucigalpa";

#[derive(Clone)]
pub struct Dato {
    pub clima: Clima,
    pub grados: f32,
    pub dice: &'static str,
}

/// Interpreta el código del tiempo de la OMM.
fn describe(codigo: i32) -> &'static str {
    match codigo {
        0 => "despejado",
        1 => "casi despejado",
        2 => "parcialmente nublado",
        3 => "nublado",
        45 | 48 => "con neblina",
        51..=57 => "con llovizna",
        61..=67 => "con lluvia",
        80..=82 => "con aguaceros",
        95..=99 => "con tormenta",
        _ => "nublado",
    }
}

pub async fn trae() -> Result<Dato, JsValue> {
    let r: web_sys::Response = JsFuture::from(ventana().fetch_with_str(DIRECCION)).await?.dyn_into()?;
    if !r.ok() {
        return Err("el servicio del clima no respondió".into());
    }
    let j = JsFuture::from(r.json()?).await?;
    let c = Reflect::get(&j, &"current".into())?;
    let n = |k: &str| Reflect::get(&c, &k.into()).ok().and_then(|v| v.as_f64()).map(|v| v as f32).ok_or_else(|| JsValue::from(format!("falta {k}")));
    let (codigo, mm) = (n("weather_code")? as i32, n("precipitation")?);
    let llueve = matches!(codigo, 51..=67 | 80..=82 | 95..=99);
    let fuerza = match codigo {
        51..=57 => 0.22,
        61 | 80 => 0.40,
        63 | 81 => 0.65,
        65 | 82 | 95..=99 => 1.0,
        _ => 0.4,
    };
    let lluvia = if llueve { (mm / 4.0f32).clamp(fuerza * 0.7, 1.0) } else { 0.0 };
    let nubes = (0.10 + 0.90 * n("cloud_cover")? / 100.0).clamp(0.10, 1.0);
    Ok(Dato {
        clima: Clima {
            nubes: if llueve { nubes.max(0.80) } else { nubes },
            lluvia,
            viento: n("wind_speed_10m")?.clamp(0.6, 14.0),
            rumbo: n("wind_direction_10m")?,
            niebla: if matches!(codigo, 45 | 48) { 0.7 } else { 0.0 },
            mojado: if llueve {
                1.0
            } else if mm > 0.05 {
                0.5
            } else {
                0.0
            },
        },
        grados: n("temperature_2m")?,
        dice: describe(codigo),
    })
}
