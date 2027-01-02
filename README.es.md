<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>Cliente de escritorio multiplataforma en un solo binario para gestión de bases de datos · Rust + egui/eframe · Sin WebView</b><br />
  Interfaz y flujos inspirados en Navicat Premium 18 — multimotor, 6 temas de alto contraste y todas las funciones locales gratis y abiertas.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.89%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Aspectos clave</b></a> ·
    <a href="#preview"><b>Vista previa</b></a> ·
    <a href="#architecture"><b>Arquitectura</b></a> ·
    <a href="#quick-start"><b>Inicio rápido</b></a> ·
    <a href="#features"><b>Funciones y alcance</b></a> ·
    <a href="#config"><b>Seguridad y config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Comentarios</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 Descargar última versión</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Abrir Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manual de usuario</a> ·
    <a href="CHANGELOG.md">📜 Registro de cambios</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Tabla de contenidos</kbd></summary>
  <ul>
  <li><a href="#highlights">Aspectos clave</a></li>
  <li><a href="#preview">Vista previa</a></li>
  <li><a href="#architecture">Arquitectura</a></li>
  <li><a href="#quick-start">Inicio rápido</a></li>
  <li><a href="#features">Funciones y alcance</a></li>
  <li><a href="#config">Seguridad y config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Comentarios</a></li>
  <li><a href="#contributors-trends">Colaboradores y tendencias</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Todas las funciones gratis y abiertas**  
> Este proyecto es una implementación independiente sin conexiones a la nube, inicio de sesión, suscripciones, pruebas ni telemetría. **Todas las funciones locales de gestión de bases de datos están disponibles para cualquiera sin condiciones.**

---

<a id="highlights"></a>

## ✨ Aspectos clave

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 Un solo binario · Sin WebView</h3>
      <p>Construido en Rust puro + <code>egui/eframe</code>, ejecutable directamente sin dependencias de runtime. Incluye la fuente <code>NotoSansSC-Regular.ttf</code> integrada para evitar glifos faltantes; fluido incluso en pantallas pequeñas (1024×600) y equipos modestos.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ Multimotor y flujo de trabajo completo</h3>
      <p>SQLite completamente real (bundled) y protocolo de red real de PostgreSQL; incluye edición en línea paginada, árbol de planes Explain, diagramas ER, constructor visual de consultas, sincronización de modelos, bomba de datos e informes.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 temas de alto contraste</h3>
      <p>Temas integrados Claro / Oscuro / Medianoche / Bosque / Arena / Grafito. En todos ellos, el texto principal, títulos en negrita, encabezados de tabla y botones ajustan su color por contraste y se persisten.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Seguridad de credenciales y anti-inyección</h3>
      <p>Cifra las contraseñas de conexión con <b>DPAPI</b> en Windows y aísla permisos con <code>0700</code>/<code>0600</code> en macOS/Linux; escritura atómica de configuración; neutralización de fórmulas CSV y escape XSS en HTML.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Vista previa de la interfaz

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="Pantalla de bienvenida de navicat-rs" />
      <br /><sub><b>Bienvenida y espacio de trabajo</b> · Pestañas múltiples / árbol con zoom / grupos plegables</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="6 temas de alto contraste de navicat-rs" />
      <br /><sub><b>6 temas de alto contraste</b> · Claro / Oscuro / Medianoche / Bosque / Arena / Grafito</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Arquitectura

**Arquitectura DDD de 4 capas y Cargo Workspace paralelo de 7 crates**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · Raíz de composición / ventana / HostServices)"]
    UIW["navicat-ui-workspace (Árbol de objetos / cuadrícula / SQL / diseñador / ER)"]
    UIT["navicat-ui-tools (Transferencia / gobernanza / analítica / operaciones e IA)"]
    KIT["navicat-ui-kit (6 temas / fuente integrada / widgets comunes)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (JSON atómico / DPAPI / utilidades de archivos)"]
    DOM["navicat-domain (Modelos / trait DbEngine / utilidades SQL / WorkspaceState)"]

    APP --> UIW
    APP --> UIT
    APP --> KIT
    APP --> DB
    APP --> STO
    UIW --> KIT
    UIT --> KIT
    UIW --> DOM
    UIT --> DOM
    KIT --> DOM
    DB --> DOM
    STO --> DOM
