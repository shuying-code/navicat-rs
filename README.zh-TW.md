<p align="center">🌐 <b>語言</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

一套以 **Rust + egui/eframe** 撰寫的**跨平台單一檔案**資料庫管理桌面用戶端，介面與工作流程參考 Navicat Premium 18。
**所有功能全部免費開放，無登入、無試用、無授權/權限限制。**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> 本專案為**本地優先**的獨立實作，不連接任何雲端、不含登入、訂閱、試用、遙測。**所有功能對任何人無條件可用。**

![歡迎頁](assets/screenshot-welcome.png)

---

## 選擇 navicat-rs 的理由（為何「無限制」）

Navicat 的付費與登入主要約束的是**雲端 / 訂閱**能力（雲端同步、團隊協作、雲端自動化等）。本工具只實作**不依賴雲端**的本地資料庫管理能力，因此天生不需要帳號、不需要付費、沒有配額。設計上移除了登入 / 訂閱 / 授權限制，所有本地功能無條件可用。

- **單檔 + 零 WebView**：純 Rust + `egui/eframe` 建置，雙擊即用，內嵌中文字型。
- **7-Crate 並行 Workspace**：依 DDD 四層邊界拆分獨立 Crate，編譯並行度高、職責清晰。
- **安全與低配友善**：Windows DPAPI 密碼保護、匯出防注入、設定原子寫入。

---

## 功能

- **資料表**：分頁瀏覽、過濾、內聯編輯、增刪列、排序（點擊表頭）、匯出。
- **SQL 查詢**：多語句執行、`Ctrl+Enter`、多網格結果、耗時 / 列數、Explain 執行計畫樹、SQL 美化、SQL 大綱 / 重構建議、查詢歷史。
- **設計與建模**：表結構設計器（欄位編輯 → DDL）、ER 圖、查詢建構器、模型設計器（概念/邏輯/實體 · 反向工程 · 比較 · 同步）。
- **資料搬移**：資料傳輸（欄位對映 + WHERE 過濾）、資料/結構同步、匯入精靈（CSV/JSON/SQL）、匯出精靈（CSV/JSON/SQL/HTML）、資料泵。
- **維運與增強**：備份 / 還原（含記憶體庫 `VACUUM INTO`）、伺服器監控、資料剖析、模式分析、資料產生、資料脫敏、圖表、資料字典、報表。
- **物件與搜尋**：物件管理（索引/觸發器/檢視）、跨全表欄位值搜尋（尋找於資料庫）、物件樹縮放與分組獨立折疊。
- **其他**：AI 助手、自動化 / 排程任務、程式碼片段、使用者與權限（全部開放）、設定（多主題 / 樹縮放 / 自動提交 / 刪除確認）。
- **多主題**：淺色 / 深色 / 午夜藍 / 森林 / 暖沙 / 石墨；任意主題下正文與按鈕文字皆保持高對比可讀。

## 技術棧與架構

| 層 / 類別 | 技術 / 說明 |
|---|---|
| GUI 框架 | `egui 0.29` / `eframe 0.29`（`glow` + `default_fonts`，無 WebView） |
| 資料庫驅動 | `rusqlite 0.31`（SQLite `bundled` + `backup`）；`postgres 0.19`（純 Rust PostgreSQL） |
| 憑據保護 | `winapi 0.3`（Windows DPAPI）；macOS / Linux 目錄 `0700` / 檔案 `0600` |
| 序列化與工具 | `serde` / `serde_json` / `csv` / `base64` / `anyhow` / `chrono` / `uuid` / `rand` |
| 發布建置 | Rust `1.89+`、`edition = "2021"`、thin-LTO、`strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace  (物件樹 / 資料表 / SQL 查詢 / 設計器 / ER 圖 / 查詢建構器)
  ├── navicat-ui-tools      (資料分析 / 資料搬移 / 治理 / 維運與 AI)
  ├── navicat-ui-kit        (主題 / 字型 / 公共元件)
  ├── navicat-infra-db      (SQLite / PostgreSQL / --selftest)
  └── navicat-infra-storage (設定持久化 / 原子寫入 / DPAPI / fsutil)
            │
            ▼
      navicat-domain        (領域模型 / DbEngine trait / SQL 與檔案工具 / WorkspaceState)
```

