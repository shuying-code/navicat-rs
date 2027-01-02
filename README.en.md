<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

> 📘 **[User Manual](docs/用户操作手册.en.md)** · [简体中文手册](docs/用户操作手册.md)

A **cross-platform single-file** database management desktop client built with **Rust + egui/eframe**, with UI and workflow inspired by Navicat Premium 18.
**All features are free and open; no login, no trial, no license/permission restrictions.**

<p>
  <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> A **local-first** independent implementation with no cloud connection, no login, subscription, trial or telemetry. **All features are unconditionally available to everyone.**

![Welcome](assets/screenshot-welcome.png)

---

## Why navicat-rs (Why "unlimited")

Navicat's paid/login constraints are mainly **cloud / subscription** features (cloud sync, team collaboration, cloud automation, etc.). This tool implements only **cloud-independent local** database management, so it needs no account, no payment and has no quota. By design, login / subscription / license limits are removed; all local features are unconditionally available.

- **Single binary + zero WebView**: pure Rust with `egui/eframe`, double-click to run, embedded CJK font (`NotoSansSC-Regular.ttf`).
- **7-Crate parallel Workspace**: split along DDD four-layer boundaries for fast parallel compilation and clean ownership.
- **Security & low-end friendly**: DPAPI password encryption on Windows, injection-safe exports, atomic config writes, responsive even on small screens.

---

## Features

- **Tables**: paged browsing, filtering, inline editing, add/delete rows, sorting (click headers), export.
- **SQL query**: multi-statement execution, `Ctrl+Enter`, multi-grid results, timing / row count, Explain plan tree, SQL formatting, SQL outline / refactor hints, query history (200 rows per batch, 5000 max in UI, full export).
- **Design & modeling**: table designer (column edit → DDL), ER diagram, query builder, model designer (conceptual/logical/physical · reverse-engineer · compare · sync).
- **Data movement**: data transfer (column mapping + WHERE), data/structure sync, import wizard (CSV/JSON/SQL), export wizard (CSV/JSON/SQL/HTML), data pump.
- **Ops & extras**: backup/restore (incl. in-memory DB `VACUUM INTO`), server monitor, profiling, schema analysis, data generation, masking, charts, data dictionary, reports.
- **Objects & search**: object management (index/trigger/view), find-in-database (cross-table column search), object tree zoom and independent group collapse.
- **Other**: AI assistant, automation / scheduled tasks, code snippets, users & permissions (all open), settings (multi-theme / tree zoom / auto-commit / delete confirm).
- **Multi-theme**: light / dark / midnight / forest / sand / graphite; body and button text stay high-contrast and readable in every theme.

### Differences from Navicat paid / cloud features (intentionally omitted)

- Cloud sync / team collaboration / cloud automation / cloud reports requiring accounts or payment.
- Login, subscription, trial, and membership gating are deliberately omitted; all **local** features are unconditionally available.

## Tech Stack & Architecture

| Layer / Category | Technology / Notes |
|---|---|
| GUI framework | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, no WebView) |
| Fonts & assets | Embedded `assets/NotoSansSC-Regular.ttf` (no missing-glyph boxes) |
| Database drivers | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (pure Rust PostgreSQL protocol) |
| Credential protection | `winapi 0.3` (Windows DPAPI); `0700` dir / `0600` file permissions on macOS / Linux |
| Serialization & data | `serde` / `serde_json` / `csv` / `base64` |
| Utilities | `anyhow` / `chrono` / `uuid` / `rand` |
| Container image | `Dockerfile` (`rust:1-bookworm` builder + `debian:bookworm-slim` runtime, default `--selftest`) |
| Release build | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

**DDD Four-Layer Architecture & 7-Crate Parallel Workspace**

```text
navicat-app (bin: navicat-rs — composition root, window shell, HostServices)
  ├── navicat-ui-workspace (object tree / table / SQL query / designer / ER / query builder)
  ├── navicat-ui-tools     (analytics / data flow / governance / ops & AI)
  ├── navicat-ui-kit       (themes / font installation / shared widgets)
  ├── navicat-infra-db     (SQLite engine / PostgreSQL driver / --selftest)
  └── navicat-infra-storage(config persistence / atomic writes / DPAPI secrets / fsutil)
            │
            ▼
      navicat-domain       (domain model / DbEngine trait / SQL & file helpers / WorkspaceState)
```

### Why Split by Crate — Cargo Workspace Multi-Crate Parallelism

**Why Cargo Workspace multi-crate parallelism (most common, highest ROI)**

