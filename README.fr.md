<p align="center">🌐 <b>Langue</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

Client de bureau **multiplateforme en un seul fichier** de gestion de bases de données écrit en **Rust + egui/eframe** (UI et flux inspirés de Navicat Premium 18).
**Toutes les fonctionnalités sont gratuites et ouvertes : sans connexion, essai ni restriction de licence.**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> Implémentation indépendante **local-first** : sans cloud, connexion, abonnement, essai ni télémétrie.

![Bienvenue](assets/screenshot-welcome.png)

---

## Pourquoi navicat-rs (pourquoi « sans limites »)

Les restrictions payantes de Navicat concernent principalement le **cloud / l'abonnement**. Cet outil ne couvre que la gestion **locale** de bases de données, sans compte ni quota.

- **Fichier unique sans WebView** : Rust pur + `egui/eframe` avec police CJK embarquée.
- **Workspace parallèle de 7 crates** : découpé selon une architecture DDD en 4 couches.

---

## Fonctionnalités

Tables (pagination, filtres, édition en ligne, tri, export), requêtes SQL (Explain, formatage, historique), concepteur de tables, diagramme ER, générateur de requêtes, modélisation, transfert/synchro, import/export, sauvegarde (`VACUUM INTO`), monitoring, profilage, génération et masquage de données, graphiques, rapports, assistant IA, automatisation et **6 thèmes**.

## Pile technique et architecture

| Couche | Technologie |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, sans WebView) |
| Pilotes BDD | `rusqlite 0.31` (SQLite `bundled` + `backup`) ; `postgres 0.19` |
| Identifiants | `winapi 0.3` (Windows DPAPI) ; permissions `0700`/`0600` sur macOS / Linux |
| Compilation | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace / navicat-ui-tools / navicat-ui-kit
  ├── navicat-infra-db / navicat-infra-storage
  └── navicat-domain
