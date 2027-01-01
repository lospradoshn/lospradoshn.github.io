//! El HTML del sitio. El contenido va en texto plano para que se lea sin la maqueta, sin conexión rápida y por buscadores.

use mundo::rotulo::{self, MARCO};
use std::path::Path;

const SITIO: &str = "https://lospradoshn.com";
const PORTAL: &str = "https://gateguard.lospradoshn.com/";
const CORREO: &str = "lospradoshn@gmail.com";
const MAPA: &str = "https://www.google.com/maps/search/?api=1&query=Residencial+Los+Prados+El+Progreso+Yoro";
const TITULO: &str = "Residencial Los Prados, El Progreso, Yoro";
/// Lo que hace el ojo de la esquina: apaga la página y deja la maqueta sola.
const OJO: &str = "Ver solo la maqueta";
const RESUMEN: &str =
    "Residencial en El Progreso, Yoro, Honduras. Recorra su maqueta en 3D con la hora y el clima de este momento, entre al portal o escriba a la asociación de vecinos.";

/// Huella corta de un archivo, para que el navegador note cuando cambia.
fn huella(b: &[u8]) -> String {
    let h = b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3));
    format!("{:08x}", (h ^ (h >> 32)) as u32)
}

fn logotipo(clase: &str) -> String {
    format!(
        r##"<svg class="{clase}" viewBox="{} {} {} {}" aria-hidden="true" focusable="false"><use href="#logotipo"/></svg>"##,
        MARCO[0],
        -MARCO[3],
        MARCO[2] - MARCO[0],
        MARCO[3] - MARCO[1]
    )
}

struct Tramo {
    id: &'static str,
    lado: &'static str,
    titulo: &'static str,
    cuerpo: String,
}