Cargo's concurrency and incremental cache unit is the **Crate** (not individual `.rs` files). Inside a single crate, front-end type-checking and borrow-checking run single-threaded, so a one-line edit forces recompiling the entire crate. With a wide, flat DAG workspace, downstream crates compile in parallel as soon as upstream `.rmeta` metadata is emitted (without waiting for LLVM codegen). Combined with `default-members = ["crates/navicat-app"]`, `[target.'cfg(...)'.dependencies]`, and tiered profiles (`[profile.dev]` with `debug = "line-tables-only"` and `opt-level = 2` dependencies, `[profile.release-fast]`, and `[profile.release]` with `lto = "thin"`), this delivers the biggest build-time win with minimal churn.

**Why `navicat-rs` is split into these exact 7 crates**

This replaces a legacy 509 KB monolith that mixed `rusqlite` (`bundled` C build), `postgres`, `winapi` DPAPI, the 179 KB (4,442-line) `tools.rs`, multi-MB embedded font bytes in a frequently edited file, and a `NavicatApp <-> ui` circular dependency:

```mermaid
flowchart BT
  subgraph L0["L0: Pure Domain & Frozen Font Foundation"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>fast .rmeta"]
    ui_kit["navicat-ui-kit<br/>6 themes + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: 4-Way Multi-Core Parallel Layer"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>tree / table / query / ER / designer"]
    ui_tools["navicat-ui-tools<br/>4 modules split from 179 KB tools.rs"]
  end

  subgraph L2["L2: Thin Composition Root (default-members)"]
    app["navicat-app<br/>bin: navicat-rs · --selftest + eframe::App"]
  end

  domain --> ui_kit
  domain --> infra_db
  domain --> infra_storage
  domain --> ui_workspace
  domain --> ui_tools

  ui_kit --> ui_workspace
  ui_kit --> ui_tools
  ui_kit --> app

  infra_db --> app
  infra_storage --> app
  ui_workspace --> app
  ui_tools --> app
```

| Layer / Crate | Isolated heavy deps or decoupling boundary | Direct benefit |
|---|---|---|
| `crates/navicat-domain` | Data models, `DbEngine` trait, SQL/file helpers, `WorkspaceState`, `UiDrawCtx`; zero DB/GUI heavy deps | Breaks the `NavicatApp <-> ui` cycle and emits `.rmeta` fast to unlock downstream parallelism |
| `crates/navicat-ui-kit` | 6 themes, shared widgets, `include_bytes!` embedding the multi-MB `NotoSansSC-Regular.ttf` font | Freezes the large font blob so routine business/UI edits never re-bundle it into object files or incremental caches |
| `crates/navicat-infra-db` | `rusqlite` (`bundled` SQLite3 C build), pure-Rust `postgres`, headless `run_selftest()` | Isolates the C build; enables headless `cargo test -p navicat-infra-db` in parallel with UI crates |
| `crates/navicat-infra-storage` | Atomic JSON config store, CSV/file helpers, `winapi` DPAPI under `[target.'cfg(windows)'.dependencies]` | Keeps Windows-only deps out of Linux Docker and macOS CI dependency graphs |
| `crates/navicat-ui-workspace` | Object tree, data grid, SQL query editor, table designer, ER diagram, query builder (pure `egui`) | Pure UI crate decoupled from DB drivers and tools; edits stay tightly scoped |
| `crates/navicat-ui-tools` | Split from the legacy 179 KB / 4,442-line `tools.rs` into 4 modules: data flow, governance, analytics, ops/AI (pure `egui`) | Eliminates the single-file hotspot and compiles in parallel with `navicat-ui-workspace` and infra crates |
| `crates/navicat-app` (package & bin: `navicat-rs`) | Thin composition root, `--selftest` entry, `eframe::App` shell | Keeps `Dockerfile` (`--selftest`) and CI zero-change compatible |

**Incremental & cross-platform build wins**

- **Scoped rebuilds**: editing `navicat-ui-workspace` or `navicat-ui-tools` never recompiles `rusqlite`'s C sources, `postgres`, or re-embeds `NotoSansSC-Regular.ttf`.
- **Wide DAG fan-out**: once `navicat-domain` emits `.rmeta`, `navicat-infra-db`, `navicat-infra-storage`, `navicat-ui-kit`, `navicat-ui-workspace`, and `navicat-ui-tools` compile in parallel.
- **Cleaner cross-platform builds**: `winapi` DPAPI only resolves on `cfg(windows)` for slimmer Linux Docker and macOS CI builds, while `default-members` keeps `cargo build` / `cargo run` effortless.
- **Tiered profiles**: fast debug links (`debug = "line-tables-only"`) with responsive `opt-level = 2` deps in dev, `[profile.release-fast]` for quick checks, and `thin LTO` in `[profile.release]`.

## GUI