```

### Pourquoi découper en Crates — parallélisme multi-crate Cargo Workspace

**Pourquoi le parallélisme multi-crate Cargo Workspace (le plus courant et rentable)**

L'unité de concurrence et de cache incrémental de Cargo est le **Crate** (et non chaque fichier `.rs`). Dans un crate unique, la vérification de types et le borrow checker s'exécutent sur un seul thread, et la moindre modification recompile tout le crate. Avec un Workspace en DAG large et plat, les crates aval compilent en **parallèle** dès que les métadonnées `.rmeta` en amont sont émises (sans attendre la génération de code LLVM). Combiné à `default-members = ["crates/navicat-app"]`, `[target.'cfg(...)'.dependencies]` et des profils hiérarchisés (`[profile.dev]` avec `debug = "line-tables-only"` et deps en `opt-level = 2`, `[profile.release-fast]`, `[profile.release]` avec `lto = "thin"`), le gain de build est maximal.

**Pourquoi `navicat-rs` est découpé en ces 7 crates exacts**

Cela remplace l'ancien monolithe de 509 Ko qui mêlait la compilation C de `rusqlite` (`bundled`), `postgres`, `winapi` DPAPI, `tools.rs` (179 Ko / 4 442 lignes), plusieurs Mo de police embarquée et le cycle `NavicatApp <-> ui` :

```mermaid
flowchart BT
  subgraph L0["L0: Domaine pur et base de police figée"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>.rmeta rapide"]
    ui_kit["navicat-ui-kit<br/>6 thèmes + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: Couche parallèle multicœur à 4 voies"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>arbre / grille / SQL / ER / concepteur"]
    ui_tools["navicat-ui-tools<br/>4 modules issus de tools.rs (179 Ko)"]
  end

  subgraph L2["L2: Composition root fin (default-members)"]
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

| Couche / Crate | Dépendance lourde isolée ou frontière | Bénéfice direct |
|---|---|---|
| `crates/navicat-domain` | Modèles, trait `DbEngine`, outils SQL/fichiers, `WorkspaceState`, `UiDrawCtx` (zéro dep lourde BDD/GUI) | Casse le cycle `NavicatApp <-> ui` et émet vite `.rmeta` pour paralléliser la suite |
| `crates/navicat-ui-kit` | 6 thèmes, widgets partagés, `include_bytes!` intégrant `NotoSansSC-Regular.ttf` (plusieurs Mo) | Gèle le blob de police : les modifs métier/UI courantes ne le réembarquent plus dans le cache |
| `crates/navicat-infra-db` | `rusqlite` (build C `bundled` de SQLite3), `postgres` pur Rust, `run_selftest()` headless | Isole le build C et permet `cargo test -p navicat-infra-db` sans GUI en parallèle de l'UI |
| `crates/navicat-infra-storage` | Stockage JSON atomique, utilitaires CSV/fichiers, `winapi` DPAPI sous `[target.'cfg(windows)'.dependencies]` | Exclut les deps Windows des builds Linux Docker et macOS CI |
| `crates/navicat-ui-workspace` | Arbre d'objets, grille, éditeur SQL, concepteur de tables, diagramme ER, générateur de requêtes (`egui` pur) | Découplé des pilotes et outils ; portée des recompilations réduite |
| `crates/navicat-ui-tools` | Issu de l'ancien `tools.rs` (179 Ko / 4 442 lignes), scindé en 4 modules : flux de données, gouvernance, analytique, ops/IA (`egui` pur) | Supprime le point chaud mono-fichier et compile en parallèle |
| `crates/navicat-app` (package & bin : `navicat-rs`) | Composition root fin, entrée `--selftest`, shell `eframe::App` | Garde `Dockerfile` (`--selftest`) et la CI compatibles sans changement |

**Gains incrémentaux et multiplateformes**

- **Recompilations ciblées** : modifier `navicat-ui-workspace` ou `navicat-ui-tools` ne recompile ni le C de `rusqlite`, ni `postgres`, ni `NotoSansSC-Regular.ttf`.
- **Parallélisme DAG large** : dès le `.rmeta` de `navicat-domain`, les 5 crates intermédiaires compilent simultanément.
- **Graphe multiplateforme propre** : `winapi` DPAPI ne s'applique qu'à `cfg(windows)`, et `default-members` garde `cargo build` transparent.
- **Profils étagés** : `debug = "line-tables-only"` et deps `opt-level = 2` en dev, `[profile.release-fast]` pour vérifier vite, `thin LTO` en `[profile.release]`.

## GUI

Rust pur + `egui/eframe`, mise en page en trois zones, arbre d'objets zoomable, multi-onglets et 6 thèmes contrastés.

## Plateformes prises en charge

| Plateforme | État | Notes |
|---|---|---|
| Windows x64 | ✅ vérifié | MSVC recommandé ; exe/zip dans Releases |
| macOS (Intel / Apple Silicon) | ✅ CI (universal) | Généré par `release.yml` |
| Linux (X11 / Wayland) | ✅ CI | `release.yml` (`ubuntu-22.04`, x64) |

## Compilation

Nécessite Rust **1.89+** (`edition = "2021"`).

```bash
cargo build --release
```

## Artefacts précompilés / multiplateformes

- **Releases** : <https://github.com/shuying-code/navicat-rs/releases>
- **Workflow unifié** : `.github/workflows/release.yml` (`Release Build`) — déclenchement manuel et tags `vXX.XX.XX`, Windows / macOS universal / Linux x64, `SHA256SUMS.txt` et image GHCR.

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## Utilisation

```bash
navicat-rs              # lancer la GUI
navicat-rs --selftest   # auto-test sans GUI (22 vérifications)
```

## Configuration

| Variable | Description |
|---|---|
| `NAVICAT_RS_THEME` | Thème : `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` ouvre les exemples ; `all` ouvre tous les onglets |
| `NAVICAT_RS_TAB` | Active l'onglet contenant cette sous-chaîne |

## Espace de travail et données

| Plateforme | Chemin de configuration |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` ou `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI et moteurs de base de données

- **SQLite** : réel complet (`rusqlite` bundled).
- **PostgreSQL** : protocole réseau réel (TLS/SSH refusés explicitement tant que non implémentés).
- **Autres moteurs** : config + schéma démo hors ligne (extensible via `crates/navicat-infra-db/src/realdb.rs`).

## Structure du projet

**Cargo Workspace parallèle de 7 crates** : `crates/navicat-domain`, `crates/navicat-ui-kit`, `crates/navicat-infra-db`, `crates/navicat-infra-storage`, `crates/navicat-ui-workspace`, `crates/navicat-ui-tools`, `crates/navicat-app` (`assets/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Vérification

`--selftest` (22 tests réussis), `cargo test` (sécurité), vérification de lisibilité des 6 thèmes (`assets/themes.png`).

## FAQ

**Faut-il un compte Navicat ?** Non. **Où est compilé macOS ?** Sur `macos-latest` via `.github/workflows/release.yml`.

## Retour d'information (Issues)

<https://github.com/shuying-code/navicat-rs/issues/new/choose> (voir **[le guide](docs/FEEDBACK.md)**). Traitement habituel **une fois par semaine**.

## Résumé des mises à jour

- **Workspace de 7 crates (v0.2.0)**, **`.github/workflows/release.yml`** unifié, commentaires en chinois ligne par ligne et durcissement sécurité (DPAPI, écriture atomique, anti-injection). Voir [CHANGELOG.md](CHANGELOG.md).

## Documentation

| Fichier | Description |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manuel utilisateur (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manuel utilisateur (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de feedback |
| [docs/README.md](docs/README.md) | Index de documentation |
| [CHANGELOG.md](CHANGELOG.md) | Journal des changements |

## Licence

[MIT](LICENSE)
