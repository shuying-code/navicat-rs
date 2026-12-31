<p align="center">🌐 <b>Idioma</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

Cliente de escritorio **multiplataforma de un solo archivo** para gestión de bases de datos escrito en **Rust + egui/eframe** (UI y flujos inspirados en Navicat Premium 18).
**Todas las funciones son gratuitas y abiertas: sin inicio de sesión, prueba ni restricciones de licencia.**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> Implementación independiente **local-first**: sin nube, inicio de sesión, suscripción, prueba ni telemetría.

![Bienvenida](assets/screenshot-welcome.png)

---

## Por qué navicat-rs (por qué «sin límites»)

Las restricciones de pago de Navicat se aplican principalmente a funciones **en la nube / suscripción**. Esta herramienta solo implementa gestión **local** independiente de la nube, por lo que no requiere cuenta ni pago.

- **Un solo archivo sin WebView**: Rust puro + `egui/eframe` con fuente CJK integrada.
- **Workspace paralelo de 7 crates**: dividido según arquitectura DDD de 4 capas.

---

## Funciones

Tablas (paginación, filtros, edición en línea, ordenación, exportación), consultas SQL (Explain, formato, historial), diseñador de tablas, diagrama ER, constructor de consultas, modelador, transferencia/sincronización, importación/exportación, copias de seguridad (`VACUUM INTO`), monitorización, perfilado, generación y enmascaramiento de datos, gráficos, informes, asistente IA, automatización y **6 temas**.

## Stack técnico y arquitectura

| Capa | Tecnología |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, sin WebView) |
| Drivers BD | `rusqlite 0.31` (SQLite `bundled` + `backup`); `postgres 0.19` |
| Credenciales | `winapi 0.3` (Windows DPAPI); permisos `0700`/`0600` en macOS / Linux |
| Compilación | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace / navicat-ui-tools / navicat-ui-kit
  ├── navicat-infra-db / navicat-infra-storage
  └── navicat-domain
```

## GUI

Rust puro + `egui/eframe`, diseño de tres zonas, árbol de objetos con zoom, multipestaña y 6 temas de alto contraste.

## Plataformas compatibles

| Plataforma | Estado | Notas |
|---|---|---|
| Windows x64 | ✅ verificado | MSVC recomendado; exe/zip en Releases |
| macOS (Intel / Apple Silicon) | ✅ CI (universal) | Generado por `release.yml` |
| Linux (X11 / Wayland) | ✅ CI | `release.yml` (`ubuntu-22.04`, x64) |

## Compilación

Requiere Rust **1.89+** (`edition = "2021"`).

```bash
cargo build --release
```

## Artefactos precompilados / multiplataforma

- **Releases**: <https://github.com/shuying-code/navicat-rs/releases>
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) con disparo manual y tags `vXX.XX.XX`, Windows / macOS universal / Linux x64, `SHA256SUMS.txt` e imagen GHCR.

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## Uso

```bash
navicat-rs              # iniciar GUI
navicat-rs --selftest   # autoprueba sin GUI (22 comprobaciones)
```

## Configuración

| Variable | Descripción |
|---|---|
| `NAVICAT_RS_THEME` | Tema: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` muestra ejemplos; `all` abre todas las pestañas |
| `NAVICAT_RS_TAB` | Cambia a la pestaña que contenga esta subcadena |

## Espacio de trabajo y datos

| Plataforma | Ruta de configuración |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` o `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI y motores de base de datos

- **SQLite**: real completo (`rusqlite` bundled).
- **PostgreSQL**: protocolo de red real (TLS/SSH rechazados explícitamente hasta su implementación).
- **Otros motores**: configuración + esquema demo offline (extensible en `crates/navicat-infra-db/src/realdb.rs`).

## Estructura del proyecto

**Cargo Workspace paralelo de 7 crates**: `crates/navicat-domain`, `crates/navicat-ui-kit`, `crates/navicat-infra-db`, `crates/navicat-infra-storage`, `crates/navicat-ui-workspace`, `crates/navicat-ui-tools`, `crates/navicat-app` (`assets/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Verificación

`--selftest` (22 pruebas aprobadas), `cargo test` (seguridad), verificación de legibilidad en 6 temas (`assets/themes.png`).

## Preguntas frecuentes (FAQ)

**¿Necesito cuenta de Navicat?** No. **¿Dónde se compila macOS?** En `macos-latest` mediante `.github/workflows/release.yml`.

## Comentarios (Issues)

<https://github.com/shuying-code/navicat-rs/issues/new/choose> (consulta **[la guía](docs/FEEDBACK.md)**). Revisión habitual **una vez por semana**.

## Resumen de cambios

- **Workspace de 7 crates (v0.2.0)**, **`.github/workflows/release.yml`** unificado, comentarios en chino línea a línea y mejoras de seguridad (DPAPI, escritura atómica, prevención de inyección). Ver [CHANGELOG.md](CHANGELOG.md).

## Documentación

| Archivo | Descripción |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual de usuario (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual de usuario (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de comentarios |
| [docs/README.md](docs/README.md) | Índice de documentación |
| [CHANGELOG.md](CHANGELOG.md) | Registro de cambios |

## Licencia

[MIT](LICENSE)
