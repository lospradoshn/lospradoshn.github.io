# Sitio de Residencial Los Prados

Página pública de Residencial Los Prados (El Progreso, Yoro, Honduras), para `lospradoshn.com`. Muestra una maqueta 3D que lleva la hora y el clima de este momento en El Progreso.

Todo está hecho en Rust: la maqueta, la tipografía de los títulos, los sonidos y el programa que arma la página. No hay fotos, modelos ni fuentes descargadas. El sitio completo pesa unos 500 KB comprimido.

**En vivo** en <https://lospradoshn.com>. Los cambios se publican solo cuando la administración lo indica.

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
- **El ojo de la esquina:** al inicio de la página, apaga los textos y deja la maqueta sola. Al bajar, todo vuelve.
- **Paseo con Praditos:** se maneja a la ardilla con teclado o con el dedo y se buscan siete semillas repartidas en los parques. Empieza al darle clic a Praditos en cualquier parte del recorrido; si va volando, primero baja en su hoja.
- **Lluvia de peces**, por la tradición de Yoro. Sale con el clima «Lluvia» o al completar el paseo.
- **Postal:** toma una foto de la vista, la enmarca y la guarda o comparte.
- **Formulario para quien quiere vivir aquí:** prepara un correo con los datos en el programa de la persona. El sitio no recibe ni guarda nada.
- Funciona sin 3D: si el equipo no puede, queda la portada fija con todos los textos.

Para enseñar una vista exacta sirve la dirección: `/?hora=18.1&clima=1&toma=4`. Clima: 1 claro, 2 nubes, 3 lluvia. Tomas: de 0 (portada) a 7 (comunidad).

## Dónde está cada cosa

| Para cambiar | Archivo |
|---|---|
| Textos, enlaces y correo | `taller/src/pagina.rs` |
| Colores y diseño | `sitio/estilos.css` |
| Lo que dice Praditos y las tomas de cámara | `mundo/src/tomas.rs` |
| Calles, muro, parques, senderos, lotes y árboles grandes | `mundo/src/trazado.rs` |
| Kioscos, juegos, bancas y lo que hay en cada parque | `mundo/src/parque.rs` |
| Pórtico, caseta, portones, trancas y jardineras | `mundo/src/portico.rs` |
| Muro con su cerca, salida secundaria, muritos, malla, cadenas y cables | `mundo/src/lindero.rs` |
| Letreros (visitas, alto, 20 km/h) | `mundo/src/letreros.rs` |
| Texto del aviso «Antes de construir» de la primera jardinera | `web/src/aviso.rs` |
| Árboles, hojas secas y bombillos del árbol grande | `mundo/src/arboles.rs` |
| Casas | `mundo/src/casas.rs` |
| Por dónde van los vehículos y el paseo | `mundo/src/vida.rs` |
| Praditos | `mundo/src/praditos.rs`, y su pelo en `web/src/shaders/pelo.vert` y `pelo.frag` |
| La pelota de la cancha | `mundo/src/pelota.rs` |
| Luz según la hora y el clima | `mundo/src/cielo.rs` |
| Letra de los títulos y logotipo | `mundo/src/letra.rs`, `mundo/src/rotulo.rs` |
| Dibujo en el navegador | `web/src/` |

## Privacidad

Las calles, el muro y los parques siguen lo que ya muestran los mapas públicos, con un par de metros de error. Las áreas comunes se modelaron como son. **Las casas, los vehículos y los jardines son inventados.** No van números de lote, letras de bloque, nombres, teléfonos, cuentas, cámaras ni horarios de vigilancia.

El muro se dibuja parejo en todo el contorno, con sus dos puertas: el pórtico y la salida secundaria. La maqueta es para conocer el lugar, no un plano de seguridad.

Una prueba (`guardia_de_privacidad`) revisa los textos de la página y detiene la construcción si aparece alguno de esos datos. Si falla, se corrige el texto; no se afloja la prueba.

El sitio no usa cookies ni guarda datos de quien lo visita.

## Pruebas

```
cargo test
```

Revisan, entre otras cosas, que ninguna casa invada la calle, toque el muro ni pase de dos plantas, que ningún juego atraviese un murito y los columpios tengan espacio para mecerse, que haya lotes contra el muro por los cuatro lados, que cada calle se una a la otra en una sola línea, que las rampas sigan el bordillo, que los senderos midan lo mismo de punta a punta y nada los estorbe, que la cadena encierre todo el parqueo del parque principal, que los vehículos pasen por su carril (y no por la caseta) a menos de 20 km/h y con la tranca arriba, que la cola de Praditos no le atraviese la cabeza, que la pelota no se salga del muro y que el sol salga a la hora correcta.

Hay tres cuentas que se repiten en Rust y en los sombreadores, y deben cambiarse juntas: la altura del suelo (`trazado::altura` y `cesped.glsl`), la distancia a la orilla de la calle (`trazado::Orilla` y `mapa.frag`) y la distancia a los senderos (`trazado::dist_sendero` y `plano.glsl`).

## Publicar

El sitio vive en GitHub Pages. Subir un cambio a `main` solo lo prueba; no lo publica. Para que salga en vivo, con la autorización de la administración: *Actions → Publicar → Run workflow*. Tarda unos tres minutos.

El dominio se administra en Squarespace: la raíz lleva las cuatro direcciones de GitHub Pages (de 185.199.108.153 a 185.199.111.153) y `www` apunta a `lospradoshn.github.io`. **El registro `gateguard` y los demás no se tocan.**

---

© Asociación Comunitaria Residencial Los Prados. Todos los derechos reservados.
