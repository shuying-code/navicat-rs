<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>クロスプラットフォーム単一バイナリのデータベース管理デスクトップクライアント · Rust + egui/eframe · ゼロ WebView</b><br />
  UI とワークフローは Navicat Premium 18 を参考 — マルチエンジン、6 種の高コントラストテーマ、全ローカル機能を無料公開。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?style=flat-square&display_name=tag&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.89%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>主な特徴</b></a> ·
    <a href="#preview"><b>プレビュー</b></a> ·
    <a href="#architecture"><b>アーキテクチャ</b></a> ·
    <a href="#quick-start"><b>クイックスタート</b></a> ·
    <a href="#features"><b>機能と範囲</b></a> ·
    <a href="#config"><b>セキュリティと設定</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>フィードバック</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 最新版をダウンロード</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Issue を作成</a> ·
    <a href="docs/用户操作手册.md">📖 ユーザーマニュアル</a> ·
    <a href="CHANGELOG.md">📜 変更履歴</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目次</kbd></summary>
  <ul>
  <li><a href="#highlights">主な特徴</a></li>
  <li><a href="#preview">プレビュー</a></li>
  <li><a href="#architecture">アーキテクチャ</a></li>
  <li><a href="#quick-start">クイックスタート</a></li>
  <li><a href="#features">機能と範囲</a></li>
  <li><a href="#config">セキュリティと設定</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">フィードバック</a></li>
  <li><a href="#contributors-trends">コントリビューターとトレンド</a></li>
  </ul>
</details>

---

> [!TIP]
> **ローカルファースト · 全機能を無料公開**  
> 本プロジェクトは独立した実装であり、クラウド接続、ログイン、サブスクリプション、試用期間、テレメトリを一切含みません。**すべてのローカルデータベース管理機能を誰でも無条件に利用できます。**

---

<a id="highlights"></a>

## ✨ 主な特徴

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 単一バイナリ · ゼロ WebView</h3>
      <p>純 Rust + <code>egui/eframe</code> で構築し、そのまま起動可能。<code>NotoSansSC-Regular.ttf</code> フォントを埋め込み文字化けを防止し、小型画面（1024×600）や低スペック端末でも軽快に動作します。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ マルチエンジンと完全なワークフロー</h3>
      <p>SQLite は完全ネイティブ対応（bundled）、PostgreSQL は実ネットワークプロトコル対応。ページング付きインライン編集、Explain 実行計画ツリー、ER 図、ビジュアルクエリビルダー、モデル同期、データポンプ、レポートを備えます。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 種の高コントラストテーマ</h3>
      <p>ライト / ダーク / ミッドナイト / フォレスト / サンド / グラファイトを内蔵。いずれのテーマでも本文、太字見出し、テーブルヘッダー、ボタン文字をコントラスト最適化して永続化します。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 認証情報保護とインジェクション対策</h3>
      <p>Windows では <b>DPAPI</b> で接続パスワードを暗号化し、macOS/Linux では <code>0700</code>/<code>0600</code> 権限で分離。設定ファイルはアトミック書き込み、CSV 数式無害化と HTML XSS エスケープも実装済みです。</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ 画面プレビュー

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="navicat-rs ウェルカム画面" />
      <br /><sub><b>ウェルカム画面とワークスペース</b> · マルチタブ / オブジェクトツリーの拡大縮小 / グループ折りたたみ</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="navicat-rs 6 種の高コントラストテーマ" />
      <br /><sub><b>6 種の高コントラストテーマ</b> · ライト / ダーク / ミッドナイト / フォレスト / サンド / グラファイト</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ アーキテクチャ設計

**DDD 4 層アーキテクチャ & 7-Crate 並列 Cargo Workspace**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · コンポジションルート / ウィンドウシェル / HostServices)"]
    UIW["navicat-ui-workspace (オブジェクトツリー / データグリッド / SQL クエリ / テーブル設計 / ER 図)"]
    UIT["navicat-ui-tools (データ移行 / ガバナンス / 分析 / 運用・AI)"]
    KIT["navicat-ui-kit (6 テーマ / 埋め込みフォント / 共通ウィジェット)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (アトミック JSON / DPAPI / ファイルユーティリティ)"]
    DOM["navicat-domain (モデル / DbEngine trait / SQL ツール / WorkspaceState)"]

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

