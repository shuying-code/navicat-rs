<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# navicat-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

一个用 **Rust + egui/eframe** 编写的**跨平台单文件**数据库管理桌面客户端，界面与工作流参考 Navicat Premium 18。
**所有功能全部免费开放，无登录、无试用、无授权/权限限制。**

<p>
  <a href="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/navicat-rs/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> 本项目为**本地优先**的独立实现，不连接任何云端、不含登录、订阅、试用、遥测。**所有功能对任何人无条件可用。**

![欢迎页](assets/screenshot-welcome.png)

---

## 为什么选择 navicat-rs（为什么「无限制」）

Navicat 的付费与登录主要约束**云端 / 订阅**能力（云同步、团队协作、云端自动化等）。本工具只实现**不依赖云端**的本地数据库管理能力，因此天然不需要账号、不需要付费、没有配额。设计上移除了登录 / 订阅 / 授权限制，所有本地功能无条件可用。

- **单文件 + 零 WebView**：基于纯 Rust 与 `egui/eframe` 构建，双击即用，内嵌中文字体（`NotoSansSC-Regular.ttf`），无缺字方框。
- **7-Crate 并行 Workspace**：按 DDD 四层边界拆分独立 Crate，编译并行度高、职责清晰、便于二次开发。
- **安全与低配友好**：Windows 使用 DPAPI 加密连接密码、导出防注入、配置文件原子写入，小屏与低配设备同样流畅。

---

## 功能

- **数据表**：分页浏览、过滤、内联编辑、增删行、排序（点击表头）、导出。
- **SQL 查询**：多语句执行、`Ctrl+Enter`、结果多网格、耗时 / 行数、Explain 执行计划树、SQL 美化、SQL 大纲 / 重构建议、查询历史。结果默认每批显示 200 行、单次查询界面最多 5000 行，导出仍为全量，避免海量结果拖慢界面。
- **设计与建模**：表结构设计器（列编辑 → DDL）、ER 图、查询构建器、模型设计器（概念 / 逻辑 / 物理 · 反向工程 · 对比 · 同步）。
- **数据搬运**：数据传输（列映射 + WHERE 过滤）、数据同步 / 结构同步、导入向导（CSV / JSON / SQL）、导出向导（CSV / JSON / SQL / HTML）、数据泵（整库 / 单表 SQL）。
- **运维与增强**：备份 / 还原（含内存库 `VACUUM INTO`）、服务器监控、数据剖析、模式分析、数据生成、数据脱敏、图表、数据字典、报表。
- **对象与查找**：对象管理（索引 / 触发器 / 视图）、跨全表列值搜索（查找于数据库）、对象树缩放与分组独立折叠。
- **其他**：AI 助手、自动化 / 计划任务、代码片段、用户与权限（全部开放）、设置（多主题 / 树缩放 / 自动提交 / 删除确认）。
- **多主题**：浅色 / 深色 / 午夜蓝 / 森林 / 暖沙 / 石墨，任意主题下正文与按钮文字均保持高对比可读。

### 与 Navicat 付费 / 云端能力的差异（有意不实现）

- 云端同步 / 团队协作 / 云端自动化 / 云端报表等需要账号或付费的**云端能力**。
- 本工具刻意去除登录、订阅、试用、会员等限制，所有**本地**功能无条件可用。

## 技术栈与架构

| 层 / 类别 | 技术 / 说明 |
|---|---|
| GUI 框架 | `egui 0.29` / `eframe 0.29`（`glow` + `default_fonts`，无 WebView） |
| 字体与资源 | 内嵌 `assets/NotoSansSC-Regular.ttf`（跨平台无缺字方框） |
| 数据库驱动 | `rusqlite 0.31`（`bundled` + `backup`，SQLite）；`postgres 0.19`（纯 Rust PostgreSQL 协议） |
| 凭据保护 | `winapi 0.3`（Windows DPAPI）；macOS / Linux 采用目录 `0700` / 文件 `0600` 权限隔离 |
| 序列化与数据 | `serde` / `serde_json` / `csv` / `base64` |
| 基础工具 | `anyhow` / `chrono` / `uuid` / `rand` |
| 容器镜像 | `Dockerfile`（`rust:1-bookworm` 构建 + `debian:bookworm-slim` 运行时，内置 `--selftest`） |
| 发布构建 | Rust `1.89+`、`edition = "2021"`、thin-LTO、`strip = true` |

