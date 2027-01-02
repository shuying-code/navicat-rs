<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>Cross-platform single-binary database management desktop client · Rust + egui/eframe · Zero WebView</b><br />
  UI and workflows inspired by Navicat Premium 18 — multi-engine, 6 high-contrast themes, and all local features free and open.</p>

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
    <a href="#preview"><b>Preview</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#quick-start"><b>Quick Start</b></a> ·
    <a href="#features"><b>Features & Scope</b></a> ·
    <a href="#config"><b>Security & Config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 Download Latest</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Open an Issue</a> ·
    <a href="docs/用户操作手册.en.md">📖 User Manual</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Table of Contents</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#preview">Preview</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#features">Features & Scope</a></li>
  <li><a href="#config">Security & Config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contributors & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · All Features Free & Open**  
> This project is an independent implementation with no cloud connections, no login, no subscriptions, no trials, and no telemetry. **Every local database management feature is unconditionally available to everyone.**

---

<a id="highlights"></a>

## ✨ Core Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 Single Binary · Zero WebView</h3>
      <p>Built in pure Rust + <code>egui/eframe</code>. Launch directly with no runtime install, with embedded <code>NotoSansSC-Regular.ttf</code> CJK font to prevent missing glyphs; smooth even on small screens (1024×600) and modest hardware.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ Multi-Engine & Full Workflow</h3>
      <p>Full native SQLite support (bundled) and real PostgreSQL wire protocol; includes paginated inline editing, Explain plan tree, ER diagrams, visual query builder, model sync, data pump, and reports.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 High-Contrast Themes</h3>
      <p>Built-in Light / Dark / Midnight / Forest / Sand / Graphite themes. Body text, bold headings, table headers, and button labels are contrast-calibrated and persisted across every theme.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Credential Security & Injection Protection</h3>
      <p>Encrypts connection passwords with <b>DPAPI</b> on Windows and isolates permissions with <code>0700</code>/<code>0600</code> on macOS/Linux; atomic config writes; CSV formula neutralization and HTML XSS escaping.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ UI Preview

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="navicat-rs welcome screen" />
      <br /><sub><b>Welcome & Workspace</b> · Multi-tab / zoomable object tree / collapsible groups</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="navicat-rs 6 high-contrast themes" />
      <br /><sub><b>6 High-Contrast Themes</b> · Light / Dark / Midnight / Forest / Sand / Graphite</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Architecture

**4-Layer DDD Architecture & 7-Crate Parallel Cargo Workspace**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · Composition root / Window shell / HostServices)"]
    UIW["navicat-ui-workspace (Object tree / Data grid / SQL query / Table designer / ER diagram)"]
    UIT["navicat-ui-tools (Data transfer / Governance / Analytics / Ops & AI)"]
    KIT["navicat-ui-kit (6 themes / Embedded CJK font / Shared widgets)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (Atomic JSON / DPAPI / File utils)"]
    DOM["navicat-domain (Models / DbEngine trait / SQL utils / WorkspaceState)"]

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

### Tech Stack Overview

| Layer / Category | Technology / Notes |
|---|---|
| GUI Framework | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, zero WebView) |
| Fonts & Assets | Embedded `assets/NotoSansSC-Regular.ttf` (no missing glyphs across platforms) |
| Database Drivers | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (pure Rust PostgreSQL protocol) |
| Credential Protection | `winapi 0.3` (Windows DPAPI); macOS / Linux directory `0700` / file `0600` permission isolation |
| Serialization & Data | `serde` / `serde_json` / `csv` / `base64` |
| Container Image | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, built-in `--selftest`) |
| Release Build | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 Expand 7-Crate Build Split Benefits & Directory Structure</b></summary>