```

### Resumen del stack tecnológico

| Capa / Categoría | Tecnología / Notas |
|---|---|
| Framework GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, sin WebView) |
| Fuentes y recursos | `assets/NotoSansSC-Regular.ttf` integrada (sin glifos faltantes entre plataformas) |
| Controladores de BD | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (protocolo PostgreSQL en Rust puro) |
| Protección de credenciales | `winapi 0.3` (Windows DPAPI); macOS / Linux directorio `0700` / archivo `0600` |
| Serialización y datos | `serde` / `serde_json` / `csv` / `base64` |
| Imagen de contenedor | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, incluye `--selftest`) |
| Compilación release | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 Ver beneficios de dividir en 7 crates y estructura de directorios</b></summary>

| Capa / Crate | Dependencias pesadas aisladas o límite de desacoplamiento | Beneficio directo |
|---|---|---|
| `crates/navicat-domain` | Modelos de datos, trait `DbEngine`, utilidades SQL/archivo, `WorkspaceState`, `UiDrawCtx` | Rompe el ciclo `NavicatApp <-> ui`; genera `.rmeta` rápidamente |
| `crates/navicat-ui-kit` | 6 temas, widgets comunes, fuente de varios MB integrada con `include_bytes!` | Congela el bloque de fuente para no reempaquetarlo en cambios diarios |
| `crates/navicat-infra-db` | `rusqlite` (compilación C bundled), `postgres` en Rust puro, `run_selftest()` headless | Aísla el costo de compilación C; permite `cargo test -p navicat-infra-db` sin GUI |
| `crates/navicat-infra-storage` | Config JSON atómica, utilidades CSV/archivo, `cfg(windows)` `winapi` DPAPI | Evita la carga de dependencias de Windows en CI de Linux/macOS |
| `crates/navicat-ui-workspace` | Árbol de objetos, cuadrícula, editor SQL, diseñador de tablas, ER, constructor de consultas | `egui` puro, desacoplado de drivers y herramientas |
| `crates/navicat-ui-tools` | Dividido en 4 submódulos: transferencia, gobernanza, analítica, operaciones/IA | Elimina el cuello de botella del antiguo archivo de 179 KB; compilación en paralelo |
| `crates/navicat-app` | Raíz de composición ligera, entrada `--selftest`, shell `eframe::App` | Mantiene `Dockerfile` y CI compatibles sin cambios |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Capa de dominio: model / engine / sql / fs / state
│   ├── navicat-ui-kit/         Base UI: theme / fonts / widgets
│   ├── navicat-infra-db/       Bases de datos: SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  Almacenamiento: store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   UI del espacio de trabajo: árbol / tabla / SQL / diseñador / ER / constructor
│   ├── navicat-ui-tools/       UI de herramientas: analítica / transferencia / gobernanza / operaciones e IA
│   └── navicat-app/            Punto de entrada (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf y capturas de vista previa
├── docs/                       Manual, análisis, matriz de funciones, mapa de arquitectura, QA y notas
├── .github/workflows/          Flujo unificado de publicación (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 Plataformas compatibles

| Plataforma | Estado | Notas |
|---|---|---|
| Windows x64 | ✅ Compilado y verificado | Se recomienda MSVC; Releases ofrece binario precompilado y zip |
| macOS (Intel / Apple Silicon) | ✅ Compilado en CI (universal) | Binario universal generado por `release.yml` (firma ad-hoc) |
| Linux (X11 / Wayland) | ✅ Compilado en CI | Archivo x64 generado en `ubuntu-22.04` por `release.yml` (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 Inicio rápido

```bash
# Ejecución directa
navicat-rs              # Inicia la GUI (crea una BD SQLite de ejemplo al iniciar: 4 tablas + 1 vista)
navicat-rs --selftest   # Autocomprobación headless (motor SQLite + funciones clave, 22 pruebas)

# Imagen de contenedor (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### Compilar desde código fuente (Rust 1.89+)

```bash
# Windows (MSVC requiere Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> Binarios precompilados: [Releases](https://github.com/shuying-code/navicat-rs/releases) (incluye `SHA256SUMS.txt`).

---

<a id="features"></a>

## 📖 Funciones y límites

- **Tablas de datos**: navegación paginada (10–5000 filas/página, predeterminado 200), filtrado, edición en línea, insertar/eliminar filas, ordenar haciendo clic en el encabezado y exportación completa.
- **Consultas SQL**: ejecución de múltiples sentencias, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, múltiples cuadrículas de resultados (200 filas/lote, hasta 5000), árbol de planes Explain, formateador SQL, esquema/sugerencias de refactorización e historial.
- **Diseño y modelado**: diseñador de tablas (edición de columnas → DDL), diagramas ER, constructor de consultas y diseñador de modelos (conceptual/lógico/físico · ingeniería inversa · comparación · sincronización).
- **Transferencia de datos**: transferencia (mapeo de columnas + WHERE), sincronización de datos/estructura, asistente de importación (CSV/JSON/SQL), asistente de exportación (CSV/JSON/SQL/HTML) y bomba de datos.
- **Operaciones y extras**: respaldo/restauración (incluye `VACUUM INTO` en memoria), monitor del servidor, perfilado de datos, análisis de esquema, generador de datos, enmascaramiento, gráficos, diccionario de datos, informes, gestión de objetos, búsqueda global en columnas, asistente de IA, automatización/tareas programadas y fragmentos de código.
- **No implementado intencionalmente**: sincronización en la nube, colaboración en equipo, automatización en la nube e informes en la nube que requieren cuenta o pago.

### Estado de soporte de motores de BD

| Motor | Estado |
|---|---|
| SQLite | **Totalmente nativo**: conexión, consultas, CRUD, DDL, scripts, claves foráneas, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **Protocolo de red real**: prueba de conexión + consultas reales (`postgres` en Rust puro; SSL/TLS y túneles SSH no implementados, se rechazan explícitamente si se activan) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | Configuración de conexión + esquema de demostración offline (ampliable en `crates/navicat-infra-db/src/realdb.rs`) |

---

<a id="config"></a>

## ⚙️ Seguridad y configuración

| Plataforma | Ruta del archivo de configuración |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` o `~/.config/navicat-rs/navicat-rs.json` |

