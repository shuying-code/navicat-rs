<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>Plattformübergreifender Einzeldatei-Desktop-Client für Datenbankverwaltung · Rust + egui/eframe · Kein WebView</b><br />
  UI und Workflows angelehnt an Navicat Premium 18 — Multi-Engine, 6 kontrastreiche Themes und alle lokalen Funktionen frei und offen.</p>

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
    <a href="#highlights"><b>Highlights</b></a> ·
    <a href="#preview"><b>Vorschau</b></a> ·
    <a href="#architecture"><b>Architektur</b></a> ·
    <a href="#quick-start"><b>Schnellstart</b></a> ·
    <a href="#features"><b>Funktionen & Grenzen</b></a> ·
    <a href="#config"><b>Sicherheit & Konfig</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 Neueste Version</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Issue melden</a> ·
    <a href="docs/用户操作手册.md">📖 Benutzerhandbuch</a> ·
    <a href="CHANGELOG.md">📜 Änderungsprotokoll</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Inhaltsverzeichnis</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#preview">Vorschau</a></li>
  <li><a href="#architecture">Architektur</a></li>
  <li><a href="#quick-start">Schnellstart</a></li>
  <li><a href="#features">Funktionen & Grenzen</a></li>
  <li><a href="#config">Sicherheit & Konfig</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Mitwirkende & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Alle Funktionen kostenlos und offen**  
> Dieses Projekt ist eine eigenständige Implementierung ohne Cloud-Verbindung, Login, Abo, Testzeitraum oder Telemetrie. **Sämtliche lokalen Funktionen zur Datenbankverwaltung stehen jedem ohne Bedingungen zur Verfügung.**

---

<a id="highlights"></a>

## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 Einzeldatei · Kein WebView</h3>
      <p>In reinem Rust + <code>egui/eframe</code> gebaut und sofort startbar. Die eingebettete Schriftart <code>NotoSansSC-Regular.ttf</code> verhindert fehlende Glyphen; flüssig selbst auf kleinen Bildschirmen (1024×600) und schwacher Hardware.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ Multi-Engine & kompletter Workflow</h3>
      <p>Vollständig natives SQLite (bundled) und echtes PostgreSQL-Netzwerkprotokoll; seitenweise Inline-Bearbeitung, Explain-Planbaum, ER-Diagramme, visueller Abfrage-Builder, Modellsynchronisation, Data Pump und Berichte.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 kontrastreiche Themes</h3>
      <p>Integrierte Themes: Hell / Dunkel / Mitternacht / Wald / Sand / Graphit. Fließtext, fette Überschriften, Tabellenköpfe und Schaltflächen werden kontrastoptimiert dargestellt und dauerhaft gespeichert.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Zugangsdaten-Sicherheit & Injektionsschutz</h3>
      <p>Verschlüsselt Verbindungspasswörter unter Windows mit <b>DPAPI</b> und isoliert Rechte unter macOS/Linux per <code>0700</code>/<code>0600</code>; atomares Schreiben von Konfigurationen; CSV-Formel-Neutralisierung und HTML-XSS-Escaping.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Oberflächenvorschau

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="navicat-rs Willkommensbildschirm" />
      <br /><sub><b>Willkommen & Arbeitsbereich</b> · Tabs / zoombarer Objektbaum / einklappbare Gruppen</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="navicat-rs 6 kontrastreiche Themes" />
      <br /><sub><b>6 kontrastreiche Themes</b> · Hell / Dunkel / Mitternacht / Wald / Sand / Graphit</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Architektur

**4-Schichten-DDD-Architektur & paralleler 7-Crate-Cargo-Workspace**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · Composition Root / Fensterhülle / HostServices)"]
    UIW["navicat-ui-workspace (Objektbaum / Datenraster / SQL / Tabellendesigner / ER)"]
    UIT["navicat-ui-tools (Datentransfer / Governance / Analyse / Betrieb & KI)"]
    KIT["navicat-ui-kit (6 Themes / eingebettete Schrift / gemeinsame Widgets)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (Atomares JSON / DPAPI / Datei-Helfer)"]
    DOM["navicat-domain (Modelle / DbEngine trait / SQL-Helfer / WorkspaceState)"]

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

