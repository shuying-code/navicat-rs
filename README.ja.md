<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

**Rust + egui/eframe** で書かれた**クロスプラットフォーム・単一バイナリ**のデータベース管理デスクトップクライアント（UI・ワークフローは Navicat Premium 18 を参考）。
**全機能無料開放、ログイン不要、試用制限なし、ライセンス/権限の制限なし。**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> **ローカルファースト**の独立実装です。クラウド接続・ログイン・サブスクリプション・試用・テレメトリはありません。

![ようこそ画面](assets/screenshot-welcome.png)

---

## navicat-rs を選ぶ理由（なぜ「無制限」なのか）

Navicat の有料・ログイン制限は主に**クラウド / サブスクリプション**機能に対するものです。本ツールは**クラウド非依存のローカル**データベース管理機能のみを実装しているため、アカウント・課金・クォータが不要です。

- **単一ファイル + WebView 不要**：純粋な Rust + `egui/eframe`、CJK フォント内蔵。
- **7-Crate 並列 Workspace**：DDD 4 層境界で分割し、高速な並列ビルドと明確な責務分離を実現。

---

## 機能

- **テーブル**：ページング閲覧、フィルタ、インライン編集、行の追加/削除、ソート、エクスポート。
- **SQL クエリ**：複数文実行、`Ctrl+Enter`、複数グリッド結果、Explain 実行計画、SQL 整形、履歴（200 行単位 / UI 上限 5000 行）。
- **設計とモデリング**：テーブルデザイナ、ER 図、クエリビルダ、モデルデザイナ。
- **データ移行**：データ転送、データ/構造同期、インポート/エクスポートウィザード、データポンプ。
- **運用・拡張**：バックアップ/復元（`VACUUM INTO`）、監視、プロファイリング、スキーマ分析、データ生成、マスキング、チャート、データ辞書、レポート。
- **オブジェクトと検索**：インデックス/トリガー/ビュー管理、DB 内検索、オブジェクトツリー拡大縮小と折りたたみ。
- **その他**：AI アシスタント、自動化、スニペット、ユーザー/権限（全開放）、設定、**6 テーマ**（ライト/ダーク/ミッドナイト/フォレスト/サンド/グラファイト）。

## 技術スタックとアーキテクチャ

| 層 | 技術 / 説明 |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29`（`glow` + `default_fonts`、WebView 不要） |
| DB ドライバ | `rusqlite 0.31`（SQLite `bundled` + `backup`）；`postgres 0.19` |
| 資格情報保護 | `winapi 0.3`（Windows DPAPI）；macOS / Linux は `0700` / `0600` 権限 |
| シリアライズ等 | `serde` / `serde_json` / `csv` / `base64` / `anyhow` / `chrono` / `uuid` / `rand` |
| ビルド | Rust `1.89+`、`edition = "2021"`、thin-LTO、`strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace  (ツリー / テーブル / クエリ / デザイナ / ER / QB)
  ├── navicat-ui-tools      (分析 / データ移行 / ガバナンス / 運用・AI)
  ├── navicat-ui-kit        (テーマ / フォント / 共通部品)
  ├── navicat-infra-db      (SQLite / PostgreSQL / --selftest)
  └── navicat-infra-storage (設定保存 / 原子的書込 / DPAPI / fsutil)
            │
            ▼
      navicat-domain        (ドメインモデル / DbEngine trait / SQL・FS / WorkspaceState)
