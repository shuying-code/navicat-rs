<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

**Rust + egui/eframe**로 작성된 **크로스 플랫폼 단일 파일** 데이터베이스 관리 데스크톱 클라이언트(UI/워크플로는 Navicat Premium 18 참고).
**모든 기능 무료 개방, 로그인·체험판·라이선스/권한 제한 없음.**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> **로컬 우선** 독립 구현으로 클라우드 연결·로그인·구독·체험판·텔레메트리가 없습니다.

![환영 화면](assets/screenshot-welcome.png)

---

## navicat-rs를 선택하는 이유(왜 "무제한"인가)

Navicat의 유료/로그인 제한은 주로 **클라우드/구독** 기능에 대한 것입니다. 본 도구는 **클라우드 비의존 로컬** 데이터베이스 관리 기능만 구현하므로 계정·결제·할당량이 필요 없습니다.

- **단일 파일 + WebView 불필요**: 순수 Rust + `egui/eframe`, CJK 폰트 내장.
- **7-Crate 병렬 Workspace**: DDD 4계층 경계로 분리해 병렬 빌드 효율과 유지보수성을 높였습니다.

---

## 기능

- **테이블**: 페이징 탐색, 필터, 인라인 편집, 행 추가/삭제, 정렬, 내보내기.
- **SQL 쿼리**: 다중 문 실행, `Ctrl+Enter`, 다중 그리드 결과, Explain 실행 계획, SQL 포맷팅, 히스토리.
- **설계/모델링**: 테이블 디자이너, ER 다이어그램, 쿼리 빌더, 모델 디자이너.
- **데이터 이동**: 데이터 전송, 데이터/구조 동기화, 가져오기/내보내기 마법사, 데이터 펌프.
- **운영/확장**: 백업/복원(`VACUUM INTO`), 모니터, 프로파일링, 스키마 분석, 데이터 생성, 마스킹, 차트, 데이터 사전, 리포트.
- **기타**: AI 어시스턴트, 자동화, 스니펫, 사용자/권한(전체 개방), 설정, **6개 테마**.

## 기술 스택 및 아키텍처

| 계층 | 기술 / 설명 |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, WebView 불필요) |
| DB 드라이버 | `rusqlite 0.31` (SQLite `bundled` + `backup`); `postgres 0.19` |
| 자격 증명 보호 | `winapi 0.3` (Windows DPAPI); macOS / Linux `0700` / `0600` 권한 |
| 빌드 | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace / navicat-ui-tools / navicat-ui-kit
  ├── navicat-infra-db / navicat-infra-storage
  └── navicat-domain
