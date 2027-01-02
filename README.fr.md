<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>Client desktop multiplateforme en binaire unique pour la gestion de bases de données · Rust + egui/eframe · Zéro WebView</b><br />
  Interface et workflows inspirés de Navicat Premium 18 — multimoteur, 6 thèmes à fort contraste et toutes les fonctions locales gratuites et ouvertes.</p>

  <p>🌐 <b>Language</b> : <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.89%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Points forts</b></a> ·
    <a href="#preview"><b>Aperçu</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#quick-start"><b>Démarrage rapide</b></a> ·
    <a href="#features"><b>Fonctions et limites</b></a> ·
    <a href="#config"><b>Sécurité et config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Retours</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 Télécharger la dernière version</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Ouvrir une Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manuel utilisateur</a> ·
    <a href="CHANGELOG.md">📜 Journal des modifications</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sommaire</kbd></summary>
  <ul>
  <li><a href="#highlights">Points forts</a></li>
  <li><a href="#preview">Aperçu</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#quick-start">Démarrage rapide</a></li>
  <li><a href="#features">Fonctions et limites</a></li>
  <li><a href="#config">Sécurité et config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Retours</a></li>
  <li><a href="#contributors-trends">Contributeurs et tendances</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Toutes les fonctions gratuites et ouvertes**  
> Ce projet est une implémentation indépendante sans connexion cloud, sans compte, sans abonnement, sans période d'essai ni télémétrie. **Toutes les fonctionnalités locales de gestion de bases de données sont accessibles à tous sans condition.**

---

<a id="highlights"></a>

## ✨ Points forts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 Binaire unique · Zéro WebView</h3>
      <p>Développé en Rust pur + <code>egui/eframe</code>, prêt à lancer sans runtime externe. Police <code>NotoSansSC-Regular.ttf</code> intégrée pour éviter les glyphes manquants ; fluide même sur petits écrans (1024×600) et machines modestes.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ Multimoteur et workflow complet</h3>
      <p>SQLite entièrement natif (bundled) et vrai protocole réseau PostgreSQL ; édition en ligne paginée, arbre de plan Explain, diagrammes ER, générateur visuel de requêtes, synchronisation de modèles, pompe de données et rapports.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 thèmes à fort contraste</h3>
      <p>Thèmes intégrés Clair / Sombre / Minuit / Forêt / Sable / Graphite. Dans chaque thème, le texte courant, les titres en gras, les en-têtes de tableaux et les boutons respectent le contraste et sont mémorisés.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Sécurité des identifiants et anti-injection</h3>
      <p>Chiffrement des mots de passe via <b>DPAPI</b> sous Windows et isolation des permissions <code>0700</code>/<code>0600</code> sous macOS/Linux ; écriture atomique de la config ; neutralisation des formules CSV et échappement XSS HTML.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Aperçu de l'interface

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="Écran d'accueil de navicat-rs" />
      <br /><sub><b>Accueil et espace de travail</b> · Multi-onglets / zoom de l'arbre / groupes repliables</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="6 thèmes à fort contraste de navicat-rs" />
      <br /><sub><b>6 thèmes à fort contraste</b> · Clair / Sombre / Minuit / Forêt / Sable / Graphite</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Architecture

**Architecture DDD en 4 couches et Cargo Workspace parallèle de 7 crates**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · Racine de composition / coque fenêtre / HostServices)"]
    UIW["navicat-ui-workspace (Arbre d'objets / grille / SQL / concepteur / diagramme ER)"]
    UIT["navicat-ui-tools (Transfert / gouvernance / analytique / opérations et IA)"]
    KIT["navicat-ui-kit (6 thèmes / police intégrée / widgets communs)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (JSON atomique / DPAPI / utilitaires fichiers)"]
    DOM["navicat-domain (Modèles / trait DbEngine / outils SQL / WorkspaceState)"]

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

### Aperçu de la stack technique

| Couche / Catégorie | Technologie / Notes |
|---|---|
| Framework GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, sans WebView) |
| Polices et ressources | `assets/NotoSansSC-Regular.ttf` intégrée (aucun caractère manquant multiplateforme) |
| Pilotes BDD | `rusqlite 0.31` (`bundled` + `backup`, SQLite) ; `postgres 0.19` (protocole PostgreSQL en Rust pur) |
| Protection des identifiants | `winapi 0.3` (Windows DPAPI) ; macOS / Linux dossier `0700` / fichier `0600` |
| Sérialisation et données | `serde` / `serde_json` / `csv` / `base64` |
| Image conteneur | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, `--selftest` intégré) |
| Build release | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 Voir les gains du découpage en 7 crates et l'arborescence</b></summary>