### Tech-Stack-Übersicht

| Schicht / Kategorie | Technologie / Hinweis |
|---|---|
| GUI-Framework | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, ohne WebView) |
| Schriften & Assets | Eingebettete `assets/NotoSansSC-Regular.ttf` (plattformübergreifend ohne fehlende Zeichen) |
| Datenbanktreiber | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (reines Rust PostgreSQL-Protokoll) |
| Schutz von Zugangsdaten | `winapi 0.3` (Windows DPAPI); macOS / Linux Verzeichnis `0700` / Datei `0600` |
| Serialisierung & Daten | `serde` / `serde_json` / `csv` / `base64` |
| Container-Image | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, mit integriertem `--selftest`) |
| Release-Build | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 Vorteile der 7-Crate-Aufteilung & Verzeichnisstruktur anzeigen</b></summary>

| Schicht / Crate | Isolierte schwere Abhängigkeiten / Grenze | Direkter Nutzen |
|---|---|---|
| `crates/navicat-domain` | Datenmodelle, `DbEngine`-Trait, SQL-/Datei-Helfer, `WorkspaceState`, `UiDrawCtx` | Bricht die Zirkelabhängigkeit `NavicatApp <-> ui`; schnelles `.rmeta` |
| `crates/navicat-ui-kit` | 6 Themes, gemeinsame Widgets, per `include_bytes!` eingebettete Multi-MB-Schrift | Friert das große Font-Objekt ein; kein wiederholtes Einpacken bei Änderungen |
| `crates/navicat-infra-db` | `rusqlite` (bundled C-Build), reines Rust `postgres`, Headless-`run_selftest()` | Isoliert C-Kompilierzeit; erlaubt `cargo test -p navicat-infra-db` ohne GUI |
| `crates/navicat-infra-storage` | Atomare JSON-Konfig, CSV-/Datei-Helfer, `cfg(windows)` `winapi` DPAPI | Befreit Linux/macOS-CI von Windows-Abhängigkeiten |
| `crates/navicat-ui-workspace` | Objektbaum, Datenraster, SQL-Editor, Tabellendesigner, ER, Abfrage-Builder | Reines `egui`, entkoppelt von Treibern und Werkzeugen |
| `crates/navicat-ui-tools` | 4 Submodule: Datentransfer, Governance, Analyse, Betrieb/KI | Beseitigt den alten 179-KB-Monolith; 4-fach parallele Kompilierung |
| `crates/navicat-app` | Schlanke Composition Root, `--selftest`-Einstieg, `eframe::App`-Hülle | `Dockerfile` und CI bleiben unverändert kompatibel |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Domänenschicht: model / engine / sql / fs / state
│   ├── navicat-ui-kit/         UI-Basis: theme / fonts / widgets
│   ├── navicat-infra-db/       Datenbanken: SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  Speicher: store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   Workspace-UI: Baum / Raster / SQL / Designer / ER / Builder
│   ├── navicat-ui-tools/       Tool-UI: Analyse / Transfer / Governance / Betrieb & KI
│   └── navicat-app/            Einstiegspunkt (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf und Vorschau-Screenshots
├── docs/                       Handbuch, Analyse, Funktionsmatrix, Architektur, Abnahme & Releases
├── .github/workflows/          Einheitlicher Release-Workflow (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 Unterstützte Plattformen

| Plattform | Status | Hinweis |
|---|---|---|
| Windows x64 | ✅ Gebaut & verifiziert | MSVC-Toolchain empfohlen; Releases enthalten Binary und zip |
| macOS (Intel / Apple Silicon) | ✅ CI-Build (universal) | Universal Binary durch `release.yml` (ad-hoc signiert) |
| Linux (X11 / Wayland) | ✅ CI-Build | x64-Archiv unter `ubuntu-22.04` durch `release.yml` (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 Schnellstart

```bash
# Direkt ausführen
navicat-rs              # GUI starten (erstellt beim ersten Start eine SQLite-Beispieldatenbank: 4 Tabellen + 1 View)
navicat-rs --selftest   # Headless-Selbsttest (SQLite-Engine + Kernfunktionen, 22 Prüfungen)

# Container-Image (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### Aus dem Quellcode bauen (Rust 1.89+)

```bash
# Windows (MSVC benötigt Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> Vorgefertigte Binaries: [Releases](https://github.com/shuying-code/navicat-rs/releases) (inkl. `SHA256SUMS.txt`).

---

<a id="features"></a>

## 📖 Funktionen & Grenzen

- **Datentabellen**: seitenweise Ansicht (10–5000 Zeilen/Seite, Standard 200), Filterung, Inline-Bearbeitung, Zeilen hinzufügen/löschen, Sortieren per Klick auf den Spaltenkopf und Vollexport.
- **SQL-Abfragen**: Ausführung mehrerer Anweisungen, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, mehrere Ergebnisraster (200 Zeilen/Batch, max. 5000), Explain-Planbaum, SQL-Formatierung, Gliederung/Refactoring-Tipps und Abfrageverlauf.
- **Design & Modellierung**: Tabellendesigner (Spaltenbearbeitung → DDL), ER-Diagramme, Abfrage-Builder und Modelldesigner (konzeptionell/logisch/physisch · Reverse Engineering · Vergleich · Synchronisation).
- **Datentransfer**: Datentransfer (Spaltenzuordnung + WHERE), Daten-/Struktursynchronisation, Import-Assistent (CSV/JSON/SQL), Export-Assistent (CSV/JSON/SQL/HTML) und Data Pump.
- **Betrieb & Extras**: Backup/Restore (inkl. In-Memory `VACUUM INTO`), Server-Monitor, Daten-Profiling, Schemaanalyse, Datengenerator, Datenmaskierung, Diagramme, Datenwörterbuch, Berichte, Objektverwaltung, Vollsuche über alle Spalten, KI-Assistent, Automatisierung/Zeitpläne und Code-Snippets.
- **Bewusst nicht umgesetzt**: Cloud-Sync, Teamkollaboration, Cloud-Automatisierung und Cloud-Berichte, die Konten oder Bezahlung voraussetzen.

### Unterstützungsstatus der Datenbank-Engines

| Engine | Status |
|---|---|
| SQLite | **Vollständig nativ**: Verbindung, Abfragen, CRUD, DDL, Skripte, Fremdschlüssel, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **Echtes Netzwerkprotokoll**: Verbindungstest + echte Abfragen (reines Rust `postgres`; SSL/TLS und SSH-Tunnel nicht implementiert, bei Aktivierung explizit abgelehnt) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | Verbindungskonfiguration + Offline-Demo-Schema (erweiterbar in `crates/navicat-infra-db/src/realdb.rs`) |

---

<a id="config"></a>

## ⚙️ Sicherheit & Konfiguration

| Plattform | Pfad der Konfigurationsdatei |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` oder `~/.config/navicat-rs/navicat-rs.json` |

Standardverzeichnis für Exporte und Backups: `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` unter Windows).

<details>
<summary><b>Umgebungsvariablen, Sicherheitsgrenzen & Low-Spec-Anpassung anzeigen</b></summary>

| Variable | Beschreibung |
|---|---|
| `NAVICAT_RS_THEME` | Start-Theme: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` öffnet Beispielabfrage und Tabelle; `all` öffnet alle Funktionsseiten |
| `NAVICAT_RS_TAB` | In Kombination mit demo: wechselt zum Tab, dessen Titel diesen Teilstring enthält |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | Standard-Systemvariablen für das Konfigurationsverzeichnis |

- **Schutz von Zugangsdaten**: Windows DPAPI; macOS / Linux Verzeichnis `0700` / Datei `0600`; Schreiben über temporäre Datei + atomaren Austausch (defekte Dateien bleiben als `.json.corrupt` erhalten).
- **Injektionsschutz**: CSV-Export neutralisiert Formelpräfixe `= / + / - / @`; HTML-Berichte maskieren Ausgaben gegen XSS.
- **PostgreSQL-Sicherheitsgrenze**: SSL/TLS und SSH-Tunnel sind noch nicht implementiert; bei Aktivierung wird die Verbindung explizit abgelehnt statt stillschweigend im Klartext fortzufahren.
- **Low-Spec-Anpassung**: Startfenster 960×540, Minimum 760×440 (passend für 1024×600); Release nutzt thin-LTO + `strip`.
- **Verifikation**: Alle 22 `--selftest`-Prüfungen bestanden; Unit-Tests decken atomares Schreiben, Zeilenlimits, Backup/Restore, CSV/HTML-Schutz, Transaktions-Rollback und Zugangsdaten-Roundtrips ab.

</details>

---

<a id="faq"></a>

## ❓ Häufige Fragen

<details>
<summary><b>Brauche ich ein Navicat-Konto oder eine Lizenz?</b></summary>
Nein. Die Anwendung startet direkt in den Arbeitsbereich ohne Login, Aktivierung oder Test-Hinweis.
</details>

<details>
<summary><b>Warum wird das macOS-Binary in der CI gebaut?</b></summary>
Der Hauptrechner läuft unter Windows, daher wird das macOS-Universal-Binary auf GitHub Actions `macos-latest` erstellt (siehe `.github/workflows/release.yml`).
</details>

<details>
<summary><b>Können Nicht-SQLite-Engines echte Verbindungen herstellen?</b></summary>
Aktuell ist SQLite vollständig nativ und PostgreSQL nutzt das echte Netzwerkprotokoll; die übrigen Engines bieten Verbindungskonfiguration + Offline-Demo-DB und lassen sich in `crates/navicat-infra-db/src/realdb.rs` erweitern.
</details>

<details>
<summary><b>Ist Text in dunklen Themes schwer lesbar?</b></summary>
Behoben: In allen Themes werden Fließtext, fette Überschriften, Tabellenköpfe und Schaltflächentexte nach Kontrast eingefärbt. Falls dennoch Probleme auftreten, bitte mit Screenshot melden.
</details>

---

<a id="docs"></a>

## 📚 Dokumentation & Lizenz

<details>
<summary><b>Vollständigen Dokumentationsindex anzeigen</b></summary>

| Datei | Inhalt |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Vollständiges Benutzerhandbuch (ZH / EN) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Paketanalyse, Tech-Stack & Funktionsliste (ZH) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Funktionsbereich → Implementierungsstatus-Matrix (ZH) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Nachweis der vollständigen Funktionsfreigabe (ZH) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Projektstruktur & Modulzuordnung (ZH) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Abnahme, Iterationen & Lückenliste (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | Feedback-Leitfaden, Release Notes & Index |

</details>

> Dieses Projekt ist eine eigenständige UI- und Workflow-Implementierung. Es enthält und nutzt keine Binärdateien oder Lizenzen kommerzieller Drittanbietersoftware. „Alle Funktionen kostenlos und offen“ bedeutet, dass dieses Repository selbst keinerlei Lizenz- oder Berechtigungsbeschränkungen vorsieht.

<a id="community"></a>

## 🤝 Mitwirken & Feedback

Fehler und Vorschläge können über [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) gemeldet werden (in der Regel wöchentliche Bearbeitung). Bitte lies vorher den [Feedback-Leitfaden](docs/FEEDBACK.md).

- 📜 [Änderungen](CHANGELOG.md) · 🤝 [Mitwirken](CONTRIBUTING.md) · 🔐 [Sicherheitsrichtlinie](SECURITY.md) · ⚖️ [Verhaltenskodex](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Mitwirkende & Trends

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
  <p>⭐ Wenn dir <b>navicat-rs</b> hilft, gib dem Repository gern einen Star zur Unterstützung der Open-Source-Entwicklung!</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Weitere Open-Source-Projekte (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Nach oben</a>)</p>