| Layer / Crate | Isolated Heavy Dependencies or Decoupling Boundary | Direct Benefit |
|---|---|---|
| `crates/navicat-domain` | Data models, `DbEngine` trait, SQL/file utilities, `WorkspaceState`, `UiDrawCtx` | Breaks `NavicatApp <-> ui` circular dependency; fast `.rmeta` output |
| `crates/navicat-ui-kit` | 6 themes, shared widgets, `include_bytes!` embedded multi-MB CJK font | Freezes the large font blob so everyday edits don't repack it |
| `crates/navicat-infra-db` | `rusqlite` (bundled C build), pure Rust `postgres`, headless `run_selftest()` | Isolates C compile cost; supports GUI-less `cargo test -p navicat-infra-db` |
| `crates/navicat-infra-storage` | Atomic JSON config, CSV/file utilities, `cfg(windows)` `winapi` DPAPI | Keeps Linux/macOS CI free from Windows dependency overhead |
| `crates/navicat-ui-workspace` | Object tree, data grid, SQL editor, table designer, ER diagram, query builder | Pure `egui`, decoupled from drivers and toolkits |
| `crates/navicat-ui-tools` | Split into 4 submodules: data transfer, governance, analytics, ops/AI | Eliminates legacy 179 KB monolith bottleneck; 4-way parallel compilation |
| `crates/navicat-app` | Thin composition root, `--selftest` entry, `eframe::App` shell | Keeps `Dockerfile` and CI compatible with zero changes |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Domain layer: model / engine / sql / fs / state
│   ├── navicat-ui-kit/         UI foundation: theme / fonts / widgets
│   ├── navicat-infra-db/       Databases: SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  Storage: store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   Workspace UI: object tree / grid / SQL / designer / ER / builder
│   ├── navicat-ui-tools/       Tools UI: analytics / transfer / governance / ops & AI
│   └── navicat-app/            Entry point (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf and preview screenshots
├── docs/                       Manual, analysis, feature matrix, architecture map, QA & release notes
├── .github/workflows/          Unified release workflow (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 Supported Platforms

| Platform | Status | Notes |
|---|---|---|
| Windows x64 | ✅ Built & Verified | MSVC toolchain recommended; Releases provide prebuilt executable and zip |
| macOS (Intel / Apple Silicon) | ✅ CI Built (universal) | Universal binary produced by `release.yml` (ad-hoc signed) |
| Linux (X11 / Wayland) | ✅ CI Built | x64 tarball produced on `ubuntu-22.04` by `release.yml` (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 Quick Start

```bash
# Run directly
navicat-rs              # Launch GUI (auto-creates "Sample Database (SQLite)" on first run: 4 tables + 1 view)
navicat-rs --selftest   # Headless self-test (SQLite engine layer + key features, 22 checks)

# Container image (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### Build from Source (Rust 1.89+)

```bash
# Windows (MSVC requires Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> Prebuilt binaries: [Releases](https://github.com/shuying-code/navicat-rs/releases) (includes `SHA256SUMS.txt`).

---

<a id="features"></a>

## 📖 Features & Boundaries

- **Data Grid**: Paginated browsing (10–5,000 rows/page, default 200), filtering, inline editing, add/delete rows, click-to-sort headers, and full export.
- **SQL Query**: Multi-statement execution, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, multi-result grids (200 rows/batch, up to 5,000 rows), Explain plan tree, SQL formatter, outline/refactoring hints, and query history.
- **Design & Modeling**: Table designer (column edits → DDL), ER diagram, query builder, and model designer (conceptual/logical/physical · reverse engineering · diff · sync).
- **Data Transfer**: Data transfer (column mapping + WHERE), data/structure synchronization, import wizard (CSV/JSON/SQL), export wizard (CSV/JSON/SQL/HTML), and data pump.
- **Operations & Extras**: Backup/restore (including in-memory `VACUUM INTO`), server monitor, data profiling, schema analysis, data generator, data masking, charts, data dictionary, reports, object manager, full-table column search, AI assistant, automation/scheduled tasks, and code snippets.
- **Intentionally Not Implemented**: Cloud sync, team collaboration, cloud automation, and cloud reports that require accounts or paid plans.

### Database Engine Support Status

| Engine | Status |
|---|---|
| SQLite | **Fully native**: connect, query, CRUD, DDL, scripts, foreign keys, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **Real wire protocol**: connection test + real queries (pure Rust `postgres`; SSL/TLS and SSH tunnels are not yet implemented and are explicitly rejected when enabled) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | Connection config + offline demo schema (can be wired up one by one via `crates/navicat-infra-db/src/realdb.rs`) |

---

<a id="config"></a>

## ⚙️ Security & Configuration

| Platform | Config File Path |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` or `~/.config/navicat-rs/navicat-rs.json` |

The default export and backup directory is `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` on Windows).

<details>
<summary><b>Expand Environment Variables, Security Boundaries & Low-Spec Tuning</b></summary>

| Variable | Description |
|---|---|
| `NAVICAT_RS_THEME` | Startup theme: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` opens sample query and table; `all` opens all feature pages |
| `NAVICAT_RS_TAB` | Combined with demo, switches to the tab whose title contains this substring |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | Standard OS configuration directory variables |

- **Credential Protection**: Windows DPAPI; macOS / Linux directory `0700` / file `0600`; config written via temp file + atomic replace (corrupted files preserved as `.json.corrupt`).
- **Injection Protection**: CSV export automatically neutralizes `= / + / - / @` formula prefixes; HTML reports escape output to prevent XSS.
- **PostgreSQL Security Boundary**: SSL/TLS and SSH tunnels are not implemented; enabling them explicitly rejects the connection instead of silently falling back to plaintext.
- **Low-Spec Adaptation**: Initial window 960×540, minimum 760×440 (fits 1024×600 displays); Release enables thin-LTO + `strip`.
- **Verification**: All 22 `--selftest` checks pass; unit tests cover atomic writes, row caps, backup/restore, CSV/HTML injection protection, transaction rollbacks, and credential round-trips.

</details>

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><b>Do I need a Navicat account or license?</b></summary>
No. The app launches straight into the main workspace with no login, activation, or trial prompts.
</details>

<details>
<summary><b>Why is the macOS binary built in CI?</b></summary>
The primary development machine runs Windows, so the macOS universal binary is built on GitHub Actions `macos-latest` (see `.github/workflows/release.yml`).
</details>

<details>
<summary><b>Can non-SQLite engines connect to real servers?</b></summary>
Currently SQLite is fully native and PostgreSQL uses the real wire protocol; the remaining engines provide connection config + offline demo schemas and can be extended in `crates/navicat-infra-db/src/realdb.rs`.
</details>

<details>
<summary><b>Is text hard to read in dark themes?</b></summary>
Fixed: body text, bold headings, table headers, and button labels are contrast-calibrated across all themes. If you still spot an issue, please file it with a screenshot.
</details>

---

<a id="docs"></a>

## 📚 Documentation & License

<details>
<summary><b>Expand Full Documentation Index</b></summary>

| File | Contents |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Complete user manual (ZH / EN) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Package unpacking, tech stack & feature inventory (ZH) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Capability domain → implementation status matrix (ZH) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Verification that all features are open (ZH) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Project structure & module mapping (ZH) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Acceptance, iteration & gap tracking logs (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | Feedback guide, release notes & docs index |

</details>

> This project is an independent UI and workflow implementation. It does not include or invoke any third-party commercial software binaries or licenses. "All features free and open" means this codebase imposes no licensing or entitlement restrictions of its own.

<a id="community"></a>

## 🤝 Contributing & Feedback

Feel free to report bugs or suggestions on [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) (the maintainer typically triages weekly). Please read the [Feedback Guide](docs/FEEDBACK.md) before submitting.

- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security Policy](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributors & Trends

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
  <p>⭐ If <b>navicat-rs</b> helps you, consider giving it a Star to support open-source development!</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More open-source projects (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Back to top</a>)</p>