| Couche / Crate | Dépendances lourdes isolées / frontière de découplage | Gain direct |
|---|---|---|
| `crates/navicat-domain` | Modèles de données, trait `DbEngine`, outils SQL/fichiers, `WorkspaceState`, `UiDrawCtx` | Supprime la dépendance circulaire `NavicatApp <-> ui` ; `.rmeta` rapide |
| `crates/navicat-ui-kit` | 6 thèmes, widgets communs, police de plusieurs Mo intégrée via `include_bytes!` | Fige le gros bloc de police pour éviter son reconditionnement quotidien |
| `crates/navicat-infra-db` | `rusqlite` (compilation C bundled), `postgres` pur Rust, `run_selftest()` headless | Isole le coût de compilation C ; permet `cargo test -p navicat-infra-db` sans GUI |
| `crates/navicat-infra-storage` | Config JSON atomique, utilitaires CSV/fichiers, `cfg(windows)` `winapi` DPAPI | Évite aux CI Linux/macOS le poids des dépendances Windows |
| `crates/navicat-ui-workspace` | Arbre d'objets, grille, éditeur SQL, concepteur de tables, ER, générateur de requêtes | `egui` pur, découplé des pilotes et outils |
| `crates/navicat-ui-tools` | Découpé en 4 sous-modules : transfert, gouvernance, analytique, ops/IA | Supprime l'ancien goulot de 179 Ko ; compilation parallèle en 4 voies |
| `crates/navicat-app` | Racine de composition fine, entrée `--selftest`, coque `eframe::App` | Garde `Dockerfile` et CI compatibles sans changement |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Domaine : model / engine / sql / fs / state
│   ├── navicat-ui-kit/         Socle UI : theme / fonts / widgets
│   ├── navicat-infra-db/       Bases : SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  Stockage : store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   UI espace de travail : arbre / grille / SQL / concepteur / ER / builder
│   ├── navicat-ui-tools/       UI outils : analytique / transfert / gouvernance / ops et IA
│   └── navicat-app/            Point d'entrée (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf et captures d'écran
├── docs/                       Manuel, analyse, matrice, architecture, recette et notes
├── .github/workflows/          Workflow unifié de release (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 Plateformes supportées

| Plateforme | Statut | Notes |
|---|---|---|
| Windows x64 | ✅ Compilé et vérifié | Toolchain MSVC recommandée ; binaire précompilé et zip dans Releases |
| macOS (Intel / Apple Silicon) | ✅ Compilé en CI (universal) | Binaire universel produit par `release.yml` (signature ad-hoc) |
| Linux (X11 / Wayland) | ✅ Compilé en CI | Archive x64 produite sur `ubuntu-22.04` par `release.yml` (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 Démarrage rapide

```bash
# Exécution directe
navicat-rs              # Lance la GUI (crée une base SQLite d'exemple au 1er démarrage : 4 tables + 1 vue)
navicat-rs --selftest   # Autotest headless (moteur SQLite + fonctions clés, 22 contrôles)

# Image conteneur (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### Compiler depuis les sources (Rust 1.89+)

```bash
# Windows (MSVC requiert Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> Binaires précompilés : [Releases](https://github.com/shuying-code/navicat-rs/releases) (avec `SHA256SUMS.txt`).

---

<a id="features"></a>

## 📖 Fonctions et limites

- **Tables de données** : pagination (10–5000 lignes/page, défaut 200), filtrage, édition en ligne, ajout/suppression de lignes, tri par clic sur en-tête et export complet.
- **Requêtes SQL** : exécution multi-instructions, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, grilles de résultats multiples (200 lignes/lot, max 5000), arbre de plan Explain, formatage SQL, plan/suggestions de refactoring et historique.
- **Conception et modélisation** : concepteur de tables (édition de colonnes → DDL), diagrammes ER, générateur de requêtes, concepteur de modèles (conceptuel/logique/physique · rétro-ingénierie · diff · synchro).
- **Transfert de données** : transfert (mappage de colonnes + WHERE), synchro données/structure, assistant d'import (CSV/JSON/SQL), assistant d'export (CSV/JSON/SQL/HTML) et pompe de données.
- **Opérations et bonus** : sauvegarde/restauration (y compris `VACUUM INTO` en mémoire), moniteur serveur, profilage, analyse de schéma, générateur de données, masquage, graphiques, dictionnaire de données, rapports, gestion d'objets, recherche globale dans les colonnes, assistant IA, automatisation/tâches planifiées et extraits de code.
- **Volontairement non implémenté** : synchronisation cloud, collaboration d'équipe, automatisation cloud et rapports cloud nécessitant un compte ou un paiement.

### Statut de support des moteurs de BDD

| Moteur | Statut |
|---|---|
| SQLite | **Entièrement natif** : connexion, requêtes, CRUD, DDL, scripts, clés étrangères, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **Vrai protocole réseau** : test de connexion + requêtes réelles (`postgres` pur Rust ; SSL/TLS et tunnels SSH non implémentés, explicitement refusés si activés) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | Config de connexion + schéma de démo hors ligne (extensible via `crates/navicat-infra-db/src/realdb.rs`) |

---

<a id="config"></a>

## ⚙️ Sécurité et configuration

| Plateforme | Chemin du fichier de configuration |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` ou `~/.config/navicat-rs/navicat-rs.json` |

Le répertoire par défaut d'export et de sauvegarde est `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` sous Windows).

<details>
<summary><b>Variables d'environnement, limites de sécurité et optimisation légères</b></summary>

| Variable | Description |
|---|---|
| `NAVICAT_RS_THEME` | Thème au démarrage : `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` ouvre la requête et la table d'exemple ; `all` ouvre toutes les pages |
| `NAVICAT_RS_TAB` | Avec demo, active l'onglet dont le titre contient cette sous-chaîne |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | Variables système standard pour localiser le dossier de config |

- **Protection des identifiants** : DPAPI sous Windows ; dossier `0700` / fichier `0600` sous macOS / Linux ; écriture via fichier temporaire + remplacement atomique (un fichier corrompu est conservé en `.json.corrupt`).
- **Anti-injection** : l'export CSV neutralise les préfixes de formule `= / + / - / @` ; les rapports HTML échappent la sortie contre XSS.
- **Limite de sécurité PostgreSQL** : SSL/TLS et tunnels SSH ne sont pas implémentés ; leur activation refuse explicitement la connexion au lieu de basculer silencieusement en clair.
- **Machines modestes** : fenêtre initiale 960×540, minimale 760×440 (adaptée au 1024×600) ; Release active thin-LTO + `strip`.
- **Vérification** : les 22 tests `--selftest` passent ; les tests unitaires couvrent l'écriture atomique, les limites de lignes, sauvegarde/restauration, protection CSV/HTML, rollback et aller-retour des identifiants.

</details>

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><b>Faut-il un compte ou une licence Navicat ?</b></summary>
Non. L'application ouvre directement l'espace de travail principal sans connexion, activation ni message d'essai.
</details>

<details>
<summary><b>Pourquoi le binaire macOS est-il compilé en CI ?</b></summary>
La machine principale étant sous Windows, le binaire universel macOS est produit par `macos-latest` sur GitHub Actions (voir `.github/workflows/release.yml`).
</details>

<details>
<summary><b>Les moteurs autres que SQLite se connectent-ils vraiment ?</b></summary>
Actuellement SQLite est entièrement natif et PostgreSQL utilise le vrai protocole réseau ; les autres moteurs proposent configuration + démo hors ligne et peuvent être étendus dans `crates/navicat-infra-db/src/realdb.rs`.
</details>

<details>
<summary><b>Le texte est-il peu lisible en thème sombre ?</b></summary>
Corrigé : sur tous les thèmes, le texte, les titres gras, les en-têtes et les libellés de boutons sont ajustés selon le contraste. Si un défaut persiste, signalez-le avec une capture d'écran.
</details>

---

<a id="docs"></a>

## 📚 Documentation et licence

<details>
<summary><b>Déplier l'index complet de la documentation</b></summary>

| Fichier | Contenu |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Manuel utilisateur complet (ZH / EN) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Extraction du paquet, stack technique et inventaire (ZH) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Matrice domaines fonctionnels → statut d'implémentation (ZH) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Vérification de l'ouverture de toutes les fonctions (ZH) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Structure du projet et correspondance des modules (ZH) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Recette, itérations et écarts (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | Guide de retours, notes de version et index |

</details>

> Ce projet est une implémentation indépendante d'interface et de workflows. Il n'inclut ni n'invoque aucun binaire ou licence de logiciel commercial tiers. « Toutes les fonctions gratuites et ouvertes » signifie que ce dépôt n'impose aucune restriction de licence ou de droits.

<a id="community"></a>

## 🤝 Contribution et retours

Signalez vos bugs ou idées sur [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) (traitement généralement hebdomadaire). Merci de lire le [guide de retours](docs/FEEDBACK.md) avant de publier.

- 📜 [Journal](CHANGELOG.md) · 🤝 [Contribuer](CONTRIBUTING.md) · 🔐 [Sécurité](SECURITY.md) · ⚖️ [Code de conduite](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributeurs et tendances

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
  <p>⭐ Si <b>navicat-rs</b> vous est utile, pensez à laisser une Star pour soutenir le développement open source !</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Autres projets open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Retour en haut</a>)</p>