**DDD 四层架构与 7-Crate 并行 Workspace**

```text
navicat-app (bin: navicat-rs — 组合根、窗口壳体、HostServices 装配)
  ├── navicat-ui-workspace (对象树 / 数据表 / SQL 查询 / 表设计器 / ER 图 / 查询构建器)
  ├── navicat-ui-tools     (数据分析 / 数据搬运 / 治理 / 运维与 AI)
  ├── navicat-ui-kit       (主题配色 / 字体安装 / 公共组件)
  ├── navicat-infra-db     (SQLite 引擎 / PostgreSQL 驱动 / --selftest 自检)
  └── navicat-infra-storage(配置持久化 / 原子写入 / DPAPI 凭据保护 / 文件工具)
            │
            ▼
      navicat-domain       (领域模型 / 数据库引擎 trait / 文件与 SQL 工具 / WorkspaceState)
```

### 为什么按 Crate（包）划分 —— Cargo Workspace 多 Crate 并行

**为什么采用 Cargo Workspace 多 Crate 并行（最通用、ROI 最高）**

Cargo 的并发调度与增量缓存粒度是 **Crate**（而非单个 `.rs` 文件）。在单 Crate 结构下，前端类型检查与借用检查默认单线程运行，哪怕只改一行代码也会触发整个 Crate 重编译。改为宽而扁平的 DAG Workspace 后，下游 Crate 只要拿到上游产出的 `.rmeta` 元数据即可立刻**并行**编译，无需等待 LLVM 代码生成完成。配合 `default-members = ["crates/navicat-app"]`、平台条件依赖 `[target.'cfg(...)'.dependencies]` 与分级构建配置（`[profile.dev]`：`debug = "line-tables-only"` 且依赖 `opt-level = 2`；`[profile.release-fast]`；`[profile.release]`：`lto = "thin"`），能以最小改动换取最显著的编译与迭代收益。

**为什么 `navicat-rs` 拆分为这 7 个 Crate**

旧版为 509 KB 单体结构，把 `rusqlite`（`bundled` C 编译）、`postgres`、`winapi` DPAPI、179 KB（4,442 行）的 `tools.rs`、数 MB 的内嵌字体字节与高频修改代码混在一起，且存在 `NavicatApp <-> ui` 循环依赖。拆分边界如下：