### 為何按 Crate（套件）劃分 —— Cargo Workspace 多 Crate 並行

**為何採用 Cargo Workspace 多 Crate 並行（最通用、ROI 最高）**

Cargo 的平行排程與增量快取粒度是 **Crate**（而非單一 `.rs` 檔案）。單一 Crate 內的前端型別檢查與借用檢查預設為單執行緒，任何一處修改都會強制整個 Crate 重編。改用寬而扁平的 DAG Workspace 後，下游 Crate 只要取得上游產出的 `.rmeta` 中繼資料就能立即**並行**編譯，無需等待 LLVM 程式碼生成完成。搭配 `default-members = ["crates/navicat-app"]`、`[target.'cfg(...)'.dependencies]` 與分級設定檔（`[profile.dev]`：`debug = "line-tables-only"` 且依賴 `opt-level = 2`；`[profile.release-fast]`；`[profile.release]`：`lto = "thin"`），能以最高投資報酬率縮短建置時間。

**為何 `navicat-rs` 拆分為這 7 個 Crate**

解決舊版 509 KB 單體結構將 `rusqlite`（`bundled` C 編譯）、`postgres`、`winapi` DPAPI、179 KB（4,442 行）的 `tools.rs`、數 MB 內嵌字型位元組與高頻修改程式碼混雜，以及 `NavicatApp <-> ui` 循環依賴的問題：

