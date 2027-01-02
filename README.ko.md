<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>크로스 플랫폼 단일 파일 데이터베이스 관리 데스크톱 클라이언트 · Rust + egui/eframe · Zero WebView</b><br />
  UI 및 워크플로우는 Navicat Premium 18을 참고 — 멀티 엔진, 6종 고대비 테마, 모든 로컬 기능 무료 개방.</p>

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
    <a href="#highlights"><b>핵심 특징</b></a> ·
    <a href="#preview"><b>미리보기</b></a> ·
    <a href="#architecture"><b>아키텍처</b></a> ·
    <a href="#quick-start"><b>빠른 시작</b></a> ·
    <a href="#features"><b>기능 및 범위</b></a> ·
    <a href="#config"><b>보안 및 설정</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>피드백</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 최신 버전 다운로드</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Issue 제출</a> ·
    <a href="docs/用户操作手册.md">📖 사용자 매뉴얼</a> ·
    <a href="CHANGELOG.md">📜 변경 기록</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 목차</kbd></summary>
  <ul>
  <li><a href="#highlights">핵심 특징</a></li>
  <li><a href="#preview">미리보기</a></li>
  <li><a href="#architecture">아키텍처</a></li>
  <li><a href="#quick-start">빠른 시작</a></li>
  <li><a href="#features">기능 및 범위</a></li>
  <li><a href="#config">보안 및 설정</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">피드백</a></li>
  <li><a href="#contributors-trends">기여자 및 트렌드</a></li>
  </ul>
</details>

---

> [!TIP]
> **로컬 우선 · 모든 기능 무료 개방**  
> 이 프로젝트는 독립적인 구현으로 클라우드 연결, 로그인, 구독, 체험판, 텔레메트리를 포함하지 않습니다. **모든 로컬 데이터베이스 관리 기능은 누구에게나 조건 없이 무료로 제공됩니다.**

---

<a id="highlights"></a>

## ✨ 핵심 특징

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 단일 파일 · Zero WebView</h3>
      <p>순수 Rust + <code>egui/eframe</code>으로 빌드되어 바로 실행할 수 있습니다. <code>NotoSansSC-Regular.ttf</code> 폰트를 내장해 글자 깨짐을 방지하며, 작은 화면(1024×600)과 저사양 장치에서도 부드럽게 동작합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ 멀티 엔진과 완전한 워크플로우</h3>
      <p>SQLite 완전 네이티브 지원(bundled) 및 PostgreSQL 실제 네트워크 프로토콜 지원. 페이지네이션 인라인 편집, Explain 실행 계획 트리, ER 다이어그램, 비주얼 쿼리 빌더, 모델 동기화, 데이터 펌프, 리포트를 포함합니다.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6종 고대비 테마</h3>
      <p>라이트 / 다크 / 미드나잇 / 포레스트 / 샌드 / 그라파이트 테마 내장. 어떤 테마에서도 본문, 굵은 제목, 테이블 헤더, 버튼 텍스트의 대비를 최적화하고 설정을 영구 저장합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 자격 증명 보안 및 인젝션 방지</h3>
      <p>Windows에서는 <b>DPAPI</b>로 연결 비밀번호를 암호화하고, macOS/Linux에서는 <code>0700</code>/<code>0600</code> 권한으로 격리합니다. 설정 파일 원자적 쓰기, CSV 수식 무력화 및 HTML XSS 이스케이프를 지원합니다.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ 화면 미리보기

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="navicat-rs 환영 화면" />
      <br /><sub><b>환영 화면과 워크스페이스</b> · 멀티 탭 / 객체 트리 확대·축소 / 그룹 접기</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="navicat-rs 6종 고대비 테마" />
      <br /><sub><b>6종 고대비 테마</b> · 라이트 / 다크 / 미드나잇 / 포레스트 / 샌드 / 그라파이트</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ 아키텍처 설계

