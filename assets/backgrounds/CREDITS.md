# Créditos de fondos espaciales integrados (`assets/backgrounds/`)

Todos los fondos incluidos fueron optimizados a `1440×810` (16:9 JPEG, `565 KB` en total) para integrarse en Orbit IDE sin descargas externas ni licencias de redistribución conflictivas.

## Fotografías oficiales de la NASA (dominio público)
- **`blue_earth.jpg`** — *Blue Marble 2012* (`GSFC_20171208_Archive_e001386`), NASA Goddard Space Flight Center (respaldo estático sobre campo estelar oscuro 16:9).
- **`earth_equirect.jpg` y `earth_clouds.jpg`** — *Equirectangular Projected Earth* (NASA/GSFC Scientific Visualization Studio `#3615`, `earth_noClouds-0330.jpg` y máscara de nubes extraída de `flat_earth03.jpg`), usados por el shader GLSL para renderizar la Tierra **rotando en 3D** con nubes satelitales independientes.

## Visualizaciones originales 16:9 creadas para Orbit IDE
Para respetar los términos de uso personal/no comercial de los videos MP4 de terceros (y evitar redistribuir personajes con copyright como Silver Surfer de Marvel o archivos de 131 MB en un repositorio público), estos 4 fondos son renders originales equivalentes en estilo y paleta, animados en tiempo real mediante shaders GLSL en Rust (`egui_glow`):
- **`event_horizon.jpg`** — Horizonte de sucesos minimalista en blanco y azul pálido con sutil borde interior rojizo sobre negro OLED.
- **`sunset_meteor.jpg`** — Cielo al atardecer sobre las nubes en tonos dorados y violetas con estrella fugaz.
- **`mono_singularity.jpg`** — Agujero negro colosal en blanco y negro de alto contraste con destello lateral y un astronauta anónimo original para escala.
- **`violet_nebula.jpg`** — Nebulosa violeta/magenta y azul eléctrico con franjas de polvo oscuro y un pequeño planeta con anillos.

> Si quieres usar en tu PC videos `.mp4` descargados personalmente (por ejemplo, de Wallsflow), arrástralos a la ventana de Orbit o selecciónalos en **Ajustes → Aspecto → Imagen / GIF / MP4** (requiere `ffmpeg` instalado).
