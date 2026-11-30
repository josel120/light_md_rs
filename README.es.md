# light_md_rs

[English](README.md) | **Español**

Un editor de Markdown ligero con vista previa en vivo, escrito en Rust. Es un port de
[light_md](https://github.com/josel120/light_md) (C++ / Qt 6) a Rust con
[egui](https://github.com/emilk/egui): un solo binario nativo y pequeño, sin instalar Qt.

Escribe a la izquierda y mira el resultado con formato a la derecha. Da formato con los botones
de arriba, sin saber Markdown. ¿Prefieres algo más limpio? Oculta los botones con
**Ctrl+Shift+B** o usa **Opciones** (cada acción tiene su atajo).

> **Estado: temprano (0.1).** El editor principal funciona; algunas funciones de la versión Qt
> siguen en el [roadmap](ROADMAP.md). Las contribuciones son muy bienvenidas.

## Qué hace

- **Dos paneles**: escritura a la izquierda, vista previa instantánea a la derecha (tablas,
  listas de tareas, imágenes, bloques de código).
- **Botones de formato en palabras de todos los días**: Título grande, Subtítulo, Negrita,
  Cursiva, Enlace, listas, lista de tareas, cita, tabla, bloque de código, imagen. Cada uno con
  su atajo.
- **Resaltado de sintaxis** en el panel de escritura: títulos más grandes, énfasis, enlaces y
  código destacados, citas atenuadas; los símbolos de Markdown siguen visibles en un color suave.
- **Pestañas**: varios documentos abiertos a la vez, cada uno con su propio historial de
  deshacer. Vuelven la próxima vez que abres la app, con el cursor donde lo dejaste.
- Panel de **esquema**: todos los títulos y subtítulos, anidados. Haz clic en uno para saltar a
  él; marca la sección en la que estás. **Ctrl+Shift+O** lo oculta.
- Modo **lectura** (**Ctrl+R** / **Ctrl+E**) y modo **sin distracciones** (**F11**: pantalla
  completa, solo tu texto en una columna centrada).
- **Buscar y reemplazar** (Ctrl+F, Ctrl+H, F3 / Shift+F3, distinguir mayúsculas, reemplazar todo).
- Abre y guarda archivos `.md`, también **arrastrándolos a la ventana** o con "Abrir con"
  (la ruta del archivo como argumento). Guardar es seguro: el original se conserva si algo falla.
- Menú de **documentos recientes**.
- **Exportar a HTML**: una página autocontenida, con las imágenes junto al documento incrustadas.
- **Nunca pierdas tu trabajo**: unos segundos después de cada cambio se guarda una copia de
  recuperación. Si la app o el equipo se cuelgan, light_md ofrece recuperar tus cambios.
- **Temas**: Sistema, Claro y Oscuro. **Texto más grande o más pequeño** con Ctrl+Más /
  Ctrl+Menos / Ctrl+0 o Ctrl + rueda del ratón. Ambos se recuerdan.
- Interfaz en **inglés y español**; sigue el idioma del sistema y se cambia en
  **Opciones → Idioma**.
- Desplazamiento sincronizado entre paneles, contador de palabras y línea, aviso de cambios sin
  guardar (también al cerrar la ventana).

## Descargar

Los binarios para Windows, macOS y Linux se adjuntan a cada
[release](https://github.com/josel120/light_md_rs/releases). Cada push también los genera como
artefactos del [workflow de CI](https://github.com/josel120/light_md_rs/actions).

## Compilar desde el código

Necesitas [Rust](https://rustup.rs/) 1.80 o superior.

```bash
git clone https://github.com/josel120/light_md_rs
cd light_md_rs
cargo run --release
```

El binario queda en `target/release/light_md` (`light_md.exe` en Windows). Para abrir un archivo
directamente: `light_md notas.md`.

En Linux puede que necesites algunas librerías del sistema (Debian / Ubuntu):

```bash
sudo apt-get install libxkbcommon-dev libgl1-mesa-dev libwayland-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

En Arch / Omarchy: `sudo pacman -S --needed base-devel libxkbcommon wayland mesa`.

## Atajos de teclado

Están todos en **Opciones → Ayuda** (F1) y en la tabla del [README en inglés](README.md#keyboard-shortcuts).
En macOS usa **Cmd** en lugar de Ctrl.

## Tests

```bash
cargo test
```

## Contribuir

Issues y pull requests son bienvenidos, en español o en inglés. Mira
[CONTRIBUTING.md](CONTRIBUTING.md) y elige algo del [roadmap](ROADMAP.md). Un idioma nuevo para
la interfaz es una buena primera contribución: agrega un `Tr` en `src/i18n.rs` y el compilador te
dice qué textos faltan.

## Licencia

MIT. Ver [LICENSE](LICENSE).