**DDD 4계층 아키텍처 및 7-Crate 병렬 Cargo Workspace**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · 조합 루트 / 윈도우 셸 / HostServices)"]
    UIW["navicat-ui-workspace (객체 트리 / 데이터 그리드 / SQL 쿼리 / 테이블 디자이너 / ER 다이어그램)"]
    UIT["navicat-ui-tools (데이터 전송 / 거버넌스 / 분석 / 운영 및 AI)"]
    KIT["navicat-ui-kit (6종 테마 / 내장 폰트 / 공용 위젯)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (원자적 JSON / DPAPI / 파일 유틸)"]
    DOM["navicat-domain (모델 / DbEngine trait / SQL 유틸 / WorkspaceState)"]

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

### 기술 스택 개요

| 계층 / 분류 | 기술 / 설명 |
|---|---|
| GUI 프레임워크 | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, WebView 없음) |
| 폰트 및 리소스 | `assets/NotoSansSC-Regular.ttf` 내장 (크로스 플랫폼 글자 깨짐 방지) |
| DB 드라이버 | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (순수 Rust PostgreSQL 프로토콜) |
| 자격 증명 보호 | `winapi 0.3` (Windows DPAPI); macOS / Linux 디렉터리 `0700` / 파일 `0600` 권한 격리 |
| 직렬화 및 데이터 | `serde` / `serde_json` / `csv` / `base64` |
| 컨테이너 이미지 | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, `--selftest` 내장) |
| 릴리즈 빌드 | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 7-Crate 빌드 분할 이점 및 디렉터리 구조 펼치기</b></summary>