```mermaid
flowchart BT
  subgraph L0["L0: 純領域契約與凍結字型基礎"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>極速產出 .rmeta"]
    ui_kit["navicat-ui-kit<br/>6 套主題 + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: 4 路多核心並行層"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>物件樹 / 資料網格 / 查詢 / ER / 表設計器"]
    ui_tools["navicat-ui-tools<br/>由 179 KB tools.rs 拆分的 4 個子模組"]
  end

  subgraph L2["L2: 薄組合根（default-members）"]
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

| 層級 / Crate | 隔離的重依賴或解耦邊界 | 直接效益 |
|---|---|---|
| `crates/navicat-domain` | 資料模型、`DbEngine` trait、SQL/檔案工具、`WorkspaceState`、`UiDrawCtx`；零 DB/GUI 重依賴 | 打破 `NavicatApp <-> ui` 循環依賴，極速產出 `.rmeta` 解鎖下游並行 |
| `crates/navicat-ui-kit` | 6 套主題、公共元件、`include_bytes!` 內嵌數 MB `NotoSansSC-Regular.ttf` 字型 | 凍結字型大物件；日常業務/UI 修改不再反覆打包字型至目的檔與增量快取 |
| `crates/navicat-infra-db` | `rusqlite`（`bundled` SQLite3 C 編譯）、純 Rust `postgres`、無頭 `run_selftest()` | 隔離 C 編譯成本，支援無頭 `cargo test -p navicat-infra-db` 並與 UI 並行編譯 |
| `crates/navicat-infra-storage` | 原子 JSON 設定儲存、CSV/檔案工具、`[target.'cfg(windows)'.dependencies]` 下的 `winapi` DPAPI | 將 Windows 專屬依賴隔絕於 Linux Docker 與 macOS CI 之外 |
| `crates/navicat-ui-workspace` | 物件樹、資料網格、SQL 編輯器、表設計器、ER 圖、查詢建構器（純 `egui`） | 與資料庫驅動及工具頁解耦，修改影響範圍清晰收斂 |
| `crates/navicat-ui-tools` | 由舊版 179 KB / 4,442 行 `tools.rs` 拆分為 4 個子模組：資料搬移、治理、分析、維運/AI（純 `egui`） | 消除單檔編譯熱點，與 `navicat-ui-workspace` 及基礎設施層並行編譯 |
| `crates/navicat-app`（package / bin：`navicat-rs`） | 薄組合根、`--selftest` 入口、`eframe::App` 殼體 | 保持 `Dockerfile`（`--selftest`）與 CI 零改動相容 |

**增量與跨平台建置效益**

- **局部增量重編**：修改 `navicat-ui-workspace` 或 `navicat-ui-tools` 不會觸發 `rusqlite`（C 編譯）、`postgres` 或 `NotoSansSC-Regular.ttf` 重編。
- **寬 DAG 並行展開**：`navicat-domain` 產出 `.rmeta` 後，`navicat-infra-db`、`navicat-infra-storage`、`navicat-ui-kit`、`navicat-ui-workspace`、`navicat-ui-tools` 可同步編譯。
- **乾淨的跨平台依賴圖**：`winapi` DPAPI 僅在 `cfg(windows)` 生效，Linux Docker 與 macOS CI 更精簡；`default-members` 維持預設建置體驗。
- **分級 Profile 最佳化**：開發時依賴啟用 `opt-level = 2` 搭配 `debug = "line-tables-only"`；`[profile.release-fast]` 用於快速驗證，`[profile.release]` 使用 `thin LTO`。

## 圖形介面（GUI）

- **純 Rust + egui/eframe**：單檔 exe，無需 WebView，雙擊即用；內嵌中文字型，無缺字方框。
- **三區佈局**：選單列 / 工具列 / 分頁列 / 左側連線與物件樹 / 右側功能頁 / 狀態列。
- **物件樹**：連線 → 表 / 檢視 / 備份 / 模型 / 使用者；可縮放（`− 100% ＋`、`Ctrl+滾輪`、設定頁滑桿）、可分組獨立折疊。
- **多分頁**：資料表、查詢、設計、ER、建構器及各工具頁並行開啟。
- **多主題**：`檢視 → 主題` 或 `設定 → 主題` 切換，選擇持久化。

## 支援平台

| 平台 | 狀態 | 說明 |
|---|---|---|
| Windows x64 | ✅ 已建置驗證 | 建議 MSVC 工具鏈；Release 提供預編譯執行檔與 zip |
| macOS（Intel / Apple Silicon） | ✅ CI 建置（universal） | 由 `release.yml` 產出通用二進位檔 |
| Linux（X11 / Wayland） | ✅ CI 建置 | 由 `release.yml` 於 `ubuntu-22.04` 產出 x64 壓縮包（需系統 GUI 依賴） |

## 建置

需要 Rust **1.89+**（建議 stable，`edition = "2021"`）。

```bash
cargo build --release
```

### Windows（MSVC）

```powershell
# 需已安裝 Visual Studio Build Tools（含 C++ 與 Windows SDK）
cargo build --release
```

### macOS

```bash
xcode-select --install   # 首次可能需要
cargo build --release
```

### Linux（Debian/Ubuntu）

```bash
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

## 預編譯 / 跨平台產物

- **Releases**：<https://github.com/shuying-code/navicat-rs/releases>（Windows x64 執行檔/zip、macOS universal tar.gz、Linux x64 tar.gz）。
- **統一發布工作流**：`.github/workflows/release.yml`（`Release Build`）支援手動觸發及 `vXX.XX.XX` 標籤觸發，並行建置 Windows / macOS universal / Linux x64 產物與 GHCR 映像，自動產生 `SHA256SUMS.txt` 並附加至 Release。
- **容器映像（GHCR）**：

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## 使用

```bash
navicat-rs              # 啟動 GUI
navicat-rs --selftest   # 無頭自檢（22 項）
```

首次啟動會自動建立「示例資料庫 (SQLite)」（4 張表 + 1 個檢視 + 示範資料）。

## 設定

設定持久化於本地 JSON 設定檔。可選環境變數：