fn tramos() -> Vec<Tramo> {
    let t = |id, lado, titulo, cuerpo: String| Tramo { id, lado, titulo, cuerpo };
    vec![
        t("arbol", "izq", "El árbol del logo existe", "<p>Está en el parque. Las gradas curvas y la plaza redonda que aparecen en el logo de Los Prados también son reales.</p>".into()),
        t("parque", "der", "El parque", "<p>Un sendero redondo rodea los juegos y llega a los dos kioscos y a la plaza. Hay columpios, bancas y una cancha de césped.</p>".into()),
        t(
            "calles",
            "izq",
            "Desde arriba parece una hoja",
            "<p>Una avenida al centro y calles en diagonal a los lados, como las venas de una hoja. La maqueta sigue el trazado que se ve en los mapas públicos.</p><p class=\"nota\">Las casas, los vehículos y los jardines son inventados. Ninguno muestra una vivienda real.</p>".into(),
        ),
        t(
            "entrada",
            "der",
            "La entrada",
            format!(r#"<p>El ingreso se maneja con GateGuard. Los propietarios entran al portal con su usuario.</p><p class="botones"><a class="boton" href="{PORTAL}">Entrar al portal</a></p><p class="nota">El usuario es solo para propietarios. Si usted lo es y todavía no lo tiene, pídalo a <a href="mailto:{CORREO}?subject=Usuario%20de%20GateGuard">{CORREO}</a>.</p>"#),
        ),
        t(
            "lugar",
            "izq",
            "Dónde queda",
            format!(
                r#"<p>Al sur de El Progreso, sobre la carretera RN-21. Los Prados fue la primera residencial de Distrito Sur.</p><dl class="fechas"><div><dt>Marzo de 2025</dt><dd>La desarrolladora entrega la residencial.</dd></div><div><dt>Julio de 2026</dt><dd>Pasa a manos de la asociación de vecinos.</dd></div></dl><p class="botones"><a class="boton" href="{MAPA}" rel="noopener">Cómo llegar</a></p>"#
            ),
        ),
        t(
            "contacto",
            "izq",
            "Escríbanos",
            format!(
                r#"<p>Atiende la Asociación Comunitaria Residencial Los Prados.</p><p class="correo"><a href="mailto:{CORREO}">{CORREO}</a></p><p class="botones"><a class="boton" href="mailto:{CORREO}">Enviar correo</a><button class="boton hueco" id="copia" type="button" data-correo="{CORREO}">Copiar correo</button></p>"#
            ),
        ),
        t(
            "comunidad",
            "izq",
            "¿Quiere ser parte de la comunidad?",
            format!(
                r#"<p>Casi todos los lotes ya tienen dueño, pero hay vecinos que quieren vender su casa o su lote. Déjenos sus datos y se los compartimos.</p>
<form id="interes" action="mailto:{CORREO}" method="post" enctype="text/plain" data-correo="{CORREO}">
<div class="par"><p class="campo"><label for="i-nombre">Nombre</label><input id="i-nombre" name="Nombre" autocomplete="name" maxlength="80" required></p>
<p class="campo"><label for="i-contacto">Teléfono o correo</label><input id="i-contacto" name="Contacto" maxlength="80" required></p></div>
<div class="par"><fieldset><legend>¿Qué busca?</legend>
<label><input type="radio" name="Busca" value="casa"><span>Casa</span></label><label><input type="radio" name="Busca" value="lote"><span>Lote</span></label><label><input type="radio" name="Busca" value="casa o lote" checked><span>Ambos</span></label>
</fieldset>
<p class="campo"><label for="i-mensaje">Mensaje (opcional)</label><textarea id="i-mensaje" name="Mensaje" rows="1" maxlength="400"></textarea></p></div>
<p class="acepta"><input type="checkbox" id="i-acepta" name="Acepta" value="sí" required><label for="i-acepta">Acepto que compartan estos datos con residentes que quieren vender su casa o su lote.</label></p>
<p class="botones"><button class="boton" type="submit">Enviar por correo</button><button class="boton hueco" id="copia-datos" type="button">Copiar los datos</button></p>
<p class="nota" id="interes-dice" role="status">Se abre su correo con todo escrito; solo falta enviarlo. Si después quiere que los borremos, escríbanos.</p>
</form>"#
            ),
        ),
    ]
}

fn cabeza(titulo: &str, resumen: &str, css: &str, extra: &str) -> String {
    format!(
        r##"<!doctype html>
<html lang="es-HN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{titulo}</title>
<meta name="description" content="{resumen}">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; font-src 'self'; img-src 'self' blob: data:; connect-src 'self' https://api.open-meteo.com; manifest-src 'self'; base-uri 'none'; form-action mailto:">
<meta name="referrer" content="strict-origin-when-cross-origin">
<meta name="theme-color" content="#131a24">
<link rel="icon" href="icono.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="icono-180.png">
<link rel="manifest" href="sitio.webmanifest">
<link rel="preload" href="prados.ttf" as="font" type="font/ttf" crossorigin>
<link rel="stylesheet" href="estilos.css?v={css}">
{extra}</head>
"##
    )
}

fn inicio(css: &str, js: &str) -> String {
    let datos = format!(
        r##"<link rel="canonical" href="{SITIO}/">
<meta property="og:type" content="website">
<meta property="og:locale" content="es_HN">
<meta property="og:url" content="{SITIO}/">
<meta property="og:title" content="{TITULO}">
<meta property="og:description" content="{RESUMEN}">
<meta property="og:image" content="{SITIO}/compartir.jpg">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">{{"@context":"https://schema.org","@type":"GatedResidenceCommunity","name":"Residencial Los Prados","url":"{SITIO}/","email":"{CORREO}","address":{{"@type":"PostalAddress","addressLocality":"El Progreso","addressRegion":"Yoro","addressCountry":"HN"}},"geo":{{"@type":"GeoCoordinates","latitude":15.3711,"longitude":-87.806}}}}</script>
<script type="module" src="arranque.js?v={js}"></script>
"##
    );
    let secciones: String = tramos()
        .iter()
        .map(|t| {
            format!(
                r#"<section class="tramo {}" id="{}" aria-labelledby="t-{}"><div class="losa"><h2 id="t-{}">{}</h2>{}</div></section>"#,
                t.lado, t.id, t.id, t.id, t.titulo, t.cuerpo
            ) + "\n"
        })
        .collect();
    let trazos = rotulo::svg_trazos();
    let (logo, logo_cab) = (logotipo("rotulo"), logotipo("rotulo"));
    cabeza(TITULO, RESUMEN, css, &datos)
        + &format!(
            r##"<body>
<svg width="0" height="0" class="defs" aria-hidden="true"><symbol id="logotipo" overflow="visible"><path transform="scale(1 -1)" fill-rule="evenodd" d="{trazos}"/></symbol></svg>
<a class="salta-al-texto" href="#contenido">Ir al contenido</a>
<canvas id="maqueta" aria-hidden="true"></canvas>
<header id="cabecera">
<a class="marca" href="#inicio" aria-label="Residencial Los Prados, inicio">{logo_cab}</a>
<nav aria-label="Secciones"><a href="#parque">El parque</a><a href="#lugar">Dónde queda</a><a href="#contacto">Contacto</a><a href="#comunidad">Vivir aquí</a></nav>
<a class="boton chico" href="{PORTAL}">Entrar al portal</a>
</header>
<button id="ojo" type="button" aria-label="{OJO}" title="{OJO}" hidden><svg viewBox="0 0 24 24" aria-hidden="true" focusable="false"><g class="parpado"><path d="M2 12c2.6-4.5 6-6.8 10-6.8s7.4 2.3 10 6.8c-2.6 4.5-6 6.8-10 6.8S4.6 16.5 2 12Z"/><circle cx="12" cy="12" r="3.1"/></g><path class="raya" d="m4.6 19.4 14.8-14.8"/></svg><span>Baje para volver</span></button>
<main id="contenido">
<section class="tramo inicio" id="inicio">
<h1 id="titular"><span class="sobre">Residencial</span><span class="visual" aria-hidden="true">{logo}</span><span class="solo-lectura">Los Prados</span></h1>
<div class="losa">
<p class="entrada">Una residencial de El Progreso, Yoro, con la montaña enfrente y un árbol enorme en el parque.</p>
<p class="botones"><a class="boton repite" href="{PORTAL}">Entrar al portal</a><button class="boton hueco" id="pasea" type="button" hidden>Pasear con Praditos</button></p>
<p class="nota" id="ahora" aria-live="off">La maqueta muestra la hora y el clima de este momento en El Progreso.</p>
</div>
</section>
{secciones}</main>
<footer id="pie">
<p>Asociación Comunitaria Residencial Los Prados. El Progreso, Yoro, Honduras.</p>
<p>Este sitio no usa cookies ni guarda datos de quien lo visita. El clima es de <a href="https://open-meteo.com/" rel="noopener">Open-Meteo</a>. La maqueta no tiene fotos ni modelos descargados.</p>
</footer>
<div id="globo" aria-hidden="true"><span id="dice"></span><small class="raton">Haga clic en mí y paseamos.</small><small class="dedo">Tóqueme y paseamos.</small></div>
<aside id="mandos" aria-label="Ajustes de la maqueta" hidden>
<div id="tablero" hidden>
<p class="fila"><label for="hora">Hora</label><output id="hora-dice" for="hora"></output></p>
<input type="range" id="hora" min="0" max="23.9" step="0.1" value="12">
<fieldset><legend>Clima</legend>
<label><input type="radio" name="clima" value="0" checked><span>El de hoy</span></label><label><input type="radio" name="clima" value="1"><span>Claro</span></label><label><input type="radio" name="clima" value="2"><span>Nubes</span></label><label><input type="radio" name="clima" value="3"><span>Lluvia</span></label>
</fieldset>
<p class="fila"><label for="casas">Casas construidas</label><output id="casas-dice" for="casas"></output></p>
<input type="range" id="casas" min="0" max="100" step="1" value="52">
<p class="botones"><button type="button" id="pasea-aqui">Pasear con Praditos desde aquí</button></p>
<p class="botones"><button type="button" id="ahora-mismo">Volver a este momento</button><button type="button" id="sonido" aria-pressed="false">Sonido</button><button type="button" id="postal">Tomar una postal</button></p>
<p class="botones" id="caja-peces" hidden><button type="button" id="peces">¿Y si llueven peces?</button></p>
</div>
<button class="boton chico" id="abre-mandos" type="button" aria-expanded="false" aria-controls="tablero">Hora y clima</button>
</aside>
<div id="hud" hidden>
<div class="losa"><p id="cuenta"></p><p id="pista"><i id="flecha" aria-hidden="true"></i><span id="distancia"></span></p><p class="nota" id="ayuda"></p><button class="boton chico" id="salir" type="button">Terminar el paseo</button></div>
<div id="palanca" aria-hidden="true"><i></i></div>
<button id="brinca" type="button">Saltar</button>
</div>
<div id="aviso" role="status" aria-live="polite"></div>
<dialog id="visor" aria-labelledby="visor-t"><h2 id="visor-t">Su postal</h2><img id="foto" alt="Postal con una vista de la maqueta de Los Prados"><p class="botones"><button class="boton" id="comparte" type="button" hidden>Compartir</button><a class="boton" id="guarda" download="postal-los-prados.jpg">Guardar</a><button class="boton hueco" id="cierra" type="button">Cerrar</button></p></dialog>
<div id="carga"><p id="carga-dice">Preparando la maqueta</p><progress id="avance" max="100" value="0" aria-label="Avance de la carga"></progress></div>
</body>
</html>
"##
        )
}

fn no_existe(css: &str) -> String {
    cabeza("Página no encontrada", "Esta página no existe.", css, "<meta name=\"robots\" content=\"noindex\">\n")
        + r#"<body class="perdida"><main><h1>Por aquí no hay calle</h1><p>La dirección que busca no existe o cambió de lugar.</p><p class="botones"><a class="boton" href="/">Volver al inicio</a></p></main></body></html>
"#
}

/// Ícono: la O dentro de la L, como en el rótulo.
fn icono() -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" fill="#131a24"/><rect y="0" width="64" height="7" fill="#b5683f"/><g transform="translate(94.4 56) scale(.42 -.42)" fill="#fbfaf5" fill-rule="evenodd"><path d="{}{}"/></g></svg>"##,
        rotulo::LETRAS[0],
        rotulo::LETRAS[1]
    )
}

