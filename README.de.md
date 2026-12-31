<p align="center">🌐 <b>Sprache</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

Ein **plattformübergreifender Einzeldatei**-Datenbank-Desktop-Client in **Rust + egui/eframe** (UI und Workflows inspiriert von Navicat Premium 18).
**Alle Funktionen kostenlos und offen: kein Login, keine Testphase, keine Lizenzbeschränkungen.**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> **Local-first** unabhängige Implementierung: keine Cloud, kein Login, kein Abo, keine Telemetrie.

![Willkommen](assets/screenshot-welcome.png)

---

## Warum navicat-rs (warum „unbegrenzt“)

Navicats Bezahl- und Login-Grenzen betreffen vor allem **Cloud- / Abo-Funktionen**. Dieses Tool bietet ausschließlich **lokale** Datenbankverwaltung ohne Konto oder Kontingent.

- **Einzeldatei ohne WebView**: reines Rust + `egui/eframe` mit eingebetteter CJK-Schrift.
- **Paralleler 7-Crate-Workspace**: aufgeteilt nach 4-Schichten-DDD-Architektur.

---

## Funktionen

Tabellen (Paging, Filter, Inline-Bearbeitung, Sortierung, Export), SQL-Abfragen (Explain, Formatierung, Verlauf), Tabellendesigner, ER-Diagramm, Query-Builder, Modellierung, Datentransfer/-sync, Import/Export, Backup (`VACUUM INTO`), Monitoring, Profiling, Datengenerierung/-maskierung, Diagramme, Berichte, KI-Assistent, Automatisierung und **6 Themes**.

## Tech-Stack & Architektur

| Schicht | Technologie |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, kein WebView) |
| DB-Treiber | `rusqlite 0.31` (SQLite `bundled` + `backup`); `postgres 0.19` |
| Zugangsdaten | `winapi 0.3` (Windows DPAPI); `0700`/`0600` auf macOS / Linux |
| Build | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace / navicat-ui-tools / navicat-ui-kit
  ├── navicat-infra-db / navicat-infra-storage
  └── navicat-domain
```

## GUI

Reines Rust + `egui/eframe`, Drei-Zonen-Layout, zoombarer Objektbaum, Multi-Tab und 6 kontrastreiche Themes.

## Unterstützte Plattformen

| Plattform | Status | Hinweise |
|---|---|---|
| Windows x64 | ✅ geprüft | MSVC empfohlen; exe/zip in Releases |
| macOS (Intel / Apple Silicon) | ✅ CI (universal) | Erstellt durch `release.yml` |
| Linux (X11 / Wayland) | ✅ CI | `release.yml` (`ubuntu-22.04`, x64) |

## Build

Benötigt Rust **1.89+** (`edition = "2021"`).

```bash
cargo build --release
```

## Vorgefertigte / plattformübergreifende Artefakte

- **Releases**: <https://github.com/shuying-code/navicat-rs/releases>
- **Einheitlicher Workflow**: `.github/workflows/release.yml` (`Release Build`) — manuell und bei `vXX.XX.XX`-Tags, Windows / macOS universal / Linux x64, `SHA256SUMS.txt` und GHCR-Image.

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## Verwendung

```bash
navicat-rs              # GUI starten
navicat-rs --selftest   # Headless-Selbsttest (22 Checks)
```

## Konfiguration

| Variable | Beschreibung |
|---|---|
| `NAVICAT_RS_THEME` | Theme: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` öffnet Beispiele; `all` öffnet alle Tabs |
| `NAVICAT_RS_TAB` | Wechselt zum Tab mit diesem Teilstring |

## Arbeitsbereich & Datenverzeichnisse

| Plattform | Konfigurationspfad |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` oder `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI & Datenbank-Backends

- **SQLite**: vollständig real (`rusqlite` bundled).
- **PostgreSQL**: echtes Netzwerkprotokoll (TLS/SSH explizit abgelehnt, bis implementiert).
- **Weitere**: Konfiguration + Offline-Demo-Schema (erweiterbar nach `crates/navicat-infra-db/src/realdb.rs`).

## Projektstruktur

**Paralleler 7-Crate-Cargo-Workspace**: `crates/navicat-domain`, `crates/navicat-ui-kit`, `crates/navicat-infra-db`, `crates/navicat-infra-storage`, `crates/navicat-ui-workspace`, `crates/navicat-ui-tools`, `crates/navicat-app` (`assets/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Verifikation

`--selftest` (22 Checks bestanden), `cargo test` (Sicherheitsgrenzen), Lesbarkeitstest aller 6 Themes (`assets/themes.png`).

## FAQ

**Brauche ich ein Navicat-Konto?** Nein. **Wo wird macOS gebaut?** Auf `macos-latest` via `.github/workflows/release.yml`.

## Feedback (Issues)

<https://github.com/shuying-code/navicat-rs/issues/new/choose> (siehe **[Leitfaden](docs/FEEDBACK.md)**). Bearbeitung i. d. R. **einmal pro Woche**.

## Update-Zusammenfassung

- **7-Crate-Workspace (v0.2.0)**, einheitliches **`.github/workflows/release.yml`**, chinesische Zeilenkommentare und Sicherheits-Hardening (DPAPI, atomares Schreiben, Injektionsschutz). Siehe [CHANGELOG.md](CHANGELOG.md).

## Dokumentation

| Datei | Beschreibung |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Benutzerhandbuch (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Benutzerhandbuch (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/README.md](docs/README.md) | Dokumentationsindex |
| [CHANGELOG.md](CHANGELOG.md) | Änderungsprotokoll |

## Lizenz

[MIT](LICENSE)
