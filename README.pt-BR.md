<p align="center">🌐 <b>Idioma</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

Cliente desktop **multiplataforma de arquivo único** para gerenciamento de bancos de dados escrito em **Rust + egui/eframe** (UI e fluxos inspirados no Navicat Premium 18).
**Todos os recursos são gratuitos e abertos: sem login, teste ou restrições de licença.**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> Implementação independente **local-first**: sem nuvem, login, assinatura, teste ou telemetria.

![Boas-vindas](assets/screenshot-welcome.png)

---

## Por que navicat-rs (por que «sem limites»)

As restrições pagas do Navicat concentram-se em recursos de **nuvem / assinatura**. Esta ferramenta implementa apenas gerenciamento **local** independente da nuvem, sem conta nem cota.

- **Arquivo único sem WebView**: Rust puro + `egui/eframe` com fonte CJK embutida.
- **Workspace paralelo de 7 crates**: dividido em arquitetura DDD de 4 camadas.

---

## Recursos

Tabelas (paginação, filtros, edição inline, ordenação, exportação), consultas SQL (Explain, formatação, histórico), designer de tabelas, diagrama ER, construtor de consultas, modelagem, transferência/sincronização, importação/exportação, backup (`VACUUM INTO`), monitoramento, profiling, geração e mascaramento de dados, gráficos, relatórios, assistente de IA, automação e **6 temas**.

## Stack técnica e arquitetura

| Camada | Tecnologia |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, sem WebView) |
| Drivers BD | `rusqlite 0.31` (SQLite `bundled` + `backup`); `postgres 0.19` |
| Credenciais | `winapi 0.3` (Windows DPAPI); permissões `0700`/`0600` no macOS / Linux |
| Build | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace / navicat-ui-tools / navicat-ui-kit
  ├── navicat-infra-db / navicat-infra-storage
  └── navicat-domain
```

### Por que dividir em Crates — paralelismo multi-crate no Cargo Workspace

**Por que paralelismo multi-crate no Cargo Workspace (mais comum e maior ROI)**

A unidade de concorrência e cache incremental do Cargo é o **Crate** (e não arquivos `.rs` isolados). Dentro de um único crate, a checagem de tipos e o borrow checker rodam em single-thread, e uma simples edição recompila o crate inteiro. Com um Workspace em DAG amplo e raso, os crates dependentes compilam em **paralelo** assim que os metadados `.rmeta` a montante são emitidos (sem esperar o codegen do LLVM). Somado a `default-members = ["crates/navicat-app"]`, `[target.'cfg(...)'.dependencies]` e perfis em camadas (`[profile.dev]` com `debug = "line-tables-only"` e deps em `opt-level = 2`, `[profile.release-fast]`, e `[profile.release]` com `lto = "thin"`), isso traz o maior ganho de tempo de build com baixo esforço.

**Por que `navicat-rs` é dividido exatamente nestes 7 crates**

Substitui o monólito antigo de 509 KB que misturava compilação C de `rusqlite` (`bundled`), `postgres`, `winapi` DPAPI, `tools.rs` de 179 KB (4.442 linhas), vários MB de fonte embutida e a dependência circular `NavicatApp <-> ui`:

```mermaid
flowchart BT
  subgraph L0["L0: Domínio puro e base de fonte congelada"]
    domain["navicat-domain<br/>DbEngine / WorkspaceState / UiDrawCtx<br/>.rmeta rápido"]
    ui_kit["navicat-ui-kit<br/>6 temas + NotoSansSC-Regular.ttf"]
  end

  subgraph L1["L1: Camada paralela multicore de 4 vias"]
    infra_db["navicat-infra-db<br/>rusqlite bundled / postgres"]
    infra_storage["navicat-infra-storage<br/>cfg(windows) winapi DPAPI"]
    ui_workspace["navicat-ui-workspace<br/>árvore / grade / SQL / ER / designer"]
    ui_tools["navicat-ui-tools<br/>4 módulos vindos de tools.rs (179 KB)"]
  end

  subgraph L2["L2: Composition root enxuto (default-members)"]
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

