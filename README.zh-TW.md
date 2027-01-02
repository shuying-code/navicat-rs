<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>跨平台單檔資料庫管理桌面用戶端 · Rust + egui/eframe · 零 WebView</b><br />
  介面與工作流程參考 Navicat Premium 18 —— 多引擎、6 套高對比主題、全部本機功能免費開放。</p>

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
    <a href="#highlights"><b>核心亮點</b></a> ·
    <a href="#preview"><b>介面預覽</b></a> ·
    <a href="#architecture"><b>架構設計</b></a> ·
    <a href="#quick-start"><b>快速開始</b></a> ·
    <a href="#features"><b>功能與邊界</b></a> ·
    <a href="#config"><b>安全與設定</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>回饋</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 下載最新版</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/用户操作手册.md">📖 使用手冊</a> ·
    <a href="CHANGELOG.md">📜 更新紀錄</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目錄導覽</kbd></summary>
  <ul>
  <li><a href="#highlights">核心亮點</a></li>
  <li><a href="#preview">介面預覽</a></li>
  <li><a href="#architecture">架構設計</a></li>
  <li><a href="#quick-start">快速開始</a></li>
  <li><a href="#features">功能與邊界</a></li>
  <li><a href="#config">安全與設定</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">回饋</a></li>
  <li><a href="#contributors-trends">貢獻者與趨勢</a></li>
  </ul>
</details>

---

> [!TIP]
> **本機優先 · 全部功能免費開放**  
> 本專案為獨立實作，不連接任何雲端、不含登入、訂閱、試用與遙測。**所有本機資料庫管理功能對任何人無條件開放。**

---

<a id="highlights"></a>

## ✨ 核心亮點

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 單檔 · 零 WebView</h3>
      <p>純 Rust + <code>egui/eframe</code> 建置，雙擊即用，內嵌 <code>NotoSansSC-Regular.ttf</code> 中文字型無缺字方框；小螢幕（1024×600）與低階裝置同樣流暢。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ 多引擎與完整工作流程</h3>
      <p>SQLite 完全真實（bundled）、PostgreSQL 真實網路協定；涵蓋分頁內嵌編輯、Explain 計畫樹、ER 圖、視覺化查詢建置器、模型同步、資料幫浦與報表。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 套高對比度主題</h3>
      <p>內建淺色 / 深色 / 午夜藍 / 森林 / 暖沙 / 石墨，任意主題下內文、粗體標題、表頭與按鈕文字皆依對比度取色並持久化儲存。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 憑證安全與匯出防注入</h3>
      <p>Windows 使用 <b>DPAPI</b> 加密連線密碼，macOS/Linux 採用 <code>0700</code>/<code>0600</code> 權限隔離；設定檔原子寫入；CSV 公式中和與 HTML XSS 跳脫。</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ 介面預覽

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="navicat-rs 歡迎頁" />
      <br /><sub><b>歡迎頁與工作區</b> · 多分頁 / 物件樹縮放 / 群組摺疊</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="navicat-rs 6 套高對比度主題" />
      <br /><sub><b>6 套高對比度主題</b> · 淺色 / 深色 / 午夜藍 / 森林 / 暖沙 / 石墨</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ 架構設計

**DDD 四層架構與 7-Crate 並行 Cargo Workspace**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · 組合根 / 視窗外殼 / HostServices)"]
    UIW["navicat-ui-workspace (物件樹 / 資料網格 / SQL 查詢 / 資料表設計器 / ER 圖)"]
    UIT["navicat-ui-tools (資料搬移 / 治理 / 分析 / 維運與 AI)"]
    KIT["navicat-ui-kit (6 套主題 / 內嵌中文字型 / 共用元件)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (原子 JSON / DPAPI / 檔案工具)"]
    DOM["navicat-domain (模型 / DbEngine trait / SQL 工具 / WorkspaceState)"]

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

### 技術堆疊總覽

| 層級 / 類別 | 技術 / 說明 |
|---|---|
| GUI 框架 | `egui 0.29` / `eframe 0.29`（`glow` + `default_fonts`，無 WebView） |
| 字型與資源 | 內嵌 `assets/NotoSansSC-Regular.ttf`（跨平台無缺字方框） |
| 資料庫驅動 | `rusqlite 0.31`（`bundled` + `backup`，SQLite）；`postgres 0.19`（純 Rust PostgreSQL 協定） |
| 憑證保護 | `winapi 0.3`（Windows DPAPI）；macOS / Linux 目錄 `0700` / 檔案 `0600` 權限隔離 |
| 序列化與資料 | `serde` / `serde_json` / `csv` / `base64` |
| 容器映像 | `Dockerfile`（`rust:1-bookworm` + `debian:bookworm-slim`，內建 `--selftest`） |
| 發佈建置 | Rust `1.89+`、`edition = "2021"`、thin-LTO、`strip = true` |