pub fn escribe(raiz: &Path, dist: &Path) -> Result<(), String> {
    let e = |x: std::io::Error| x.to_string();
    let css = std::fs::read_to_string(raiz.join("sitio/estilos.css")).map_err(e)?;
    let lee = |n: &str| std::fs::read(dist.join(n)).map_err(e);
    let (v_js, v_wasm) = (huella(&lee("maqueta.js")?), huella(&lee("maqueta_bg.wasm")?));
    let arranque = format!(
        "// Generado por el taller. Toda la lógica está en Rust (web/src).\nimport init from './maqueta.js?v={v_js}';\ninit({{ module_or_path: new URL('maqueta_bg.wasm?v={v_wasm}', import.meta.url) }})\n  .catch(e => {{ console.error(e); document.body.classList.add('sin-maqueta'); }});\n"
    );
    let v_css = huella(css.as_bytes());
    let escribe = |n: &str, b: &[u8]| std::fs::write(dist.join(n), b).map_err(|x| format!("{n}: {x}"));
    escribe("estilos.css", css.as_bytes())?;
    escribe("arranque.js", arranque.as_bytes())?;
    escribe("index.html", inicio(&v_css, &huella(arranque.as_bytes())).as_bytes())?;
    escribe("404.html", no_existe(&v_css).as_bytes())?;
    escribe("prados.ttf", &mundo::letra::fuente("Prados"))?;
    escribe("icono.svg", icono().as_bytes())?;
    escribe("robots.txt", format!("User-agent: *\nAllow: /\nSitemap: {SITIO}/sitemap.xml\n").as_bytes())?;
    escribe(
        "sitemap.xml",
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>{SITIO}/</loc></url></urlset>\n")
            .as_bytes(),
    )?;
    escribe(
        "sitio.webmanifest",
        r##"{"name":"Residencial Los Prados","short_name":"Los Prados","lang":"es-HN","start_url":"./","display":"standalone","background_color":"#131a24","theme_color":"#131a24","icons":[{"src":"icono.svg","sizes":"any","type":"image/svg+xml"},{"src":"icono-512.png","sizes":"512x512","type":"image/png"}]}"##.as_bytes(),
    )?;
    // Imágenes fijas: la portada mientras carga la maqueta y la de compartir en redes.
    let imagenes = raiz.join("sitio/imagenes");
    if imagenes.is_dir() {
        for f in std::fs::read_dir(imagenes).map_err(e)?.flatten() {
            std::fs::copy(f.path(), dist.join(f.file_name())).map_err(e)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Nada interno debe llegar a la página: ni teléfonos, ni cuentas, ni identidades, ni números de lote, ni seguridad.
    #[test]
    fn guardia_de_privacidad() {
        let html = inicio("x", "x") + &no_existe("x");
        // Los trazos del logotipo son solo números: se quitan antes de revisar.
        let texto: String = html.replace(&rotulo::svg_trazos(), "");
        let digitos = |n: usize, permitidos: &[&str]| {
            let mut actual = String::new();
            for c in texto.chars().chain(std::iter::once(' ')) {
                if c.is_ascii_digit() || (c == '-' && !actual.is_empty()) {
                    actual.push(c);
                    continue;
                }
                let solo: String = actual.chars().filter(char::is_ascii_digit).collect();
                assert!(solo.len() < n || permitidos.contains(&actual.as_str()), "número sospechoso en la página: {actual}");
                actual.clear();
            }
        };
        digitos(7, &[]);
        let bajo = texto.to_lowercase();
        for mala in ["cuenta bancaria", "rtn", "whatsapp", "cámara", "camara", "cerca eléctrica", "guardia", "rondín", "vigilancia", "moros", "bloque ", "lempira", "l. "]
        {
            assert!(!bajo.contains(mala), "la página menciona «{mala}»");
        }
        assert_eq!(texto.matches('@').count(), texto.matches(CORREO).count() + texto.matches("\"@").count(), "hay otro correo en la página");
    }

    #[test]
    fn html_ordenado() {
        let h = inicio("x", "x");
        for t in [
            "section", "div", "p", "a", "button", "svg", "main", "header", "footer", "aside", "dialog", "span", "small", "form", "textarea", "h1", "h2", "fieldset",
            "label",
        ] {
            let abre = h.matches(&format!("<{t} ")).count() + h.matches(&format!("<{t}>")).count();
            assert_eq!(abre, h.matches(&format!("</{t}>")).count(), "<{t}> sin cerrar");
        }
        assert_eq!(h.matches("<h1").count(), 1);
        let mut ids: Vec<&str> = h.split(" id=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "hay id repetidos");
        // Cada enlace interno llega a algo.
        for a in h.split("href=\"#").skip(1).map(|s| s.split('"').next().unwrap()) {
            assert!(ids.contains(&a), "#{a} no existe");
        }
        assert!(!h.contains("style=\""), "el CSP no permite estilos en línea");
        // Una toma de la maqueta por cada sección.
        assert_eq!(h.matches("class=\"tramo").count(), mundo::tomas::TOMAS.len());
        // Cada campo del formulario lleva su etiqueta, y nada se comparte sin aceptarlo.
        for c in ["i-nombre", "i-contacto", "i-mensaje", "i-acepta"] {
            assert!(h.contains(&format!("for=\"{c}\"")), "{c} sin etiqueta");
        }
        assert!(h.contains("name=\"Acepta\" value=\"sí\" required"));
        // El ojo no lleva texto a la vista: necesita su nombre.
        assert!(h.contains(&format!("id=\"ojo\" type=\"button\" aria-label=\"{OJO}\"")));
    }
}