```mermaid
flowchart BT
  subgraph L0["L0: 纯领域契约与冻结字体基础"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>极速产出 .rmeta"]
    ui_kit["navicat-ui-kit<br/>6 套主题 + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: 4 路多核并行层"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>对象树 / 数据网格 / 查询 / ER / 表设计器"]
    ui_tools["navicat-ui-tools<br/>由 179 KB tools.rs 拆分的 4 个子模块"]
  end

  subgraph L2["L2: 薄组合根（default-members）"]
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

| 层级 / Crate | 隔离的重依赖或解耦边界 | 直接收益 |
|---|---|---|
| `crates/navicat-domain` | 数据模型、`DbEngine` trait、SQL/文件工具、`WorkspaceState`、`UiDrawCtx`；零 DB/GUI 重依赖 | 打破 `NavicatApp <-> ui` 循环依赖，极速产出 `.rmeta` 解锁下游并行 |
| `crates/navicat-ui-kit` | 6 套主题、公共组件、`include_bytes!` 内嵌数 MB `NotoSansSC-Regular.ttf` 字体 | 冻结字体大对象；日常业务/UI 改动不再反复将字体打包进目标文件与增量缓存 |
| `crates/navicat-infra-db` | `rusqlite`（`bundled` SQLite3 C 编译）、纯 Rust `postgres`、无头 `run_selftest()` | 隔离 C 编译开销，支持无 GUI 的 `cargo test -p navicat-infra-db` 并与 UI 并行编译 |
| `crates/navicat-infra-storage` | 原子 JSON 配置存储、CSV/文件工具、`[target.'cfg(windows)'.dependencies]` 下的 `winapi` DPAPI | 平台专属依赖严格限定在 Windows，Linux Docker / macOS CI 免受无关依赖拖累 |
| `crates/navicat-ui-workspace` | 对象树、数据网格、SQL 编辑器、表设计器、ER 图、查询构建器（纯 `egui`） | 仅依赖轻量契约与 UI 基础库，改动与工具集/驱动层互不牵连 |
| `crates/navicat-ui-tools` | 由旧版 179 KB / 4,442 行 `tools.rs` 拆分为 4 个子模块：数据搬运、治理、分析、运维/AI（纯 `egui`） | 消除单文件编译热点，与 `navicat-ui-workspace` 及基础设施层并行编译 |
| `crates/navicat-app`（package / bin：`navicat-rs`） | 薄组合根、`--selftest` 入口、`eframe::App` 壳体 | 收敛装配逻辑，保持 `Dockerfile`（`--selftest`）与 CI 零改动兼容 |

**增量与跨平台构建收益**

- **改动局部重编译**：修改 `navicat-ui-workspace` 或 `navicat-ui-tools` 中任一界面，不会触发 `rusqlite`（C 源码）、`postgres` 或 `NotoSansSC-Regular.ttf` 大字体的重新编译与缓存失效。
- **宽 DAG 并行调度**：`navicat-domain` 产出 `.rmeta` 后，`navicat-infra-db`、`navicat-infra-storage`、`navicat-ui-kit`、`navicat-ui-workspace` 与 `navicat-ui-tools` 可同步推进编译。
- **更干净的跨平台依赖图**：`winapi` DPAPI 仅在 `cfg(windows)` 下解析，Linux Docker 容器与 macOS universal CI 构建路径更轻更稳；`default-members` 保持 `cargo build` / `cargo run` 开箱即用。
- **分层 Profile 提效**：开发态依赖保持 `opt-level = 2` 且仅输出 `line-tables-only` 调试信息以兼顾运行流畅与链接速度；`[profile.release-fast]` 服务快速验证，最终发布使用 `[profile.release]` + `thin LTO`。

## 图形界面（GUI）

- **纯 Rust + egui/eframe**：单文件 exe，无需 WebView，双击即用；内嵌中文字体，无缺字方框。
- **三区布局**：菜单栏 / 工具栏 / 标签栏 / 左侧连接与对象树 / 右侧功能页 / 状态栏。
- **对象树**：连接 → 表 / 视图 / 备份 / 模型 / 用户；可缩放（`− 100% ＋`、`Ctrl+滚轮`、设置页滑杆）、可分组独立折叠。
- **多标签**：数据表、查询、设计、ER、构建器及各工具页并行打开，互不干扰。
- **多主题**：`查看 → 主题` 或 `设置 → 主题` 切换，选择持久化。

## 支持的平台

| 平台 | 状态 | 说明 |
|---|---|---|
| Windows x64 | ✅ 已构建验证 | 推荐 MSVC 工具链；Release 提供预编译可执行文件与 zip |
| macOS（Intel / Apple Silicon） | ✅ CI 构建（universal） | 由 `release.yml` 产出通用二进制（含 ad-hoc 签名） |
| Linux（X11 / Wayland） | ✅ CI 构建 | 由 `release.yml` 在 `ubuntu-22.04` 产出 x64 压缩包（glibc 2.35，需系统 GUI 依赖） |

程序基于 `eframe/egui`，三大桌面平台使用同一套源码；配置文件按平台写入各自的标准目录（见「工作区与数据目录」）。

## 构建

需要 Rust **1.89+**（推荐 stable，`edition = "2021"`）。

```bash
cargo build --release
```

### Windows（MSVC）

```powershell
# 需已安装 Visual Studio Build Tools（含 C++ 与 Windows SDK）
cargo build --release
```

### macOS

```bash
xcode-select --install   # 首次可需安装命令行工具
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