<details>
<summary><b>🧩 展開查看 7-Crate 編譯拆分效益與目錄結構</b></summary>

| 層級 / Crate | 隔離的重依賴或解耦邊界 | 直接效益 |
|---|---|---|
| `crates/navicat-domain` | 資料模型、`DbEngine` trait、SQL/檔案工具、`WorkspaceState`、`UiDrawCtx` | 打破 `NavicatApp <-> ui` 循環依賴，極速產出 `.rmeta` |
| `crates/navicat-ui-kit` | 6 套主題、共用元件、`include_bytes!` 內嵌數 MB 中文字型 | 凍結字型大物件，日常修改不反覆打包進快取 |
| `crates/navicat-infra-db` | `rusqlite`（bundled C 編譯）、純 Rust `postgres`、無頭 `run_selftest()` | 隔離 C 編譯開銷，支援無 GUI `cargo test -p navicat-infra-db` |
| `crates/navicat-infra-storage` | 原子 JSON 設定、CSV/檔案工具、`cfg(windows)` `winapi` DPAPI | Linux/macOS CI 免受 Windows 依賴拖累 |
| `crates/navicat-ui-workspace` | 物件樹、資料網格、SQL 編輯器、資料表設計器、ER 圖、查詢建置器 | 純 `egui`，與驅動/工具集解耦 |
| `crates/navicat-ui-tools` | 拆分為 4 子模組：資料搬移、治理、分析、維運/AI | 消除舊版 179 KB 單檔熱點，4 路並行編譯 |
| `crates/navicat-app` | 薄組合根、`--selftest` 進入點、`eframe::App` 外殼 | 保持 `Dockerfile` 與 CI 零改動相容 |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         領域層：model / engine / sql / fs / state
│   ├── navicat-ui-kit/         UI 基礎庫：theme / fonts / widgets
│   ├── navicat-infra-db/       資料庫：SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  儲存：store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   工作區介面：物件樹 / 資料表 / SQL / 設計器 / ER / 建置器
│   ├── navicat-ui-tools/       工具集介面：分析 / 搬移 / 治理 / 維運與 AI
│   └── navicat-app/            啟動進入點（package/bin: navicat-rs）
├── assets/                     NotoSansSC-Regular.ttf 與預覽截圖
├── docs/                       操作手冊、分析、功能矩陣、架構映射、驗收與發佈說明
├── .github/workflows/          統一發佈工作流程 (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 支援的平台

| 平台 | 狀態 | 說明 |
|---|---|---|
| Windows x64 | ✅ 已建置驗證 | 推薦 MSVC 工具鏈；Release 提供預編譯執行檔與 zip |
| macOS（Intel / Apple Silicon） | ✅ CI 建置（universal） | 由 `release.yml` 產出通用二進位檔（含 ad-hoc 簽章） |
| Linux（X11 / Wayland） | ✅ CI 建置 | 由 `release.yml` 在 `ubuntu-22.04` 產出 x64 壓縮包（glibc 2.35） |

---

<a id="quick-start"></a>

## 🚀 快速開始

```bash
# 直接執行
navicat-rs              # 啟動 GUI（首次自動建立「示例数据库 (SQLite)」：4 張資料表 + 1 個檢視）
navicat-rs --selftest   # 無頭自檢（SQLite 引擎層 + 關鍵功能，22 項）

# 容器映像（GHCR）
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### 原始碼建置（Rust 1.89+）

```bash
# Windows (MSVC 需 Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> 預編譯產物下載：[Releases](https://github.com/shuying-code/navicat-rs/releases)（含 `SHA256SUMS.txt`）。

---

<a id="features"></a>

## 📖 功能與邊界

- **資料表**：分頁瀏覽（10–5000 列/頁，預設 200）、篩選、內嵌編輯、增刪列、點擊表頭排序、全量匯出。
- **SQL 查詢**：多陳述式執行、<kbd>Ctrl</kbd>+<kbd>Enter</kbd>、多結果網格（每批 200 列、最多 5000 列）、Explain 計畫樹、SQL 美化、大綱/重構建議與查詢歷史。
- **設計與建模**：資料表結構設計器（欄位編輯 → DDL）、ER 圖、查詢建置器、模型設計器（概念/邏輯/實體 · 反向工程 · 比對 · 同步）。
- **資料搬移**：資料傳輸（欄位對應 + WHERE）、資料/結構同步、匯入精靈（CSV/JSON/SQL）、匯出精靈（CSV/JSON/SQL/HTML）、資料幫浦。
- **維運與增強**：備份/還原（含記憶體庫 `VACUUM INTO`）、伺服器監控、資料剖析、綱要分析、資料產生、資料去識別化、圖表、資料字典、報表、物件管理、跨全表欄位值搜尋、AI 助理、自動化/排程工作、程式碼片段。
- **刻意不實作**：需要帳號或付費的雲端同步 / 團隊協作 / 雲端自動化 / 雲端報表。

### 資料庫引擎支援狀態

| 引擎 | 狀態 |
|---|---|
| SQLite | **完全真實**：連線、查詢、CRUD、DDL、指令碼、外鍵、PRAGMA（`rusqlite` bundled） |
| PostgreSQL | **真實網路協定**：連線測試 + 真實查詢（純 Rust `postgres`；SSL/TLS 與 SSH 通道尚未實作，開啟時明確拒絕連線） |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / 達夢 / ODBC | 連線設定 + 離線展示 schema（可依 `crates/navicat-infra-db/src/realdb.rs` 逐一接入） |

---

<a id="config"></a>

## ⚙️ 安全與設定

| 平台 | 設定檔路徑 |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` 或 `~/.config/navicat-rs/navicat-rs.json` |

預設匯出與備份目錄為 `~/Documents/navicat-rs`（Windows 為 `%USERPROFILE%\Documents\navicat-rs`）。

<details>
<summary><b>展開查看環境變數、安全邊界與低階裝置調校詳情</b></summary>

| 變數 | 說明 |
|---|---|
| `NAVICAT_RS_THEME` | 啟動主題：`light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` 開啟範例查詢與資料表；`all` 開啟全部功能頁 |
| `NAVICAT_RS_TAB` | 搭配 demo，切換至標題包含該子字串的分頁 |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | 作業系統標準設定目錄定位變數 |

- **憑證保護**：Windows DPAPI；macOS / Linux 目錄 `0700` / 檔案 `0600`；設定檔以暫存檔 + 原子替換寫入（損毀保留 `.json.corrupt`）。
- **防注入**：CSV 匯出自動中和 `= / + / - / @` 公式前綴；HTML 報表跳脫防 XSS。
- **PostgreSQL 安全邊界**：SSL/TLS 與 SSH 通道尚未實作，開啟時明確拒絕連線而非靜默明文。
- **低階適配**：初始視窗 960×540、最小 760×440（適配 1024×600 小螢幕）；Release 啟用 thin-LTO + `strip`。
- **驗收**：`--selftest` 22 項全部通過；單元測試涵蓋原子寫入、列數上限、備份還原、CSV/HTML 防注入、交易回復與憑證來回驗證。

</details>

---

<a id="faq"></a>

## ❓ 常見問題

<details>
<summary><b>需要 Navicat 帳號或授權嗎？</b></summary>
不需要。程式啟動即進入主介面，無登入 / 啟用 / 試用提示。
</details>

<details>
<summary><b>為什麼 macOS 二進位檔在 CI 中建置？</b></summary>
主要開發機為 Windows，macOS 通用二進位檔由 GitHub Actions 的 `macos-latest` 產出（詳見 `.github/workflows/release.yml`）。
</details>

<details>
<summary><b>非 SQLite 引擎可以真正連線嗎？</b></summary>
目前 SQLite 完全真實、PostgreSQL 為真實網路協定；其餘引擎為連線設定 + 離線展示庫，可依 `crates/navicat-infra-db/src/realdb.rs` 擴充。
</details>

<details>
<summary><b>深色主題下文字看不清楚？</b></summary>
已修復：所有主題下內文、粗體標題、表頭、按鈕文字皆依對比度取色；如仍有異常請附截圖回報。
</details>

---

<a id="docs"></a>

## 📚 文件與授權

<details>
<summary><b>展開查看完整文件索引</b></summary>

| 檔案 | 內容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 完整使用者操作手冊（中 / 英） |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | 安裝包解包、技術堆疊與特性清單 |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | 能力域 → 實作狀態矩陣 |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | 全部功能開放的實作核驗 |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | 專案結構與模組映射 |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | 驗收、迭代與差距紀錄 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | 回饋指南、發佈說明與文件索引 |

</details>

> 本專案為獨立的介面與工作流程實作，不包含、不呼叫任何第三方商業軟體的二進位檔或授權。「全部功能免費開放」係指本專案自身不設任何授權或權限限制。

<a id="community"></a>

## 🤝 參與貢獻與回饋

歡迎前往 [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) 回報問題（維護者通常每週集中處理一次），提交前請先閱讀 [使用回饋指南](docs/FEEDBACK.md)。

- 📜 [更新紀錄](CHANGELOG.md) · 🤝 [貢獻指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行為準則](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 貢獻者與趨勢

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
  <p>⭐ 如果 <b>navicat-rs</b> 對你有幫助，歡迎點一顆 Star 支持開源開發！</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多開源專案 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回頂部</a>)</p>
