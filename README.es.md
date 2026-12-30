<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>Escribe con naturalidad. Mantén el control de tu Markdown.</strong><br>Un editor de escritorio nativo y veloz creado con Rust + GPUI — sin Electron ni WebView integrada, desde notas diarias hasta la publicación.</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Español</strong></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>Descargar</strong></a> · <a href="#highlights">Puntos clave</a> · <a href="#performance">Rendimiento</a> · <a href="#recent-updates">Actualizaciones recientes</a> · <a href="docs/user-guide.md">Guía</a></p>

![Markion en Windows: Markdown renderizado, tareas y tabla entre los archivos y el esquema independiente a la derecha](docs/images/markion-workspace-windows.png)

<p align="center"><sub>Captura real en Windows, compilación de desarrollo v0.6.0 · <a href="docs/images/README.md">Capturas y espacio de ejemplo</a></sub></p>

<a id="highlights"></a>

## Por qué elegir Markion

| ⚡ Velocidad nativa Rust + GPUI | ✍️ Edición visual real y 4 modos fluidos | 📁 Local primero, Markdown puro siempre |
| --- | --- | --- |
| Aplicación nativa acelerada por GPU, sin sobrecarga de Electron ni WebView. Las actualizaciones incrementales locales mantienen ediciones en **0,64 ms P50** en 100 KiB y responden con soltura incluso en **1 MiB**. | Edita directamente sobre Markdown renderizado — tablas, bloques de código, fórmulas LaTeX, diagramas Mermaid, tareas, comandos `/` y menús de bloque — o cambia al instante a Fuente, Vista dividida o Lectura sin perder cursor ni deshacer. | Archivos `.md` locales normales, sin cuentas ni bloqueos. Incluye un **Esquema** derecho independiente y redimensionable junto al **Árbol de archivos**, edición de texto plano, archivos de configuración, JSON/YAML/TOML y código fuente, y una galería integrada de **Ejemplos y plantillas**. |

| 📄 Importación Word, HTML, ODT, EPUB y exportación multiformato integrada | 🎨 Diseñado para concentrarte | 🔒 Extensiones opcionales centradas en la privacidad |
| --- | --- | --- |
| Importa `.docx` localmente conservando estructura, listas, tablas, formato y ecuaciones de Word convertidas a LaTeX, y abre documentos `.html`, `.odt` y `.epub` como borradores Markdown; exporta directamente a **PDF, Word (DOCX), HTML, LaTeX y PNG/JPEG** sin conversores externos, o abre el espacio local **MarkNice** para WeChat. | Temas integrados y personalizados, fuentes y espaciado por superficie en **Preferencias → Apariencia**, modos Enfoque y Máquina de escribir, atajos personalizados y **8 idiomas de interfaz**. | **Copia de seguridad y sincronización con Git** con historial de archivos y recuperación de conflictos, más un **AI Agent** opcional con tu propia clave API o modelos locales (**desactivado por defecto**). |

<a id="install"></a>

## Descarga y empieza a escribir