## 预编译 / 跨平台产物

- **Releases**：<https://github.com/shuying-code/navicat-rs/releases>（Windows x64 可执行文件/zip、macOS universal tar.gz、Linux x64 tar.gz）。
- **统一发布工作流**：`.github/workflows/release.yml`（`Release Build`）支持手动触发及 `vXX.XX.XX` 标签触发，自动递增版本号并并行构建 Windows (`windows-latest`) / macOS universal (`macos-latest`) / Linux x64 (`ubuntu-22.04`, glibc 2.35) 产物与 GHCR 镜像，自动生成 `SHA256SUMS.txt` 并附加到 Release。
- **容器镜像（GHCR）**：

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## 使用

```bash
navicat-rs              # 启动 GUI
navicat-rs --selftest   # 无头自检（SQLite 引擎层 + 关键功能，22 项）
```

首次启动会自动创建「示例数据库 (SQLite)」（4 张表 + 1 个视图 + 演示数据）。左侧对象树双击表即可浏览；顶部工具条可打开查询 / 设计表 / ER 图 / 查询构建 / 传输 / 导入 / 导出 / 备份 / 监控 / 图表 / 剖析 / AI 等全部页面。

## 配置

界面主题、自动提交、删除确认、树缩放、连接列表与历史等设置持久化在本地 JSON 配置文件中（见「工作区与数据目录」），损坏或越界配置值会在启动时自动校正。

**环境变量（可选）**：

| 变量 | 说明 |
|---|---|
| `NAVICAT_RS_THEME` | 启动时指定主题：`light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` 打开示例查询与表；`all` 打开全部功能页（用于截图 / 验收） |
| `NAVICAT_RS_TAB` | 配合 demo，切换到标题包含该子串的标签页 |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | 操作系统标准配置目录定位变量（按平台自动读取） |

## 工作区与数据目录

配置与状态（连接、历史、收藏、主题、设置）保存在各平台的用户配置目录：