| Camada / Crate | Dependência pesada isolada ou fronteira | Benefício direto |
|---|---|---|
| `crates/navicat-domain` | Modelos, trait `DbEngine`, utilitários SQL/arquivos, `WorkspaceState`, `UiDrawCtx` (zero deps pesadas de BD/GUI) | Quebra o ciclo `NavicatApp <-> ui` e emite `.rmeta` rápido para liberar o paralelismo |
| `crates/navicat-ui-kit` | 6 temas, widgets compartilhados, `include_bytes!` embutindo `NotoSansSC-Regular.ttf` (vários MB) | Congela o blob da fonte para que edições comuns de UI/lógica não a reempacotem em objetos e caches |
| `crates/navicat-infra-db` | `rusqlite` (build C `bundled` do SQLite3), `postgres` em Rust puro, `run_selftest()` headless | Isola o build C e habilita `cargo test -p navicat-infra-db` sem GUI em paralelo à UI |
| `crates/navicat-infra-storage` | Armazenamento JSON atômico, helpers CSV/arquivos, `winapi` DPAPI sob `[target.'cfg(windows)'.dependencies]` | Mantém deps exclusivas do Windows fora dos builds Linux Docker e macOS CI |
| `crates/navicat-ui-workspace` | Árvore de objetos, grade de dados, editor SQL, designer de tabelas, diagrama ER, construtor de consultas (`egui` puro) | Desacoplado de drivers e ferramentas; edições ficam bem localizadas |
| `crates/navicat-ui-tools` | Separado do antigo `tools.rs` (179 KB / 4.442 linhas) em 4 módulos: fluxo de dados, governança, análise, ops/IA (`egui` puro) | Elimina o gargalo de arquivo único e compila em paralelo |
| `crates/navicat-app` (package & bin: `navicat-rs`) | Composition root enxuto, entrada `--selftest`, shell `eframe::App` | Mantém `Dockerfile` (`--selftest`) e CI compatíveis sem alterações |

**Ganhos incrementais e multiplataforma**

- **Recompilações localizadas**: editar `navicat-ui-workspace` ou `navicat-ui-tools` não recompila o C do `rusqlite`, `postgres` nem `NotoSansSC-Regular.ttf`.
- **DAG amplo em paralelo**: assim que `navicat-domain` gera `.rmeta`, os 5 crates intermediários avançam em paralelo.
- **Grafo multiplataforma limpo**: `winapi` DPAPI só entra em `cfg(windows)`, e `default-members` mantém o `cargo build` direto.
- **Perfis escalonados**: `debug = "line-tables-only"` e deps `opt-level = 2` no dev, `[profile.release-fast]` para validação rápida e `thin LTO` no `[profile.release]`.

## GUI

Rust puro + `egui/eframe`, layout em três zonas, árvore de objetos com zoom, múltiplas abas e 6 temas de alto contraste.

## Plataformas suportadas

| Plataforma | Status | Notas |
|---|---|---|
| Windows x64 | ✅ verificado | MSVC recomendado; exe/zip nos Releases |
| macOS (Intel / Apple Silicon) | ✅ CI (universal) | Gerado por `release.yml` |
| Linux (X11 / Wayland) | ✅ CI | `release.yml` (`ubuntu-22.04`, x64) |

## Compilação

Requer Rust **1.89+** (`edition = "2021"`).

```bash
cargo build --release
```

## Artefatos pré-compilados / multiplataforma

- **Releases**: <https://github.com/shuying-code/navicat-rs/releases>
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) — disparo manual e tags `vXX.XX.XX`, Windows / macOS universal / Linux x64, `SHA256SUMS.txt` e imagem GHCR.

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## Uso

```bash
navicat-rs              # iniciar GUI
navicat-rs --selftest   # autoteste sem GUI (22 verificações)
```

## Configuração

| Variável | Descrição |
|---|---|
| `NAVICAT_RS_THEME` | Tema: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` abre exemplos; `all` abre todas as abas |
| `NAVICAT_RS_TAB` | Alterna para a aba que contenha essa substring |

## Área de trabalho e dados

| Plataforma | Caminho de configuração |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` ou `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI e backends de banco de dados

- **SQLite**: real completo (`rusqlite` bundled).
- **PostgreSQL**: protocolo de rede real (TLS/SSH rejeitados explicitamente até implementação).
- **Outros**: configuração + esquema demo offline (extensível em `crates/navicat-infra-db/src/realdb.rs`).

## Estrutura do projeto

**Cargo Workspace paralelo de 7 crates**: `crates/navicat-domain`, `crates/navicat-ui-kit`, `crates/navicat-infra-db`, `crates/navicat-infra-storage`, `crates/navicat-ui-workspace`, `crates/navicat-ui-tools`, `crates/navicat-app` (`assets/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Verificação

`--selftest` (22 verificações aprovadas), `cargo test` (segurança), verificação de legibilidade dos 6 temas (`assets/themes.png`).

## Perguntas frequentes (FAQ)

**Preciso de conta Navicat?** Não. **Onde o macOS é compilado?** No `macos-latest` via `.github/workflows/release.yml`.

## Feedback (Issues)

<https://github.com/shuying-code/navicat-rs/issues/new/choose> (consulte **[o guia](docs/FEEDBACK.md)**). Triagem geralmente **uma vez por semana**.

## Resumo de atualizações

- **Workspace de 7 crates (v0.2.0)**, **`.github/workflows/release.yml`** unificado, comentários em chinês linha a linha e reforço de segurança (DPAPI, escrita atômica, proteção contra injeção). Veja [CHANGELOG.md](CHANGELOG.md).

## Documentação

| Arquivo | Descrição |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual do usuário (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual do usuário (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/README.md](docs/README.md) | Índice de documentação |
| [CHANGELOG.md](CHANGELOG.md) | Histórico de alterações |

## Licença

[MIT](LICENSE)
