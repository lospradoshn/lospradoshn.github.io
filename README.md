# Sitio de Residencial Los Prados

Página pública de Residencial Los Prados (El Progreso, Yoro, Honduras), para `lospradoshn.com`. Muestra una maqueta 3D que lleva la hora y el clima de este momento en El Progreso.

Todo está hecho en Rust: la maqueta, la tipografía de los títulos, los sonidos y el programa que arma la página. No hay fotos, modelos ni fuentes descargadas. El sitio completo pesa unos 400 KB comprimido.

**Estado:** borrador en revisión. No se publica hasta que la administración lo indique.

## Verlo en su computadora

Con Rust instalado ([rustup.rs](https://rustup.rs)):

```
rustup target add wasm32-unknown-unknown
cargo run -p taller
```

Abre en <http://localhost:8018>. La primera vez tarda un par de minutos en compilar; con `-- --rapido` los cambios se ven en segundos.

En la PC de la administración, `.\ver.ps1` hace lo mismo con el toolchain correcto.

**Sin instalar Rust:** en GitHub, *Actions → Revisión →* la última corrida *→ Artifacts → sitio*. Descomprima la carpeta y ábrala con cualquier servidor local, por ejemplo `npx serve`. No funciona con doble clic sobre `index.html`, porque el navegador bloquea WebAssembly desde archivos sueltos.

## Qué tiene

- **Recorrido:** al bajar por la página, la cámara vuela de una sección a la siguiente.
- **Hora y clima reales:** el sol y la luna se calculan para El Progreso; el clima es de Open-Meteo. En «Hora y clima» se pueden cambiar.
- **Paseo con Praditos:** se maneja a la ardilla con teclado o con el dedo y se buscan siete semillas.
- **Lluvia de peces**, por la tradición de Yoro. Sale con el clima «Lluvia» o al completar el paseo.
- **Postal:** toma una foto de la vista, la enmarca y la guarda o comparte.
- Funciona sin 3D: si el equipo no puede, queda la portada fija con todos los textos.

Para enseñar una vista exacta sirve la dirección: `/?hora=18.1&clima=1&toma=4`. Clima: 1 claro, 2 nubes, 3 lluvia. Tomas: de 0 (portada) a 6 (contacto).

## Dónde está cada cosa

| Para cambiar | Archivo |
|---|---|
| Textos, enlaces y correo | `taller/src/pagina.rs` |
| Colores y diseño | `sitio/estilos.css` |
| Lo que dice Praditos y las tomas de cámara | `mundo/src/tomas.rs` |
| Calles, parque y árboles grandes | `mundo/src/trazado.rs` |
| Casas, kiosco, juegos, pórtico | `mundo/src/casas.rs`, `mundo/src/parque.rs` |
| Praditos | `mundo/src/praditos.rs` |
| Luz según la hora y el clima | `mundo/src/cielo.rs` |
| Letra de los títulos y logotipo | `mundo/src/letra.rs`, `mundo/src/rotulo.rs` |
| Dibujo en el navegador | `web/src/` |

## Privacidad

La maqueta sigue el trazado que ya muestran los mapas públicos. **Las casas, los vehículos y los jardines son inventados.** No van números de lote, nombres, teléfonos, cuentas, muros, cámaras ni nada de seguridad.

Una prueba (`guardia_de_privacidad`) revisa los textos de la página y detiene la construcción si aparece alguno de esos datos. Si falla, se corrige el texto; no se afloja la prueba.

El sitio no usa cookies ni guarda datos de quien lo visita.

## Pruebas

```
cargo test
```

Revisan, entre otras cosas, que ninguna casa invada la calle, que el sol salga a la hora correcta, que la cámara no atraviese nada y que los vehículos no pasen de 20 km/h.

## Publicar

Solo con la autorización de la administración:

1. Volver público el repositorio (GitHub Pages gratuito lo exige).
2. *Settings → Pages → Source:* GitHub Actions, y en *Custom domain* escribir `lospradoshn.com`.
3. *Actions → Publicar → Run workflow.*
4. En el DNS del dominio, cambiar solo la raíz y `www`. **El registro `gateguard` no se toca.**

---

© Asociación Comunitaria Residencial Los Prados. Todos los derechos reservados.