| 平台 | 配置文件路径 |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` 或 `~/.config/navicat-rs/navicat-rs.json` |

默认导出与备份目录为 `~/Documents/navicat-rs`（Windows 为 `%USERPROFILE%\Documents\navicat-rs`）。

### 安全与低配设备

- **连接密码保护**：Windows 上使用 **DPAPI** 加密存储；macOS / Linux 上依赖目录 `0700` / 文件 `0600` 权限隔离其他本机用户（不伪装成加密）；配置文件以临时文件 + 原子替换写入，避免坏档（解析失败时保留 `.json.corrupt` 现场）。逐连接提供「保存密码」开关。
- **导出防注入**：CSV 导出的单元格自动中和 `= / + / - / @` 公式前缀；HTML 报表对标题与单元格做转义，防止 XSS。
- **PostgreSQL 安全边界**：SSL/TLS 与 SSH 隧道当前未编译/未实现，开启时**明确拒绝连接**而不是静默明文传输；现有实现仅支持明文直连（内网/本机场景）。
- **低配与老设备适配**：初始窗口 960×540、最小 760×440（适配 1024×600 小屏）；表格分页浏览（每页 10–5000 行，默认 200）；查询结果分批渲染（每批 200 行、界面最多 5000 行）；Release 启用 thin-LTO + `strip`，二进制更小。

## API / CLI 与后端概览

### 数据库后端

| 引擎 | 状态 |
|---|---|
| SQLite | **完全真实**：连接、查询、CRUD、DDL、脚本、外键、PRAGMA（`rusqlite` bundled，跨平台） |
| PostgreSQL | **真实网络协议**：连接测试 + 真实查询（纯 Rust `postgres` 驱动；SSL/TLS 与 SSH 隧道尚未实现，开启时明确拒绝连接） |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / 达梦 / ODBC | 连接配置 + 离线演示 schema（界面 / 工作流完整；驱动层已抽象，可按 `crates/navicat-infra-db/src/realdb.rs` 模式逐个接入） |

### 命令行参数

| 参数 | 说明 |
|---|---|
| （无） | 启动 GUI |
| `--selftest` | 无头运行功能自检，打印 `[PASS]/[FAIL]` 并以退出码返回结果（0=全通过） |

## 项目结构

仓库已拆分为 **7-Crate 并行 Cargo Workspace**（DDD 四层架构 + 独立 GUI 组合根）：

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         领域层：数据模型 (model.rs)、引擎 trait (engine.rs)、SQL/文件工具 (sql.rs / fs.rs)、状态 (state.rs)
│   ├── navicat-ui-kit/         UI 基础库：多主题配色 (theme.rs)、中文字体安装 (fonts.rs)、公共组件 (widgets.rs)
│   ├── navicat-infra-db/       基础设施（数据库）：SQLite 引擎 (db.rs)、PostgreSQL 驱动 (realdb.rs)、无头自检 (selftest.rs)
│   ├── navicat-infra-storage/  基础设施（存储）：跨平台配置 (store.rs)、DPAPI/权限凭据保护 (secrets.rs)、原子写入 (fsutil.rs)
│   ├── navicat-ui-workspace/   工作区界面：对象树 / 数据表 / SQL 查询 / 表设计器 / ER 图 / 查询构建器
│   ├── navicat-ui-tools/       工具集界面：数据分析 / 数据搬运 / 数据治理 / 运维与 AI
│   └── navicat-app/            启动入口（package/bin: navicat-rs）：窗口壳体 (main.rs) 与 HostServices 装配 (services.rs)
├── assets/                     内嵌中文字体 (NotoSansSC-Regular.ttf) 与预览截图
├── docs/                       操作手册、逆向分析、功能矩阵、架构映射、验收与发布说明
├── .github/workflows/          统一发布工作流 (release.yml) 与 Issue 模板
├── Dockerfile                  容器镜像构建
├── .editorconfig / .gitattributes / rustfmt.toml   代码风格与换行统一
├── CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md   协作、安全与行为准则
└── CHANGELOG.md / LICENSE      变更日志与 MIT 许可证
```

## 验收

- `--selftest` 覆盖引擎与关键功能共 **22 项，全部通过**。
- `cargo test` 单元测试覆盖安全边界（配置原子写入、查询行数上限、备份还原、CSV 公式中和、HTML XSS 转义、JSON 整批回滚、脚本事务回滚、凭据往返）。
- 6 套主题逐一截图核对正文 / 加粗标题 / 表头 / 按钮文字可读性（见 `assets/themes.png`）。
- 统一发布工作流 `release.yml` 覆盖 Windows / macOS universal / Linux x64 三平台构建与 GHCR 镜像。

## 常见问题（FAQ）

**Q：需要 Navicat 账号或授权吗？**
不需要。程序启动即进主界面，无登录 / 激活 / 试用提示。

**Q：数据存在哪里？**
见「工作区与数据目录」；Windows 为 `%APPDATA%\navicat-rs\navicat-rs.json`，数据库本身由你连接的 SQLite 文件决定。

**Q：为什么 macOS 二进制在 CI 里构建？**
本机为 Windows，macOS 通用二进制由 GitHub Actions 的 `macos-latest` 产出（见 `.github/workflows/release.yml`）。

