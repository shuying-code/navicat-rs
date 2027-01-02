<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>跨平台单文件数据库管理桌面客户端 · Rust + egui/eframe · 零 WebView</b><br />
  界面与工作流参考 Navicat Premium 18 —— 多引擎、6 套高对比主题、全部本地功能免费开放。</p>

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
    <a href="#-核心亮点"><b>核心亮点</b></a> ·
    <a href="#-界面预览"><b>界面预览</b></a> ·
    <a href="#-架构设计"><b>架构设计</b></a> ·
    <a href="#-快速开始"><b>快速开始</b></a> ·
    <a href="#-功能与边界"><b>功能与边界</b></a> ·
    <a href="#-安全与配置"><b>安全与配置</b></a> ·
    <a href="#-常见问题"><b>FAQ</b></a> ·
    <a href="#-参与贡献与反馈"><b>反馈</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 下载最新版</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/用户操作手册.md">📖 用户手册</a> ·
    <a href="CHANGELOG.md">📜 更新日志</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目录导航 / Table of Contents</kbd></summary>
  <ul>
  <li><a href="#-核心亮点">核心亮点</a></li>
  <li><a href="#-界面预览">界面预览</a></li>
  <li><a href="#-架构设计">架构设计</a></li>
  <li><a href="#-快速开始">快速开始</a></li>
  <li><a href="#-功能与边界">功能与边界</a></li>
  <li><a href="#-安全与配置">安全与配置</a></li>
  <li><a href="#-常见问题">FAQ</a></li>
  <li><a href="#-参与贡献与反馈">反馈</a></li>
  <li><a href="#contributors-trends">贡献者与趋势</a></li>
  </ul>
</details>

---

> [!TIP]
> **本地优先 · 全部功能免费开放**  
> 本项目为独立实现，不连接任何云端、不含登录、订阅、试用、遥测。**所有本地数据库管理功能对任何人无条件可用。**

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 单文件 · 零 WebView</h3>
      <p>纯 Rust + <code>egui/eframe</code> 构建，双击即用，内嵌 <code>NotoSansSC-Regular.ttf</code> 中文字体无缺字方框；小屏（1024×600）与低配设备同样流畅。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ 多引擎与完整工作流</h3>
      <p>SQLite 完全真实（bundled）、PostgreSQL 真实网络协议；涵盖分页内联编辑、Explain 计划树、ER 图、可视化查询构建器、模型同步、数据泵与报表。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 套高对比度主题</h3>
      <p>内置浅色 / 深色 / 午夜蓝 / 森林 / 暖沙 / 石墨，任意主题下正文、加粗标题、表头与按钮文字均按对比度取色并持久化。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 凭据安全与导出防注入</h3>
      <p>Windows 使用 <b>DPAPI</b> 加密连接密码，macOS/Linux 采用 <code>0700</code>/<code>0600</code> 权限隔离；配置文件原子写入；CSV 公式中和与 HTML XSS 转义。</p>
    </td>
  </tr>
</table>

---

## 🖼️ 界面预览

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="navicat-rs 欢迎页" />
      <br /><sub><b>欢迎页与工作区</b> · 多标签 / 对象树缩放 / 分组折叠</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="navicat-rs 6 套高对比度主题" />
      <br /><sub><b>6 套高对比度主题</b> · 浅色 / 深色 / 午夜蓝 / 森林 / 暖沙 / 石墨</sub>
    </td>
  </tr>
</table>

---

## 🏗️ 架构设计

**DDD 四层架构与 7-Crate 并行 Cargo Workspace**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · 组合根 / 窗口壳体 / HostServices)"]
    UIW["navicat-ui-workspace (对象树 / 数据网格 / SQL 查询 / 表设计器 / ER 图)"]
    UIT["navicat-ui-tools (数据搬运 / 治理 / 分析 / 运维与 AI)"]
    KIT["navicat-ui-kit (6 套主题 / 内嵌中文字体 / 公共组件)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (原子 JSON / DPAPI / 文件工具)"]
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

### 技术栈总览

| 层 / 类别 | 技术 / 说明 |
|---|---|
| GUI 框架 | `egui 0.29` / `eframe 0.29`（`glow` + `default_fonts`，无 WebView） |
| 字体与资源 | 内嵌 `assets/NotoSansSC-Regular.ttf`（跨平台无缺字方框） |
| 数据库驱动 | `rusqlite 0.31`（`bundled` + `backup`，SQLite）；`postgres 0.19`（纯 Rust PostgreSQL 协议） |
| 凭据保护 | `winapi 0.3`（Windows DPAPI）；macOS / Linux 目录 `0700` / 文件 `0600` 权限隔离 |
| 序列化与数据 | `serde` / `serde_json` / `csv` / `base64` |
| 容器镜像 | `Dockerfile`（`rust:1-bookworm` + `debian:bookworm-slim`，内置 `--selftest`） |
| 发布构建 | Rust `1.89+`、`edition = "2021"`、thin-LTO、`strip = true` |