| 계층 / Crate | 격리된 무거운 의존성 또는 디커플링 경계 | 직접적인 이점 |
|---|---|---|
| `crates/navicat-domain` | 데이터 모델, `DbEngine` trait, SQL/파일 유틸, `WorkspaceState`, `UiDrawCtx` | `NavicatApp <-> ui` 순환 의존성 해소, 빠른 `.rmeta` 생성 |
| `crates/navicat-ui-kit` | 6종 테마, 공용 위젯, `include_bytes!` 내장 수 MB 폰트 | 대용량 폰트 객체를 고정하여 일상 수정 시 재패키징 방지 |
| `crates/navicat-infra-db` | `rusqlite` (bundled C 컴파일), 순수 Rust `postgres`, 헤드리스 `run_selftest()` | C 컴파일 비용 격리, GUI 없이 `cargo test -p navicat-infra-db` 가능 |
| `crates/navicat-infra-storage` | 원자적 JSON 설정, CSV/파일 유틸, `cfg(windows)` `winapi` DPAPI | Linux/macOS CI가 Windows 의존성 부담을 받지 않도록 분리 |
| `crates/navicat-ui-workspace` | 객체 트리, 데이터 그리드, SQL 편집기, 테이블 디자이너, ER 다이어그램, 쿼리 빌더 | 순수 `egui`, 드라이버 및 도구 모음과 분리 |
| `crates/navicat-ui-tools` | 4개 하위 모듈로 분할: 데이터 전송, 거버넌스, 분석, 운영/AI | 구버전 179 KB 단일 파일 병목 해소, 4way 병렬 컴파일 |
| `crates/navicat-app` | 얇은 조합 루트, `--selftest` 진입점, `eframe::App` 셸 | `Dockerfile` 및 CI 무변경 호환 유지 |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         도메인 계층: model / engine / sql / fs / state
│   ├── navicat-ui-kit/         UI 기반: theme / fonts / widgets
│   ├── navicat-infra-db/       데이터베이스: SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  스토리지: store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   워크스페이스 UI: 객체 트리 / 그리드 / SQL / 디자이너 / ER / 빌더
│   ├── navicat-ui-tools/       도구 UI: 분석 / 전송 / 거버넌스 / 운영 및 AI
│   └── navicat-app/            실행 진입점 (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf 및 미리보기 스크린샷
├── docs/                       매뉴얼, 분석, 기능 매트릭스, 아키텍처 매핑, 검수 및 릴리즈 노트
├── .github/workflows/          통합 릴리즈 워크플로우 (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 지원 플랫폼

| 플랫폼 | 상태 | 설명 |
|---|---|---|
| Windows x64 | ✅ 빌드 및 검증 완료 | MSVC 툴체인 권장; Releases에서 사전 빌드 실행 파일 및 zip 제공 |
| macOS (Intel / Apple Silicon) | ✅ CI 빌드 (universal) | `release.yml`에서 유니버설 바이너리 생성 (ad-hoc 서명 포함) |
| Linux (X11 / Wayland) | ✅ CI 빌드 | `release.yml`이 `ubuntu-22.04`에서 x64 압축본 생성 (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 빠른 시작

```bash
# 직접 실행
navicat-rs              # GUI 실행 (최초 실행 시 샘플 SQLite DB 자동 생성: 테이블 4개 + 뷰 1개)
navicat-rs --selftest   # 헤드리스 셀프 테스트 (SQLite 엔진 계층 + 핵심 기능, 22개 항목)

# 컨테이너 이미지 (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### 소스 빌드 (Rust 1.89+)

```bash
# Windows (MSVC는 Visual Studio Build Tools 필요) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> 사전 빌드 바이너리 다운로드: [Releases](https://github.com/shuying-code/navicat-rs/releases) (`SHA256SUMS.txt` 포함).

---

<a id="features"></a>

## 📖 기능 및 범위

- **데이터 테이블**: 페이지네이션 탐색(10–5000행/페이지, 기본 200), 필터, 인라인 편집, 행 추가/삭제, 헤더 클릭 정렬, 전체 내보내기.
- **SQL 쿼리**: 다중 문장 실행, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, 다중 결과 그리드(배치당 200행, 최대 5000행), Explain 실행 계획 트리, SQL 포맷터, 아웃라인/리팩토링 제안 및 쿼리 기록.
- **설계 및 모델링**: 테이블 구조 디자이너(컬럼 편집 → DDL), ER 다이어그램, 쿼리 빌더, 모델 디자이너(개념/논리/물리 · 리버스 엔지니어링 · 비교 · 동기화).
- **데이터 이동**: 데이터 전송(컬럼 매핑 + WHERE), 데이터/구조 동기화, 가져오기 마법사(CSV/JSON/SQL), 내보내기 마법사(CSV/JSON/SQL/HTML), 데이터 펌프.
- **운영 및 확장**: 백업/복원(메모리 DB `VACUUM INTO` 포함), 서버 모니터링, 데이터 프로파일링, 스키마 분석, 데이터 생성, 데이터 마스킹, 차트, 데이터 사전, 리포트, 객체 관리, 전체 테이블 컬럼 검색, AI 어시스턴트, 자동화/예약 작업, 코드 스니펫.
- **의도적 미구현**: 계정이나 결제가 필요한 클라우드 동기화 / 팀 협업 / 클라우드 자동화 / 클라우드 리포트.

### 데이터베이스 엔진 지원 상태

| 엔진 | 상태 |
|---|---|
| SQLite | **완전 네이티브**: 연결, 쿼리, CRUD, DDL, 스크립트, 외래 키, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **실제 네트워크 프로토콜**: 연결 테스트 + 실제 쿼리 (순수 Rust `postgres`; SSL/TLS 및 SSH 터널 미구현, 활성화 시 명시적으로 연결 거부) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | 연결 설정 + 오프라인 데모 schema (`crates/navicat-infra-db/src/realdb.rs`에서 순차 연동 가능) |

---

<a id="config"></a>

## ⚙️ 보안 및 설정

| 플랫폼 | 설정 파일 경로 |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` 또는 `~/.config/navicat-rs/navicat-rs.json` |

기본 내보내기 및 백업 디렉터리는 `~/Documents/navicat-rs`(Windows는 `%USERPROFILE%\Documents\navicat-rs`)입니다.

<details>
<summary><b>환경 변수, 보안 경계 및 저사양 최적화 상세 펼치기</b></summary>

| 변수 | 설명 |
|---|---|
| `NAVICAT_RS_THEME` | 시작 테마: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` 샘플 쿼리와 테이블 열기; `all` 모든 기능 페이지 열기 |
| `NAVICAT_RS_TAB` | demo와 함께 사용하여 제목에 해당 문자열이 포함된 탭으로 전환 |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | OS 표준 설정 디렉터리 위치 변수 |

- **자격 증명 보호**: Windows DPAPI; macOS / Linux 디렉터리 `0700` / 파일 `0600`; 설정 파일은 임시 파일 + 원자적 교체 쓰기(손상 시 `.json.corrupt` 보존).
- **인젝션 방지**: CSV 내보내기 시 `= / + / - / @` 수식 접두사 자동 무력화; HTML 리포트 XSS 방지 이스케이프.
- **PostgreSQL 보안 경계**: SSL/TLS 및 SSH 터널 미구현으로, 활성화 시 평문으로 폴백하지 않고 명시적으로 연결을 거부합니다.
- **저사양 최적화**: 초기 창 960×540, 최소 760×440(1024×600 소형 화면 지원); Release에서 thin-LTO + `strip` 활성화.
- **검증**: `--selftest` 22개 항목 모두 통과; 단위 테스트로 원자적 쓰기, 행 수 제한, 백업/복원, CSV/HTML 인젝션 방지, 트랜잭션 롤백 및 자격 증명 왕복 검증.

</details>

---

<a id="faq"></a>

## ❓ 자주 묻는 질문

<details>
<summary><b>Navicat 계정이나 라이선스가 필요한가요?</b></summary>
필요 없습니다. 실행 즉시 메인 화면으로 진입하며 로그인 / 활성화 / 체험판 안내가 없습니다.
</details>

<details>
<summary><b>왜 macOS 바이너리는 CI에서 빌드하나요?</b></summary>
주 개발 환경이 Windows이므로 macOS 유니버설 바이너리는 GitHub Actions의 `macos-latest`에서 빌드합니다(`.github/workflows/release.yml` 참고).
</details>

<details>
<summary><b>SQLite 외의 엔진도 실제로 연결할 수 있나요?</b></summary>
현재 SQLite는 완전 네이티브, PostgreSQL은 실제 네트워크 프로토콜을 지원합니다. 나머지 엔진은 연결 설정 + 오프라인 데모 DB이며 `crates/navicat-infra-db/src/realdb.rs`에서 확장할 수 있습니다.
</details>

<details>
<summary><b>다크 테마에서 글자가 잘 안 보이지 않나요?</b></summary>
수정되었습니다. 모든 테마에서 본문, 굵은 제목, 테이블 헤더, 버튼 텍스트의 대비를 맞췄으며, 문제가 남는다면 스크린샷과 함께 제보해 주세요.
</details>

---

<a id="docs"></a>

## 📚 문서 및 라이선스

<details>
<summary><b>전체 문서 목록 펼치기</b></summary>

| 파일 | 내용 |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | 전체 사용자 매뉴얼 (중 / 영) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | 패키지 언패킹, 기술 스택 및 기능 목록 (중) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | 기능 영역 → 구현 상태 매트릭스 (중) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | 전체 기능 개방 구현 검증 (중) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | 프로젝트 구조 및 모듈 매핑 (중) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | 검수, 반복 개발 및 격차 기록 (중) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | 피드백 가이드, 릴리즈 노트 및 문서 색인 |

</details>

> 이 프로젝트는 독립적인 UI 및 워크플로우 구현으로, 제3자 상용 소프트웨어의 바이너리나 라이선스를 포함하거나 호출하지 않습니다. "모든 기능 무료 개방"은 본 프로젝트 자체에 어떤 라이선스나 권한 제한도 없다는 뜻입니다.

<a id="community"></a>

## 🤝 기여 및 피드백

버그나 제안은 [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose)에 남겨주세요(메인테이너가 보통 주 1회 집중 처리합니다). 제출 전에 [피드백 가이드](docs/FEEDBACK.md)를 먼저 읽어주세요.

- 📜 [변경 기록](CHANGELOG.md) · 🤝 [기여 가이드](CONTRIBUTING.md) · 🔐 [보안 정책](SECURITY.md) · ⚖️ [행동 강령](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 기여자 및 트렌드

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
  <p>⭐ <b>navicat-rs</b>가 도움이 되었다면 Star를 눌러 오픈소스 개발을 응원해 주세요!</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">더 많은 오픈소스 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 맨 위로</a>)</p>