| 變數 | 說明 |
|---|---|
| `NAVICAT_RS_THEME` | 啟動主題：`light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` 開啟範例查詢與表；`all` 開啟全部功能頁 |
| `NAVICAT_RS_TAB` | 配合 demo 切換至標題含該子字串的分頁 |

## 工作區與資料目錄

| 平台 | 設定檔路徑 |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` 或 `~/.config/navicat-rs/navicat-rs.json` |

預設匯出與備份目錄：`~/Documents/navicat-rs`。

## API / CLI 與後端概覽

| 引擎 | 狀態 |
|---|---|
| SQLite | **完全真實**（`rusqlite` bundled，跨平台） |
| PostgreSQL | **真實網路協定**（純 Rust `postgres`；開啟 SSL/TLS 或 SSH 隧道時明確拒絕） |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / 達夢 / ODBC | 連線設定 + 離線示範 schema（可依 `crates/navicat-infra-db/src/realdb.rs` 擴充） |

命令列參數：`--selftest`（無頭自檢，回傳 0/非 0 退出碼）。

## 專案結構

已拆分為 **7-Crate 並行 Cargo Workspace**：

```text
crates/
  navicat-domain/         領域層：model / engine trait / sql / fs / state
  navicat-ui-kit/         UI 基礎：theme / fonts / widgets
  navicat-infra-db/       資料庫基礎設施：db / realdb / selftest
  navicat-infra-storage/  儲存基礎設施：store / secrets (DPAPI) / fsutil
  navicat-ui-workspace/   工作區介面：tree / table / query / designer / er / qb
  navicat-ui-tools/       工具集介面：analytics / data_flow / governance / ops_ai
  navicat-app/            啟動入口（bin: navicat-rs）：main.rs / services.rs
assets/  docs/  .github/workflows/release.yml  Dockerfile
```

## 驗收

- `--selftest` **22 項全數通過**。
- `cargo test` 覆蓋安全邊界（原子寫入、查詢上限、備份還原、CSV 公式中和、HTML XSS 轉義、交易回滾）。
- 6 套主題皆完成截圖可讀性核對（`assets/themes.png`）。

## 常見問題（FAQ）

**Q：需要 Navicat 帳號或授權嗎？** 不需要，啟動即進主介面。

**Q：為何 macOS 二進位檔由 CI 建置？** 由 `.github/workflows/release.yml` 的 `macos-latest` 產出通用二進位檔。

**Q：非 SQLite 引擎能真正連線嗎？** SQLite 完全真實、PostgreSQL 為真實網路協定；其餘為離線示範庫，可依 `crates/navicat-infra-db/src/realdb.rs` 擴充。

## 問題回報（Issues）

<https://github.com/shuying-code/navicat-rs/issues/new/choose>（提交前請閱讀 **[使用回饋指南](docs/FEEDBACK.md)**）。維護者通常**每週集中處理一次**。

## 更新摘要

- **7-Crate 並行 Workspace（v0.2.0）**：拆分為 7 個獨立 Crate，編譯並行度更高、DDD 邊界更清晰。
- **統一發布流程**：單一 `.github/workflows/release.yml`（`Release Build`）自動遞增 `vXX.XX.XX` 標籤並產出三平台產物、`SHA256SUMS.txt` 與 GHCR 映像。
- **原始碼逐行中文註解**：核心原始碼均補充中文註解。
- 詳見 [CHANGELOG.md](CHANGELOG.md) 與 [docs/06_十次迭代记录.md](docs/06_十次迭代记录.md)。

## 文件

| 檔案 | 內容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) | 簡體中文操作手冊 |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | 工程結構與模組對映 |
| [docs/05_验收报告.md](docs/05_验收报告.md) | 驗收報告 |
| [docs/06_十次迭代记录.md](docs/06_十次迭代记录.md) | 十次迭代記錄 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/README.md](docs/README.md) | 文件索引 |
| [CHANGELOG.md](CHANGELOG.md) | 變更日誌 |

## 授權

[MIT](LICENSE)