El directorio predeterminado de exportación y respaldos es `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` en Windows).

<details>
<summary><b>Ver variables de entorno, límites de seguridad y ajustes para equipos modestos</b></summary>

| Variable | Descripción |
|---|---|
| `NAVICAT_RS_THEME` | Tema inicial: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` abre consulta y tabla de ejemplo; `all` abre todas las páginas de funciones |
| `NAVICAT_RS_TAB` | Combinado con demo, cambia a la pestaña cuyo título contenga esa subcadena |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | Variables estándar del sistema para localizar el directorio de configuración |

- **Protección de credenciales**: DPAPI en Windows; directorio `0700` / archivo `0600` en macOS / Linux; escritura mediante archivo temporal + reemplazo atómico (los archivos dañados se conservan como `.json.corrupt`).
- **Anti-inyección**: la exportación CSV neutraliza prefijos de fórmula `= / + / - / @`; los informes HTML escapan el contenido contra XSS.
- **Límite de seguridad en PostgreSQL**: SSL/TLS y túneles SSH no están implementados; al activarlos, la conexión se rechaza explícitamente en lugar de continuar en texto plano.
- **Equipos modestos**: ventana inicial de 960×540 y mínima de 760×440 (compatible con 1024×600); Release activa thin-LTO + `strip`.
- **Verificación**: las 22 pruebas de `--selftest` pasan; las pruebas unitarias cubren escritura atómica, límite de filas, respaldo/restauración, protección CSV/HTML, rollback de transacciones y ciclo de credenciales.

</details>

---

<a id="faq"></a>

## ❓ Preguntas frecuentes

<details>
<summary><b>¿Necesito una cuenta o licencia de Navicat?</b></summary>
No. La aplicación abre directamente el espacio de trabajo principal sin inicio de sesión, activación ni avisos de prueba.
</details>

<details>
<summary><b>¿Por qué el binario de macOS se compila en CI?</b></summary>
La máquina principal de desarrollo es Windows, por lo que el binario universal de macOS se compila en `macos-latest` de GitHub Actions (ver `.github/workflows/release.yml`).
</details>

<details>
<summary><b>¿Se pueden conectar realmente los motores distintos de SQLite?</b></summary>
Actualmente SQLite es totalmente nativo y PostgreSQL usa protocolo de red real; los demás motores ofrecen configuración + BD de demostración offline y pueden ampliarse en `crates/navicat-infra-db/src/realdb.rs`.
</details>

<details>
<summary><b>¿Cuesta leer el texto en el tema oscuro?</b></summary>
Corregido: en todos los temas el texto principal, títulos en negrita, encabezados y botones se colorean según el contraste. Si aún notas algún fallo, repórtalo con una captura.
</details>

---

<a id="docs"></a>

## 📚 Documentación y licencia

<details>
<summary><b>Desplegar índice completo de documentación</b></summary>

| Archivo | Contenido |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Manual completo de usuario (ZH / EN) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Desempaquetado, stack tecnológico e inventario de funciones (ZH) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Matriz de áreas funcionales → estado de implementación (ZH) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Verificación de apertura total de funciones (ZH) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Estructura del proyecto y mapeo de módulos (ZH) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Aceptación, iteraciones y brechas (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | Guía de comentarios, notas de versión e índice |

</details>

> Este proyecto es una implementación independiente de interfaz y flujos de trabajo. No incluye ni invoca binarios ni licencias de software comercial de terceros. «Todas las funciones gratis y abiertas» significa que este código no impone restricciones propias de licencia ni de permisos.

<a id="community"></a>

## 🤝 Contribuir y enviar comentarios

Puedes informar errores o sugerencias en [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) (normalmente se atienden semanalmente). Antes de abrir uno, consulta la [guía de comentarios](docs/FEEDBACK.md).

- 📜 [Cambios](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de seguridad](SECURITY.md) · ⚖️ [Código de conducta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Colaboradores y tendencias

<a href="https://github.com/shuying-code/navicat-rs/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/navicat-rs" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/navicat-rs&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/navicat-rs&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/navicat-rs&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/navicat-rs&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ Si <b>navicat-rs</b> te resulta útil, ¡déjanos una Star para apoyar el desarrollo open source!</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Más proyectos open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Volver arriba</a>)</p>
