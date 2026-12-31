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