- **Pure Rust + egui/eframe**: single-file exe, no WebView, double-click to run; embedded CJK fonts, no missing-glyph boxes.
- **Three-region layout**: menu bar / toolbar / tab bar / left connection & object tree / right feature pages / status bar.
- **Object tree**: connection → tables / views / backups / models / users; zoomable (`- 100% +`, `Ctrl+wheel`, settings slider), collapsible groups.
- **Multi-tab**: tables, queries, design, ER, builder and tool pages open in parallel tabs.
- **Multi-theme**: switch via `View → Theme` or `Settings → Theme`, choice persisted.

## Supported Platforms

| Platform | Status | Notes |
|---|---|---|
| Windows x64 | ✅ built/verified | MSVC toolchain recommended; prebuilt exe & zip in Releases |
| macOS (Intel / Apple Silicon) | ✅ CI build (universal) | Universal binary produced by `release.yml` (ad-hoc signed) |
| Linux (X11 / Wayland) | ✅ CI build | x64 archive produced by `release.yml` on `ubuntu-22.04` (glibc 2.35; needs GUI deps) |

## Build

Requires Rust **1.89+** (stable recommended, `edition = "2021"`).

```bash
cargo build --release
```

### Windows (MSVC)

```powershell
# Requires Visual Studio Build Tools (C++ and Windows SDK)
cargo build --release
```

### macOS

```bash
xcode-select --install   # maybe needed first
cargo build --release
```

### Linux (Debian/Ubuntu)

```bash
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

## Prebuilt / Cross-Platform Artifacts

- **Releases**: <https://github.com/shuying-code/navicat-rs/releases> (Windows x64 exe/zip, macOS universal tar.gz, Linux x64 tar.gz).
- **Unified release workflow**: `.github/workflows/release.yml` (`Release Build`) supports manual dispatch and `vXX.XX.XX` tags, auto-increments tags, builds Windows (`windows-latest`) / macOS universal (`macos-latest`) / Linux x64 (`ubuntu-22.04`, glibc 2.35) artifacts plus the GHCR image, generates `SHA256SUMS.txt`, and publishes to Releases.
- **Container image (GHCR)**:

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## Usage

```bash
navicat-rs              # launch the GUI
navicat-rs --selftest   # headless self-test (SQLite engine + key features, 22 checks)
```

On first launch it auto-creates a "Sample Database (SQLite)" (4 tables + 1 view + demo data). Double-click a table in the object tree to browse; the top toolbar opens query / table design / ER / query builder / transfer / import / export / backup / monitor / charts / profiling / AI and all other pages.

## Configuration

Theme, auto-commit, delete confirmation, tree zoom, connections, and history are persisted in the local JSON config file (see "Workspace & Data Directories"). Corrupted or out-of-range values are automatically sanitized on startup.

**Environment variables (optional)**:

| Variable | Description |
|---|---|
| `NAVICAT_RS_THEME` | Theme at startup: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` opens sample queries and tables; `all` opens all feature pages (for screenshots/acceptance) |
| `NAVICAT_RS_TAB` | With demo, switch to the tab whose title contains this substring |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | OS standard config directory variables |

## Workspace & Data Directories

Config and state (connections, history, favorites, theme, settings) are stored in each platform's user config directory:

| Platform | Config file path |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` or `~/.config/navicat-rs/navicat-rs.json` |

Default export & backup directory: `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` on Windows).

### Security & low-end devices

- **Connection passwords**: encrypted with **DPAPI** on Windows; on macOS / Linux the config dir/file is tightened to current-user-only (`0700` dir / `0600` file, not faked as encrypted); config writes go through a temp file + atomic replace (preserving `.json.corrupt` on parse error). A per-connection "Save password" switch is provided.
- **No injection via export**: CSV export neutralizes `= / + / - / @` formula prefixes; HTML reports escape titles and cells against XSS.
- **PostgreSQL boundary**: SSL/TLS and SSH tunneling are not compiled/implemented yet, so enabling them **explicitly rejects the connection** instead of silently sending plaintext; plain connections are for localhost/private networks.
- **Low-end / older devices**: initial window 960×540 with minimum 760×440 (fits 1024×600 screens); table paging (10–5000 rows per page, default 200); query results render in batches (200 per batch, 5000 max in UI, export stays full); Release uses thin-LTO + `strip` for a smaller binary.

## API / CLI & Backend Overview

### Database backends

| Engine | Status |
|---|---|
| SQLite | **Fully real**: connection, query, CRUD, DDL, scripts, foreign keys, PRAGMA (`rusqlite` bundled, cross-platform) |
| PostgreSQL | **Real network protocol**: connection test + real queries (pure Rust `postgres` driver; SSL/TLS and SSH tunneling are not implemented yet and are explicitly rejected when enabled) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / Dameng / ODBC | Connection config + offline demo schema (UI/workflow complete; driver layer abstracted, can be added per `crates/navicat-infra-db/src/realdb.rs`) |

### CLI arguments

| Argument | Description |
|---|---|
| (none) | Launch the GUI |
| `--selftest` | Headless self-test, prints `[PASS]/[FAIL]` and returns an exit code (0 = all pass) |

## Project Structure

The repository is organized as a **7-Crate parallel Cargo Workspace**:

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Domain: model, DbEngine trait, SQL/fs helpers, WorkspaceState
│   ├── navicat-ui-kit/         UI kit: themes, CJK font loader, shared widgets
│   ├── navicat-infra-db/       Infra (DB): SQLite engine (db.rs), PostgreSQL driver (realdb.rs), selftest.rs
│   ├── navicat-infra-storage/  Infra (Storage): config store, DPAPI/permissions secrets, atomic fsutil
│   ├── navicat-ui-workspace/   Workspace UI: tree / table / query / designer / ER / query builder
│   ├── navicat-ui-tools/       Tools UI: analytics / data flow / governance / ops & AI
│   └── navicat-app/            Entry point (package/bin: navicat-rs): main.rs & services.rs
├── assets/                     Embedded NotoSansSC font and screenshots
├── docs/                       Manuals, reverse-engineering reports, architecture, verification & notes
├── .github/workflows/          Unified release workflow (release.yml) & issue templates
├── Dockerfile                  Container image build
└── CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / LICENSE
```

## Verification

- `--selftest` covers engine and key features: **22 checks, all pass**.
- `cargo test` unit tests cover security boundaries (atomic config writes, query row limits, backup/restore, CSV formula neutralization, HTML XSS escaping, JSON batch rollback, script transaction rollback, credential round-trip).
- 6 themes screenshot-checked for readability of body / bold titles / headers / button text (`assets/themes.png`).
- Unified `release.yml` workflow builds Windows / macOS universal / Linux x64 artifacts and GHCR image.

## FAQ

**Q: Do I need a Navicat account or license?** No. The app opens straight to the main UI; no login / activation / trial prompts.

**Q: Where is the data stored?** See "Workspace & Data Directories"; Windows `%APPDATA%\navicat-rs\navicat-rs.json`; the database itself is your connected SQLite file.

**Q: Why is the macOS binary built in CI?** This machine is Windows; the macOS universal binary is produced by GitHub Actions `macos-latest` (see `.github/workflows/release.yml`).

**Q: Can a non-SQLite engine really connect?** SQLite is fully real and PostgreSQL uses the real network protocol; the others are connection config + offline demo DB, extendable per `crates/navicat-infra-db/src/realdb.rs`.

## Feedback (Issues)

Use GitHub Issues: <https://github.com/shuying-code/navicat-rs/issues/new/choose>. Please read the **[feedback guide](docs/FEEDBACK.md)** first. Maintainers usually triage issues once per week.

## Changelog Summary

- **7-Crate parallel Workspace (`v0.2.0`)**: split into `navicat-domain`, `navicat-ui-kit`, `navicat-infra-db`, `navicat-infra-storage`, `navicat-ui-workspace`, `navicat-ui-tools`, `navicat-app` for parallel builds and clear DDD boundaries.
- **Unified release workflow**: single `.github/workflows/release.yml` (`Release Build`) with auto-incremented `vXX.XX.XX` tags, Windows / macOS universal / Linux x64 artifacts, `SHA256SUMS.txt`, and GHCR image.
- **Chinese line comments**: annotated source files for easier reading and maintenance.
- **Security & hardening**: DPAPI on Windows, `0700`/`0600` on Unix, atomic config writes, CSV formula neutralization, HTML XSS escaping, transaction rollback, and 5000-row UI cap.
- See [CHANGELOG.md](CHANGELOG.md) and [docs/06_十次迭代记录.md](docs/06_十次迭代记录.md).

## Documentation

| File | Description |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) | Chinese user manual |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Reverse-engineering report |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Feature matrix & business logic |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Removal of pay/license gating |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Rust architecture & module mapping |
| [docs/05_验收报告.md](docs/05_验收报告.md) | Verification report |
| [docs/06_十次迭代记录.md](docs/06_十次迭代记录.md) | Iteration log |
| [docs/07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Coverage & gap list |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback guide |
| [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) | v0.1.0 release notes |
| [docs/README.md](docs/README.md) | Documentation index |
| [CHANGELOG.md](CHANGELOG.md) | Changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contributing guide |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |

## License

[MIT](LICENSE)

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ Back to Top</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More by @shuying-code</a>
  </p>
</div>