<details>
<summary><b>🧩 展开查看 7-Crate 编译拆分收益与目录结构</b></summary>

| 层级 / Crate | 隔离的重依赖或解耦边界 | 直接收益 |
|---|---|---|
| `crates/navicat-domain` | 数据模型、`DbEngine` trait、SQL/文件工具、`WorkspaceState`、`UiDrawCtx` | 打破 `NavicatApp <-> ui` 循环依赖，极速产出 `.rmeta` |
| `crates/navicat-ui-kit` | 6 套主题、公共组件、`include_bytes!` 内嵌数 MB 中文字体 | 冻结字体大对象，日常改动不反复打包进缓存 |
| `crates/navicat-infra-db` | `rusqlite`（bundled C 编译）、纯 Rust `postgres`、无头 `run_selftest()` | 隔离 C 编译开销，支持无 GUI `cargo test -p navicat-infra-db` |
| `crates/navicat-infra-storage` | 原子 JSON 配置、CSV/文件工具、`cfg(windows)` `winapi` DPAPI | Linux/macOS CI 免受 Windows 依赖拖累 |
| `crates/navicat-ui-workspace` | 对象树、数据网格、SQL 编辑器、表设计器、ER 图、查询构建器 | 纯 `egui`，与驱动/工具集解耦 |
| `crates/navicat-ui-tools` | 拆分为 4 子模块：数据搬运、治理、分析、运维/AI | 消除旧版 179 KB 单文件热点，4 路并行编译 |
| `crates/navicat-app` | 薄组合根、`--selftest` 入口、`eframe::App` 壳体 | 保持 `Dockerfile` 与 CI 零改动兼容 |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         领域层：model / engine / sql / fs / state
│   ├── navicat-ui-kit/         UI 基础库：theme / fonts / widgets
│   ├── navicat-infra-db/       数据库：SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  存储：store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   工作区界面：对象树 / 数据表 / SQL / 设计器 / ER / 构建器
│   ├── navicat-ui-tools/       工具集界面：分析 / 搬运 / 治理 / 运维与 AI
│   └── navicat-app/            启动入口（package/bin: navicat-rs）
├── assets/                     NotoSansSC-Regular.ttf 与预览截图
├── docs/                       操作手册、分析、功能矩阵、架构映射、验收与发布说明
├── .github/workflows/          统一发布工作流 (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

## 💻 支持的平台

| 平台 | 状态 | 说明 |
|---|---|---|
| Windows x64 | ✅ 已构建验证 | 推荐 MSVC 工具链；Release 提供预编译可执行文件与 zip |
| macOS（Intel / Apple Silicon） | ✅ CI 构建（universal） | 由 `release.yml` 产出通用二进制（含 ad-hoc 签名） |
| Linux（X11 / Wayland） | ✅ CI 构建 | 由 `release.yml` 在 `ubuntu-22.04` 产出 x64 压缩包（glibc 2.35） |

---

## 🚀 快速开始

```bash
# 直接运行
navicat-rs              # 启动 GUI（首次自动创建「示例数据库 (SQLite)」：4 张表 + 1 个视图）
navicat-rs --selftest   # 无头自检（SQLite 引擎层 + 关键功能，22 项）

# 容器镜像（GHCR）
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### 源码构建（Rust 1.89+）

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

> 预编译产物下载：[Releases](https://github.com/shuying-code/navicat-rs/releases)（含 `SHA256SUMS.txt`）。

---

## 📖 功能与边界

- **数据表**：分页浏览（10–5000 行/页，默认 200）、过滤、内联编辑、增删行、点击表头排序、全量导出。
- **SQL 查询**：多语句执行、<kbd>Ctrl</kbd>+<kbd>Enter</kbd>、多结果网格（每批 200 行、最多 5000 行）、Explain 计划树、SQL 美化、大纲/重构建议与查询历史。
- **设计与建模**：表结构设计器（列编辑 → DDL）、ER 图、查询构建器、模型设计器（概念/逻辑/物理 · 反向工程 · 对比 · 同步）。
- **数据搬运**：数据传输（列映射 + WHERE）、数据/结构同步、导入向导（CSV/JSON/SQL）、导出向导（CSV/JSON/SQL/HTML）、数据泵。
- **运维与增强**：备份/还原（含内存库 `VACUUM INTO`）、服务器监控、数据剖析、模式分析、数据生成、数据脱敏、图表、数据字典、报表、对象管理、跨全表列值搜索、AI 助手、自动化/计划任务、代码片段。
- **有意不实现**：需要账号或付费的云端同步 / 团队协作 / 云端自动化 / 云端报表。

### 数据库引擎支持状态

| 引擎 | 状态 |
|---|---|
| SQLite | **完全真实**：连接、查询、CRUD、DDL、脚本、外键、PRAGMA（`rusqlite` bundled） |
| PostgreSQL | **真实网络协议**：连接测试 + 真实查询（纯 Rust `postgres`；SSL/TLS 与 SSH 隧道未实现，开启时明确拒绝连接） |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / 达梦 / ODBC | 连接配置 + 离线演示 schema（可按 `crates/navicat-infra-db/src/realdb.rs` 逐个接入） |

---

## ⚙️ 安全与配置

| 平台 | 配置文件路径 |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` 或 `~/.config/navicat-rs/navicat-rs.json` |

默认导出与备份目录为 `~/Documents/navicat-rs`（Windows 为 `%USERPROFILE%\Documents\navicat-rs`）。

<details>
<summary><b>展开查看环境变量、安全边界与低配适配详情</b></summary>

| 变量 | 说明 |
|---|---|
| `NAVICAT_RS_THEME` | 启动主题：`light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` 打开示例查询与表；`all` 打开全部功能页 |
| `NAVICAT_RS_TAB` | 配合 demo，切换到标题包含该子串的标签页 |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | 操作系统标准配置目录定位变量 |

- **凭据保护**：Windows DPAPI；macOS / Linux 目录 `0700` / 文件 `0600`；配置文件临时文件 + 原子替换写入（损坏保留 `.json.corrupt`）。
- **防注入**：CSV 导出自动中和 `= / + / - / @` 公式前缀；HTML 报表转义防 XSS。
- **PostgreSQL 安全边界**：SSL/TLS 与 SSH 隧道未实现，开启时明确拒绝连接而非静默明文。
- **低配适配**：初始窗口 960×540、最小 760×440（适配 1024×600 小屏）；Release 启用 thin-LTO + `strip`。
- **验收**：`--selftest` 22 项全部通过；单元测试覆盖原子写入、行数上限、备份还原、CSV/HTML 防注入、事务回滚与凭据往返。

</details>

---

## ❓ 常见问题

<details>
<summary><b>需要 Navicat 账号或授权吗？</b></summary>
不需要。程序启动即进主界面，无登录 / 激活 / 试用提示。
</details>

<details>
<summary><b>为什么 macOS 二进制在 CI 里构建？</b></summary>
本机为 Windows，macOS 通用二进制由 GitHub Actions 的 `macos-latest` 产出（见 `.github/workflows/release.yml`）。
</details>

<details>
<summary><b>某个非 SQLite 引擎能真正连接吗？</b></summary>
当前 SQLite 完全真实、PostgreSQL 为真实网络协议；其余引擎为连接配置 + 离线演示库，可按 `crates/navicat-infra-db/src/realdb.rs` 扩展。
</details>

<details>
<summary><b>暗色主题下文字看不清？</b></summary>
已修复：所有主题下正文、加粗标题、表头、按钮文字均按对比度取色；如仍有异常请附截图反馈。
</details>

---

## 📚 文档与许可

<details>
<summary><b>展开查看完整文档索引</b></summary>

| 文件 | 内容 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 完整用户操作手册（中 / 英） |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | 安装包解包、技术栈与特性清单 |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | 能力域 → 实现状态矩阵 |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | 全部功能开放的实现核验 |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | 工程结构与模块映射 |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | 验收、迭代与差距记录 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | 反馈指南、发布说明与文档索引 |

</details>

> 本项目为独立的界面与工作流实现，不包含、不调用任何第三方商业软件的二进制或许可证。「全部功能免费开放」指本工程自身不设任何授权或权限限制。

## 🤝 参与贡献与反馈

欢迎前往 [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) 反馈问题（维护者通常每周集中处理一次），提交前请先阅读 [使用反馈指南](docs/FEEDBACK.md)。

- 📜 [更新日志](CHANGELOG.md) · 🤝 [贡献指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行为准则](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 贡献者与趋势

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
  <p>⭐ 如果 <b>navicat-rs</b> 对你有帮助，欢迎点一颗 Star 支持开源开发！</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回顶部</a>)</p>