```

### 왜 Crate 단위로 나누는가 — Cargo Workspace 멀티 Crate 병렬 빌드

**Cargo Workspace 멀티 Crate 병렬이 가장 보편적이고 ROI가 높은 이유**

Cargo의 병렬 실행 및 증분 캐시 단위는 개별 `.rs` 파일이 아니라 **Crate**입니다. 단일 Crate에서는 타입 검사와 빌림 검사가 단일 스레드로 실행되어 한 줄만 수정해도 전체를 다시 컴파일합니다. 넓고 평탄한 DAG Workspace 구조에서는 상위 Crate가 `.rmeta` 메타데이터를 생성하는 즉시 하위 Crate가 LLVM 코드 생성을 기다리지 않고 **병렬** 컴파일됩니다. 여기에 `default-members = ["crates/navicat-app"]`, `[target.'cfg(...)'.dependencies]`, 단계별 프로필(`[profile.dev]`: `debug = "line-tables-only"` 및 의존성 `opt-level = 2`, `[profile.release-fast]`, `[profile.release]`: `lto = "thin"`)을 결합해 빌드 효율을 극대화합니다.

**`navicat-rs`를 정확히 이 7개 Crate로 나눈 이유**

기존 509 KB 단일 구조는 `rusqlite`(`bundled` C 빌드), `postgres`, `winapi` DPAPI, 179 KB(4,442줄) `tools.rs`, 수 MB 내장 폰트가 한곳에 섞여 있었고 `NavicatApp <-> ui` 순환 의존성도 존재했습니다.

```mermaid
flowchart BT
  subgraph L0["L0: 순수 도메인 및 고정 폰트 기반"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>빠른 .rmeta 생성"]
    ui_kit["navicat-ui-kit<br/>6개 테마 + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: 4-way 멀티코어 병렬 계층"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>트리 / 그리드 / 쿼리 / ER / 디자이너"]
    ui_tools["navicat-ui-tools<br/>179 KB tools.rs에서 분리된 4개 모듈"]
  end

  subgraph L2["L2: 얇은 컴포지션 루트 (default-members)"]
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

| 계층 / Crate | 분리된 무거운 의존성 / 경계 | 직접적인 이점 |
|---|---|---|
| `crates/navicat-domain` | 데이터 모델, `DbEngine` trait, SQL/파일 헬퍼, `WorkspaceState`, `UiDrawCtx` (DB/GUI 무거운 의존성 없음) | `NavicatApp <-> ui` 순환 의존을 끊고 `.rmeta`를 빠르게 생성해 병렬 빌드를 개방 |
| `crates/navicat-ui-kit` | 6개 테마, 공용 위젯, `include_bytes!`로 수 MB `NotoSansSC-Regular.ttf` 폰트 내장 | 대용량 폰트 블롭을 고정해 일상적인 UI/로직 수정 시 재번들링 및 캐시 무효화 방지 |
| `crates/navicat-infra-db` | `rusqlite`(`bundled` SQLite3 C 빌드), 순수 Rust `postgres`, 헤드리스 `run_selftest()` | C 빌드를 격리해 헤드리스 `cargo test -p navicat-infra-db` 및 UI와의 병렬 빌드 지원 |
| `crates/navicat-infra-storage` | 원자적 JSON 설정 저장소, CSV/파일 헬퍼, `[target.'cfg(windows)'.dependencies]`의 `winapi` DPAPI | Windows 전용 의존성을 분리해 Linux Docker / macOS CI 그래프를 경량화 |
| `crates/navicat-ui-workspace` | 객체 트리, 데이터 그리드, SQL 에디터, 테이블 디자이너, ER 다이어그램, 쿼리 빌더 (순수 `egui`) | 드라이버와 도구에서 분리되어 수정 범위가 명확히 제한됨 |
| `crates/navicat-ui-tools` | 기존 179 KB / 4,442줄 `tools.rs`를 4개 모듈(데이터 이동·거버넌스·분석·운영/AI)로 분리 (순수 `egui`) | 단일 파일 병목을 해소하고 `navicat-ui-workspace` 및 인프라 Crate와 병렬 컴파일 |
| `crates/navicat-app` (package & bin: `navicat-rs`) | 얇은 컴포지션 루트, `--selftest` 진입점, `eframe::App` 셸 | `Dockerfile`(`--selftest`) 및 CI 무변경 호환성 유지 |

**증분 및 크로스 플랫폼 빌드 이점**

- **부분 재컴파일**: `navicat-ui-workspace`나 `navicat-ui-tools` 수정 시 `rusqlite` C 빌드, `postgres`, `NotoSansSC-Regular.ttf`를 다시 빌드하지 않습니다.
- **넓은 DAG 병렬화**: `navicat-domain`이 `.rmeta`를 내보내면 나머지 5개 라이브러리 Crate가 동시에 컴파일됩니다.
- **깔끔한 크로스 플랫폼 의존성**: `winapi` DPAPI는 `cfg(windows)`에서만 활성화되며 `default-members`로 기본 `cargo build` 사용성을 유지합니다.
- **계층형 프로필**: 개발 시 `debug = "line-tables-only"` + 의존성 `opt-level = 2`, 빠른 점검용 `[profile.release-fast]`, 배포용 `[profile.release]` + `thin LTO`를 적용합니다.

## GUI

순수 Rust + `egui/eframe`, 3영역 레이아웃(메뉴/툴바/탭/객체 트리/기능 페이지/상태 바), 객체 트리 확대/축소, 6개 고대비 테마.

## 지원 플랫폼

| 플랫폼 | 상태 | 비고 |
|---|---|---|
| Windows x64 | ✅ 검증 완료 | MSVC 권장, Release exe/zip 제공 |
| macOS (Intel / Apple Silicon) | ✅ CI 빌드 (universal) | `release.yml` 산출 |
| Linux (X11 / Wayland) | ✅ CI 빌드 | `release.yml` (`ubuntu-22.04`, x64) |

## 빌드

Rust **1.89+**(`edition = "2021"`) 필요.

```bash
cargo build --release
```

## 사전 빌드 / 크로스 플랫폼 산출물

- **Releases**: <https://github.com/shuying-code/navicat-rs/releases>
- **통합 릴리스 워크플로**: `.github/workflows/release.yml` (`Release Build`) — 수동 실행 및 `vXX.XX.XX` 태그 트리거, Windows / macOS universal / Linux x64 산출물, GHCR 이미지, `SHA256SUMS.txt` 자동 생성.

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## 사용법

```bash
navicat-rs              # GUI 실행
navicat-rs --selftest   # 헤드리스 자가 점검(22개 항목)
```

## 설정

| 환경 변수 | 설명 |
|---|---|
| `NAVICAT_RS_THEME` | 시작 테마: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` 샘플 표시; `all` 전체 기능 페이지 표시 |
| `NAVICAT_RS_TAB` | demo 시 제목에 해당 문자열이 포함된 탭으로 전환 |

## 워크스페이스 및 데이터 디렉터리

| 플랫폼 | 설정 파일 경로 |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` 또는 `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI 및 백엔드 개요

- **SQLite**: 완전 실제 동작 (`rusqlite` bundled).
- **PostgreSQL**: 실제 네트워크 프로토콜 (SSL/TLS·SSH 미구현 시 명시적 거부).
- **기타 엔진**: 연결 설정 + 오프라인 데모 (`crates/navicat-infra-db/src/realdb.rs` 참고 확장 가능).

## 프로젝트 구조

**7-Crate 병렬 Cargo Workspace**: `crates/navicat-domain`, `crates/navicat-ui-kit`, `crates/navicat-infra-db`, `crates/navicat-infra-storage`, `crates/navicat-ui-workspace`, `crates/navicat-ui-tools`, `crates/navicat-app` (`assets/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## 검증

`--selftest` 22개 항목 전체 통과, `cargo test` 보안 경계 테스트 통과, 6개 테마 가독성 확인(`assets/themes.png`).

## 자주 묻는 질문(FAQ)

**Q: Navicat 계정이 필요한가요?** 아니요. 실행 즉시 메인 화면이 열립니다.

**Q: macOS 바이너리는 어떻게 빌드되나요?** `.github/workflows/release.yml`의 `macos-latest`에서 생성합니다.

## 피드백(Issues)

<https://github.com/shuying-code/navicat-rs/issues/new/choose> (사전에 **[피드백 가이드](docs/FEEDBACK.md)** 참고). 보통 **주 1회** 일괄 처리합니다.

## 업데이트 요약

- **7-Crate 병렬 Workspace (v0.2.0)**, 통합 **`.github/workflows/release.yml`**, 전체 중국어 라인 주석 정비, DPAPI 보안 강화.
- 상세 내역: [CHANGELOG.md](CHANGELOG.md).

## 문서

| 파일 | 내용 |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 영문 사용자 매뉴얼 |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 중문 사용자 매뉴얼 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/README.md](docs/README.md) | 문서 색인 |
| [CHANGELOG.md](CHANGELOG.md) | 변경 로그 |

## 라이선스

[MIT](LICENSE)