| Plataforma | Descargas v0.8.3 |
| --- | --- |
| **Windows x64** | [Instalador](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [ZIP portátil](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman (Arch/Omarchy)](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

Si `uname -m` devuelve `aarch64`, descarga un paquete de Linux ARM64.

[Todas las versiones y verificaciones](https://github.com/willmove/markion/releases)

- **Windows:** ejecuta el instalador o extrae el ZIP. Aún no hay firma Authenticode; SmartScreen puede requerir **Más información → Ejecutar de todas formas**.
- **macOS:** abre el DMG de Apple Silicon o Intel según tu Mac, arrastra Markion a Aplicaciones y haz doble clic para abrirlo. Ambos DMG están firmados con Developer ID y notarizados por Apple. [Primer inicio](docs/user-guide.md#install).
- **Linux:** permite ejecutar el AppImage (`chmod +x markion*.AppImage`) y ábrelo, o instala DEB/RPM/pacman. En Arch Linux y Omarchy, ejecuta `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`. Sin FUSE, usa `--appimage-extract-and-run`.

Abre un archivo o carpeta Markdown para empezar, o explora **Ayuda → Ejemplos y plantillas** dentro de la app. Si abres directamente la carpeta de ejemplos en disco, **copia toda la carpeta examples, incluidas las imágenes, antes de editar**. [Primeros pasos y plantillas](assets/examples/README.md).

## Un documento, cuatro formas de trabajar

| Modo | Ideal para |
| --- | --- |
| **Edición visual** · predeterminado | Escribir sobre Markdown renderizado y editar texto, tablas, bloques de código, fórmulas y diagramas directamente. |
| **Código fuente** | Control total y preciso de toda la sintaxis Markdown. |
| **Vista previa dividida** | Fuente y vista previa lado a lado, con desplazamiento sincronizado opcional. |
| **Lectura** | Una vista limpia, sin distracciones ni edición. |

Al cambiar se conservan el cursor, la selección y el historial de deshacer. [Atajos](docs/keyboard-shortcuts.md).

En la edición visual, las marcas de títulos, listas, citas y formato se mantienen ocultas al seleccionar y copiar texto. Activa **Mostrar marcadores de sintaxis al editar** en Preferencias para verlas junto al cursor. Pasa el puntero sobre los iconos del [menú de bloque](docs/verification/visual-writing/images/grip.png) para ver sus nombres.

<p align="center"><img src="docs/images/markion-block-menu-windows.png" width="760" alt="Menú real de bloques de Markion: encabezados, listas, acciones y formato en línea"></p>
<p align="center"><sub>Menú de bloques en edición visual · captura real en Windows, v0.6.0</sub></p>

| Del borrador a la entrega | Incluye |
| --- | --- |
| **Documentación técnica y académica** | Tablas GFM con igualado de columnas y pegado matricial, resaltado de código con plegado y formato opcionales, fórmulas LaTeX, diagramas Mermaid, notas al pie, avisos y esquema navegable. |
| **Recuperar trabajo existente** | Importación DOCX local (conservando estructura, estilo y fórmulas), importación HTML/ODT/EPUB a borradores Markdown y pegado enriquecido desde Word, Google Docs o la web. [Importar Word](docs/word-import.md) |
| **Exportar y publicar** | Markdown, HTML con/sin estilos, LaTeX, DOCX, PDF, PNG/JPEG y espacio MarkNice local para WeChat. [Publicación](docs/marknice-workspace.md) |
| **Imágenes y recursos** | Pegar, arrastrar, organizar/copiar/descargar localmente o subir mediante PicGo y comandos personalizados. [Guía de imágenes](docs/image-handling.md) |
| **A tu gusto** | Temas, fuentes, espaciado y opciones de bloques de código en **Preferencias → Apariencia**; modos enfoque/máquina de escribir y atajos personalizados. |
| **Conexiones opcionales** | Copias y sincronización con Git e historial de archivos; AI Agent con tu clave o modelos locales (**desactivado por defecto**). [Sincronización](docs/git-sync.md) · [IA](docs/ai-agent-guide.md) |

<a id="performance"></a>

## Rendimiento que puedes comprobar

**Mediciones históricas en Windows, compilación release · 2026-11-11.** Intel Core Ultra 5 225U, ~31 GiB de RAM; 100 ediciones locales por tamaño. Compara el **procesamiento del modelo**, sin disposición/paint de la interfaz ni presentación GPU.

| Markdown mixto | Modelo inicial | Edición P50 | Edición P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

En otra prueba con **1080 eventos de teclado del sistema** sobre 1 MiB, el tiempo desde el callback de entrada hasta el paint del cursor fue de **26.63 ms P50 / 33.14 ms P95**. Excluye el transporte del hardware/OS y la presentación GPU. Estas mediciones se hicieron antes de la publicación de v0.7.2. [Método, datos originales y reproducción](docs/performance.md).

## Antes de empezar

- Markdown sigue siendo la fuente original. La sintaxis no compatible o ambigua a nivel de bytes usa edición fuente conservadora. No se admiten celdas GFM combinadas ni recorte de imágenes por píxeles. [Cobertura y límites](docs/visual-editing-quality.md).
- PDF/DOCX integrados no necesitan conversor externo; Pandoc es opcional y vuelve al exportador integrado si falla. La fidelidad varía según el formato. El espacio MarkNice del navegador sigue la apariencia de su versión fijada. Importar Word solo afecta a la sesión y no escribe en Markion; usa **Copy MD** o guarda Markdown explícitamente para recuperarlo. Word y PDF mediante impresión con tema del navegador difieren del exportador nativo. Ese espacio no ofrece importación Markdown/PDF/imágenes ni acciones de ejemplos.
- El título nativo de la ventana muestra el nombre del archivo activo después de la marca Markion. Las instalaciones Windows, los paquetes macOS `.app` instalados, los AppImage Linux y los paquetes Linux DEB/RPM/pacman (mediante `pkexec`) admiten actualizaciones integradas verificadas con Minisign; los demás casos abren una descarga. La verificación de actualización es distinta de la firma de código del sistema.
- **README e interfaz en 8 idiomas**: inglés, chino simplificado/tradicional, japonés, coreano, francés, alemán y español. Elige el idioma en **Preferencias → General**.

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## Actualizaciones recientes

Aspectos destacados de la última versión publicada (**v0.8.3**)

| Destacado | Para tu escritura |
| --- | --- |
| **Menú de lenguaje de código** | Busca y elige el lenguaje de bloques en edición visual (incluidos Texto sin formato y Mermaid), o escribe una etiqueta personalizada; solo cambia la etiqueta de lenguaje. |
| **Código fuente Mermaid** | Etiqueta los bloques como `mmd` o `mermaid-source` para ver código resaltado en lugar del diagrama. Cuatro comillas invertidas externas incluyen las vallas internas al copiar. |
| **Ajuste de código en línea** | El código en línea con guiones mantiene un fondo continuo y espaciado natural en cada línea ajustada, sin relleno interno ni cortes en los guiones. |

[Notas de versión v0.8.3](docs/release-notes/release-notes-v0.8.3.md) · [Todas las versiones](https://github.com/willmove/markion/releases) · [Estado del proyecto y verificaciones](docs/project-status.md)

## Compilar y contribuir

El código fuente de Markion usa GPUI 0.3.0 y `gpui_platform` del proyecto independiente GPUI. [GPUI](https://gpui.rs) · [zed-industries/gpui](https://github.com/zed-industries/gpui)

Instala Rustup y las herramientas de compilación nativas de tu plataforma, y ejecuta los siguientes comandos desde la raíz del repositorio. Rustup usa la versión indicada en `rust-toolchain.toml`. [Configuración de CI](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[Guía / 使用指南](docs/user-guide.md) · [FAQ](docs/faq.md) · [Informar de un error](https://github.com/willmove/markion/issues) · [Proceso de publicación](docs/release-process.md) · [Licencia MIT](LICENSE)