```

### なぜ Crate ごとに分割するのか —— Cargo Workspace マルチ Crate 並列ビルド

**Cargo Workspace マルチ Crate 並列を採用する理由（最も一般的・高 ROI）**

Cargo の並列実行とインクリメンタルキャッシュの単位は **Crate** です（個々の `.rs` ファイルではありません）。単一 Crate 内ではフロントエンドの型検査や借用検査がシングルスレッドで走り、1 行の変更でも Crate 全体の再コンパイルが発生します。広くフラットな DAG の Workspace に分割すると、上流が `.rmeta` メタデータを出力した瞬間に下流 Crate が LLVM コード生成を待たず**並列**コンパイルを開始できます。`default-members = ["crates/navicat-app"]`、`[target.'cfg(...)'.dependencies]`、階層化プロファイル（`[profile.dev]` の `debug = "line-tables-only"` と依存の `opt-level = 2`、`[profile.release-fast]`、`[profile.release]` の `lto = "thin"`）と組み合わせることで最大のビルド効率を得られます。

**`navicat-rs` がこの 7 つの Crate に分割されている理由**

旧版の 509 KB モノリスでは、`rusqlite`（`bundled` C ビルド）、`postgres`、`winapi` DPAPI、179 KB（4,442 行）の `tools.rs`、数 MB の埋め込みフォントが頻繁に編集されるコードに混在し、`NavicatApp <-> ui` の循環依存もありました。

```mermaid
flowchart BT
  subgraph L0["L0: 純ドメイン・固定フォント基盤"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>高速 .rmeta 出力"]
    ui_kit["navicat-ui-kit<br/>6 テーマ + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: 4 並列マルチコア層"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>ツリー / グリッド / クエリ / ER / デザイナ"]
    ui_tools["navicat-ui-tools<br/>179 KB tools.rs を 4 モジュールに分割"]
  end

  subgraph L2["L2: 薄いコンポジションルート（default-members）"]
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

| レイヤー / Crate | 分離した重い依存 / 境界 | 直接的な利点 |
|---|---|---|
| `crates/navicat-domain` | データモデル、`DbEngine` trait、SQL/FS ヘルパー、`WorkspaceState`、`UiDrawCtx`（DB/GUI 重依存ゼロ） | `NavicatApp <-> ui` の循環依存を解消し、高速に `.rmeta` を出力して下流の並列化を解放 |
| `crates/navicat-ui-kit` | 6 テーマ、共通ウィジェット、`include_bytes!` による数 MB の `NotoSansSC-Regular.ttf` 埋め込み | 大容量フォントを固定化し、通常の業務/UI 変更で再バンドル・キャッシュ無効化させない |
| `crates/navicat-infra-db` | `rusqlite`（`bundled` SQLite3 C ビルド）、純 Rust `postgres`、ヘッドレス `run_selftest()` | C ビルドを隔離し、GUI なしの `cargo test -p navicat-infra-db` と UI の並列ビルドを実現 |
| `crates/navicat-infra-storage` | 原子的 JSON 設定保存、CSV/FS ヘルパー、`[target.'cfg(windows)'.dependencies]` 下の `winapi` DPAPI | Windows 専用依存を隔離し、Linux Docker / macOS CI を軽量化 |
| `crates/navicat-ui-workspace` | ツリー、グリッド、SQL エディタ、テーブルデザイナ、ER 図、クエリビルダ（純 `egui`） | DB ドライバやツール群と疎結合にし、変更影響範囲を限定 |
| `crates/navicat-ui-tools` | 旧 179 KB / 4,442 行の `tools.rs` を 4 モジュール（データ移行・ガバナンス・分析・運用/AI）に分割（純 `egui`） | 単一ファイルのホットスポットを解消し、`navicat-ui-workspace` 等と並列ビルド |
| `crates/navicat-app`（package / bin: `navicat-rs`） | 薄いコンポジションルート、`--selftest` 入口、`eframe::App` シェル | `Dockerfile`（`--selftest`）および CI とのゼロ変更互換を維持 |

**インクリメンタル & クロスプラットフォームの利点**

- **局所的な再ビルド**：`navicat-ui-workspace` や `navicat-ui-tools` の編集で `rusqlite`（C ソース）や `postgres`、`NotoSansSC-Regular.ttf` を再ビルドしません。
- **広い DAG 並列化**：`navicat-domain` の `.rmeta` 出力後、`navicat-infra-db`、`navicat-infra-storage`、`navicat-ui-kit`、`navicat-ui-workspace`、`navicat-ui-tools` が同時に進行します。
- **クリーンなクロスプラットフォーム依存関係**：`winapi` DPAPI は `cfg(windows)` のみで解決され、Linux Docker / macOS CI が安定します。`default-members` により普段の `cargo build` もそのまま使えます。
- **階層化プロファイル**：開発時は `debug = "line-tables-only"` と依存 `opt-level = 2`、迅速な確認に `[profile.release-fast]`、最終リリースに `[profile.release]` + `thin LTO` を適用します。

## GUI

- **純 Rust + egui/eframe**：WebView 不要、CJK フォント内蔵。
- **3 ペイン構成**：メニュー/ツールバー/タブ/左オブジェクトツリー/右機能ページ/ステータスバー。
- **マルチタブ・多テーマ**：`表示 → テーマ` / `設定 → テーマ` で切替・永続化。

## 対応プラットフォーム

| プラットフォーム | 状態 | 備考 |
|---|---|---|
| Windows x64 | ✅ 検証済み | MSVC 推奨、Release で exe/zip 提供 |
| macOS（Intel / Apple Silicon） | ✅ CI ビルド（universal） | `release.yml` が生成 |
| Linux（X11 / Wayland） | ✅ CI ビルド | `release.yml` が `ubuntu-22.04` で x64 版を生成 |

## ビルド

Rust **1.89+**（`edition = "2021"`）が必要です。

```bash
cargo build --release
```

### Linux（Debian/Ubuntu）依存パッケージ

```bash
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

## ビルド済み / クロスプラットフォーム成果物

- **Releases**：<https://github.com/shuying-code/navicat-rs/releases>
- **統合リリースワークフロー**：`.github/workflows/release.yml`（`Release Build`）は手動実行および `vXX.XX.XX` タグで動作し、Windows / macOS universal / Linux x64 成果物と GHCR イメージ、`SHA256SUMS.txt` を自動生成します。

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## 使い方

```bash
navicat-rs              # GUI 起動
navicat-rs --selftest   # ヘッドレス自己診断（22 項目）
```

## 設定

| 環境変数 | 説明 |
|---|---|
| `NAVICAT_RS_THEME` | 起動テーマ：`light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` サンプル表示；`all` 全機能ページ表示 |
| `NAVICAT_RS_TAB` | demo 時に指定文字列を含むタブへ切替 |

## ワークスペースとデータディレクトリ

| プラットフォーム | 設定ファイルパス |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` または `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI・バックエンド概要

| エンジン | 状態 |
|---|---|
| SQLite | **完全動作**（`rusqlite` bundled） |
| PostgreSQL | **実ネットワークプロトコル**（TLS/SSH は未実装のため有効時は明示的に拒否） |
| その他 9 種 | 接続設定 + オフラインデモ（`crates/navicat-infra-db/src/realdb.rs` に準じて拡張可） |

## プロジェクト構造

**7-Crate 並列 Cargo Workspace** 構成：`crates/navicat-domain`、`crates/navicat-ui-kit`、`crates/navicat-infra-db`、`crates/navicat-infra-storage`、`crates/navicat-ui-workspace`、`crates/navicat-ui-tools`、`crates/navicat-app`（+ `assets/`、`docs/`、`.github/workflows/release.yml`、`Dockerfile`）。

## 検証

- `--selftest` **22 項目全通過**、`cargo test` によるセキュリティ境界テスト、6 テーマの可読性確認（`assets/themes.png`）。

## よくある質問（FAQ）

**Q：Navicat アカウントは必要ですか？** 不要です。起動直後にメイン画面が開きます。

**Q：macOS バイナリはどこで作られますか？** `.github/workflows/release.yml` の `macos-latest` でユニバーサルバイナリを生成します。

## フィードバック（Issues）

<https://github.com/shuying-code/navicat-rs/issues/new/choose>（事前に **[フィードバックガイド](docs/FEEDBACK.md)** をご確認ください）。通常**週 1 回**まとめて対応します。

## 更新サマリー

- **7-Crate 並列 Workspace（v0.2.0）**、統合 **`.github/workflows/release.yml`**、ソースコードの中国語行コメント整備、Windows DPAPI 保護とセキュリティ強化。
- 詳細は [CHANGELOG.md](CHANGELOG.md) を参照してください。

## ドキュメント

| ファイル | 内容 |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 英語ユーザーマニュアル |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中国語ユーザーマニュアル |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/README.md](docs/README.md) | ドキュメント索引 |
| [CHANGELOG.md](CHANGELOG.md) | 変更履歴 |

## ライセンス

[MIT](LICENSE)