### 技術スタック概要

| レイヤー / 分類 | 技術 / 説明 |
|---|---|
| GUI フレームワーク | `egui 0.29` / `eframe 0.29`（`glow` + `default_fonts`、WebView 不使用） |
| フォントとアセット | `assets/NotoSansSC-Regular.ttf` 埋め込み（クロスプラットフォームで文字化け防止） |
| DB ドライバー | `rusqlite 0.31`（`bundled` + `backup`、SQLite）；`postgres 0.19`（純 Rust PostgreSQL プロトコル） |
| 認証情報保護 | `winapi 0.3`（Windows DPAPI）；macOS / Linux ディレクトリ `0700` / ファイル `0600` 権限分離 |
| シリアライズとデータ | `serde` / `serde_json` / `csv` / `base64` |
| コンテナイメージ | `Dockerfile`（`rust:1-bookworm` + `debian:bookworm-slim`、`--selftest` 内蔵） |
| リリースビルド | Rust `1.89+`、`edition = "2021"`、thin-LTO、`strip = true` |

<details>
<summary><b>🧩 7-Crate ビルド分割のメリットとディレクトリ構成を展開</b></summary>

| レイヤー / Crate | 分離した重い依存や境界 | 直接的なメリット |
|---|---|---|
| `crates/navicat-domain` | データモデル、`DbEngine` trait、SQL/ファイルユーティリティ、`WorkspaceState`、`UiDrawCtx` | `NavicatApp <-> ui` の循環依存を解消し、高速に `.rmeta` を生成 |
| `crates/navicat-ui-kit` | 6 テーマ、共通ウィジェット、`include_bytes!` による数 MB フォント埋め込み | 大きなフォントデータを固定し、日常の変更で再パックを回避 |
| `crates/navicat-infra-db` | `rusqlite`（bundled C コンパイル）、純 Rust `postgres`、ヘッドレス `run_selftest()` | C コンパイル負荷を隔離し、GUI なしで `cargo test -p navicat-infra-db` を実行可能 |
| `crates/navicat-infra-storage` | アトミック JSON 設定、CSV/ファイルユーティリティ、`cfg(windows)` `winapi` DPAPI | Linux/macOS CI を Windows 依存の負荷から分離 |
| `crates/navicat-ui-workspace` | オブジェクトツリー、データグリッド、SQL エディタ、テーブル設計、ER 図、クエリビルダー | 純 `egui` でドライバーやツール群から疎結合化 |
| `crates/navicat-ui-tools` | 4 サブモジュールに分割：データ移行、ガバナンス、分析、運用/AI | 旧 179 KB 単一ファイルのボトルネックを解消し、4 並列コンパイル |
| `crates/navicat-app` | 薄いコンポジションルート、`--selftest` エントリ、`eframe::App` シェル | `Dockerfile` と CI を無変更で維持 |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         ドメイン層：model / engine / sql / fs / state
│   ├── navicat-ui-kit/         UI 基盤：theme / fonts / widgets
│   ├── navicat-infra-db/       データベース：SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  ストレージ：store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   ワークスペース UI：ツリー / グリッド / SQL / 設計 / ER / ビルダー
│   ├── navicat-ui-tools/       ツール UI：分析 / 移行 / ガバナンス / 運用・AI
│   └── navicat-app/            起動エントリ（package/bin: navicat-rs）
├── assets/                     NotoSansSC-Regular.ttf とプレビュー画像
├── docs/                       マニュアル、分析、機能マトリクス、構成図、検収・リリースノート
├── .github/workflows/          統合リリースワークフロー (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 対応プラットフォーム

| プラットフォーム | 状態 | 説明 |
|---|---|---|
| Windows x64 | ✅ ビルド・検証済み | MSVC ツールチェーン推奨；Release にビルド済み実行ファイルと zip を提供 |
| macOS（Intel / Apple Silicon） | ✅ CI ビルド（universal） | `release.yml` でユニバーサルバイナリを生成（ad-hoc 署名付き） |
| Linux（X11 / Wayland） | ✅ CI ビルド | `release.yml` が `ubuntu-22.04` 上で x64 アーカイブを生成（glibc 2.35） |

---

<a id="quick-start"></a>

## 🚀 クイックスタート

```bash
# 直接実行
navicat-rs              # GUI 起動（初回起動時にサンプル SQLite DB を自動作成：4 テーブル + 1 ビュー）
navicat-rs --selftest   # ヘッドレスセルフテスト（SQLite エンジン層 + 主要機能、22 項目）

# コンテナイメージ（GHCR）
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### ソースからビルド（Rust 1.89+）

```bash
# Windows（MSVC は Visual Studio Build Tools が必要）/ macOS（xcode-select --install）
cargo build --release

# Linux（Debian / Ubuntu）
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> ビルド済みバイナリのダウンロード：[Releases](https://github.com/shuying-code/navicat-rs/releases)（`SHA256SUMS.txt` 同梱）。

---

<a id="features"></a>

## 📖 機能と範囲

- **データテーブル**：ページング閲覧（10–5000 行/ページ、既定 200）、フィルタ、インライン編集、行の追加・削除、ヘッダークリックでのソート、全件エクスポート。
- **SQL クエリ**：複数ステートメント実行、<kbd>Ctrl</kbd>+<kbd>Enter</kbd>、複数結果グリッド（1 バッチ 200 行、最大 5000 行）、Explain 実行計画ツリー、SQL 整形、アウトライン/リファクタ提案、クエリ履歴。
- **設計とモデリング**：テーブル構造設計（カラム編集 → DDL）、ER 図、クエリビルダー、モデルデザイナー（概念/論理/物理 · リバースエンジニアリング · 比較 · 同期）。
- **データ移行**：データ転送（カラムマッピング + WHERE）、データ/構造同期、インポートウィザード（CSV/JSON/SQL）、エクスポートウィザード（CSV/JSON/SQL/HTML）、データポンプ。
- **運用・拡張**：バックアップ/復元（インメモリ DB の `VACUUM INTO` 含む）、サーバー監視、データプロファイリング、スキーマ分析、データ生成、データマスキング、チャート、データディクショナリ、レポート、オブジェクト管理、全テーブル横断検索、AI アシスタント、自動化/スケジュールタスク、コードスニペット。
- **意図的に未実装**：アカウントや課金が必要なクラウド同期 / チームコラボレーション / クラウド自動化 / クラウドレポート。

### データベースエンジン対応状況

| エンジン | 状態 |
|---|---|
| SQLite | **完全ネイティブ**：接続、クエリ、CRUD、DDL、スクリプト、外部キー、PRAGMA（`rusqlite` bundled） |
| PostgreSQL | **実ネットワークプロトコル**：接続テスト + 実クエリ（純 Rust `postgres`；SSL/TLS と SSH トンネルは未実装で、有効化時は明示的に拒否） |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | 接続設定 + オフラインデモ schema（`crates/navicat-infra-db/src/realdb.rs` で順次接続可能） |

---

<a id="config"></a>

## ⚙️ セキュリティと設定

| プラットフォーム | 設定ファイルパス |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` または `~/.config/navicat-rs/navicat-rs.json` |

既定のエクスポート・バックアップ先は `~/Documents/navicat-rs`（Windows は `%USERPROFILE%\Documents\navicat-rs`）です。

<details>
<summary><b>環境変数・セキュリティ境界・低スペック最適化の詳細を展開</b></summary>

| 変数 | 説明 |
|---|---|
| `NAVICAT_RS_THEME` | 起動テーマ：`light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` でサンプルクエリとテーブルを開く；`all` ですべての機能ページを開く |
| `NAVICAT_RS_TAB` | demo と併用し、タイトルに指定文字列を含むタブへ切り替え |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | OS 標準の設定ディレクトリ指定変数 |

- **認証情報保護**：Windows DPAPI；macOS / Linux ディレクトリ `0700` / ファイル `0600`；設定ファイルは一時ファイル + アトミック置換（破損時は `.json.corrupt` として保持）。
- **インジェクション対策**：CSV エクスポートで `= / + / - / @` の数式プレフィックスを自動無害化；HTML レポートは XSS 対策でエスケープ。
- **PostgreSQL セキュリティ境界**：SSL/TLS と SSH トンネルは未実装であり、有効時は平文フォールバックせず明示的に接続を拒否します。
- **低スペック最適化**：初期ウィンドウ 960×540、最小 760×440（1024×600 の小型画面に対応）；Release では thin-LTO + `strip` を有効化。
- **検収**：`--selftest` 22 項目すべて合格；単体テストでアトミック書き込み、行数上限、バックアップ/復元、CSV/HTML インジェクション対策、トランザクションロールバック、認証情報往復を検証。

</details>

---

<a id="faq"></a>

## ❓ よくある質問

<details>
<summary><b>Navicat アカウントやライセンスは必要ですか？</b></summary>
不要です。起動するとそのままメイン画面に入り、ログイン / アクティベーション / 試用期間の案内は一切ありません。
</details>

<details>
<summary><b>なぜ macOS バイナリは CI でビルドされるのですか？</b></summary>
主な開発環境が Windows のため、macOS ユニバーサルバイナリは GitHub Actions の `macos-latest` で生成しています（`.github/workflows/release.yml` 参照）。
</details>

<details>
<summary><b>SQLite 以外のエンジンに実際に接続できますか？</b></summary>
現在 SQLite は完全ネイティブ、PostgreSQL は実ネットワークプロトコル対応です。その他のエンジンは接続設定 + オフラインデモ DB となっており、`crates/navicat-infra-db/src/realdb.rs` で拡張できます。
</details>

<details>
<summary><b>ダークテーマで文字が見づらくありませんか？</b></summary>
修正済みです。すべてのテーマで本文、太字見出し、テーブルヘッダー、ボタン文字をコントラストに応じて描画しています。問題が残っている場合はスクリーンショットを添えてお知らせください。
</details>

---

<a id="docs"></a>

## 📚 ドキュメントとライセンス

<details>
<summary><b>完全なドキュメント一覧を展開</b></summary>

| ファイル | 内容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 完全なユーザー操作マニュアル（中 / 英） |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | パッケージ展開、技術スタック、機能一覧（中） |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | 機能領域 → 実装状況マトリクス（中） |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | 全機能開放の実装検証（中） |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | プロジェクト構造とモジュール対応（中） |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | 検収、イテレーション、ギャップ記録（中） |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | フィードバックガイド、リリースノート、ドキュメント索引 |

</details>

> 本プロジェクトは独立した UI・ワークフロー実装であり、第三者の商用ソフトウェアのバイナリやライセンスを含まず、呼び出しも行いません。「全機能を無料公開」とは本リポジトリ自身がいかなるライセンス制限や権限制限も設けていないことを意味します。

<a id="community"></a>

## 🤝 コントリビューションとフィードバック

不具合や要望は [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) へお寄せください（通常、週 1 回まとめて対応します）。投稿前に [フィードバックガイド](docs/FEEDBACK.md) をご覧ください。

- 📜 [変更履歴](CHANGELOG.md) · 🤝 [コントリビュートガイド](CONTRIBUTING.md) · 🔐 [セキュリティポリシー](SECURITY.md) · ⚖️ [行動規範](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 コントリビューターとトレンド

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
  <p>⭐ <b>navicat-rs</b> が役に立ったら、ぜひ Star でオープンソース開発を応援してください！</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">その他のオープンソース (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ トップに戻る</a>)</p>