**Q：某个非 SQLite 引擎能真正连接吗？**
当前 SQLite 完全真实、PostgreSQL 为真实网络协议；其余引擎为连接配置 + 离线演示库，可按 `crates/navicat-infra-db/src/realdb.rs` 扩展。

**Q：暗色主题下文字看不清？**
已修复：所有主题下正文、加粗标题、表头、按钮文字均按对比度取色；如仍有异常请附截图反馈。

## 问题反馈（Issues）

遇到问题或有建议？欢迎通过 GitHub Issues 反馈：<https://github.com/shuying-code/navicat-rs/issues/new/choose>。提交前请先阅读 **[使用反馈指南](docs/FEEDBACK.md)**。

- **🐞 Bug / 问题反馈**：可复现的功能异常、崩溃、报错
- **💡 功能建议**：新功能或改进
- **❓ 使用咨询 / 反馈**：用法、配置与一般性反馈

> 维护者通常**每周集中处理一次** issue。反馈越具体（版本、系统、复现步骤、报错、最小样例），修复越快。

## 更新摘要

- **7-Crate 并行 Workspace（v0.2.0）**：拆分为 `navicat-domain`、`navicat-ui-kit`、`navicat-infra-db`、`navicat-infra-storage`、`navicat-ui-workspace`、`navicat-ui-tools`、`navicat-app` 7 个独立 Crate，编译并行度更高、DDD 边界更清晰。
- **统一发布流程**：GitHub Actions 统一为单个 `.github/workflows/release.yml`（`Release Build`），自动递增 `vXX.XX.XX` 标签，并行构建 Windows / macOS universal / Linux x64 产物与 GHCR 镜像并生成 `SHA256SUMS.txt`。
- **源码逐行中文注释**：核心源码均补充中文注释，方便阅读与二次开发。
- **安全与稳定性加固**：Windows DPAPI 密码保护、macOS/Linux `0700`/`0600` 权限、配置原子写入、CSV 公式中和、HTML XSS 转义、事务回滚与 5000 行渲染上限。
- **品牌与主题**：页面品牌统一为 **navicat-rs**（去除「复刻」文案），内置 6 套高对比度主题。
- 详见根目录 [CHANGELOG.md](CHANGELOG.md) 与 [docs/06_十次迭代记录.md](docs/06_十次迭代记录.md)。

## 文档

| 文件 | 内容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) | 面向用户的完整操作手册（启动 / 连接 / 数据表 / 查询 / 设计 / 数据搬运 / 运维 / FAQ） |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual (mirror of the Chinese manual) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | 安装包解包、技术栈与特性清单 |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | 能力域 → 实现状态的完整矩阵 |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | 全部功能开放的实现与代码级核验 |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | 工程结构与模块映射 |
| [docs/05_验收报告.md](docs/05_验收报告.md) | 构建 / 自检 / 截图 / 覆盖度验收 |
| [docs/06_十次迭代记录.md](docs/06_十次迭代记录.md) | 迭代过程与关键修复 |
| [docs/07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | 覆盖度核对与后续项 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用反馈指南 |
| [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) | v0.1.0 发布说明 |
| [docs/README.md](docs/README.md) | 文档索引 |
| [CHANGELOG.md](CHANGELOG.md) | 版本变更日志 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 贡献指南 |
| [SECURITY.md](SECURITY.md) | 安全策略 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行为准则 |

## 说明

- 本项目为独立的界面与工作流实现，不包含、不调用任何第三方商业软件的二进制或许可证。
- 「全部功能免费开放」指本工程自身不设任何授权或权限限制。
- SQLite 为完全真实的本地后端；PostgreSQL 已接入真实网络协议；其余引擎当前为连接配置 + 离线演示数据，可按 `crates/navicat-infra-db/src/realdb.rs` 扩展。

## 许可

[MIT](LICENSE)

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ 返回顶部</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>
