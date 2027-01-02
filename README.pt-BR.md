<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>Cliente desktop multiplataforma em arquivo único para gerenciamento de bancos de dados · Rust + egui/eframe · Zero WebView</b><br />
  Interface e fluxos inspirados no Navicat Premium 18 — multimotor, 6 temas de alto contraste e todos os recursos locais grátis e abertos.</p>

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
    <a href="#highlights"><b>Destaques</b></a> ·
    <a href="#preview"><b>Prévia</b></a> ·
    <a href="#architecture"><b>Arquitetura</b></a> ·
    <a href="#quick-start"><b>Início rápido</b></a> ·
    <a href="#features"><b>Recursos e escopo</b></a> ·
    <a href="#config"><b>Segurança e config</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 Baixar última versão</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Abrir Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manual do usuário</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sumário</kbd></summary>
  <ul>
  <li><a href="#highlights">Destaques</a></li>
  <li><a href="#preview">Prévia</a></li>
  <li><a href="#architecture">Arquitetura</a></li>
  <li><a href="#quick-start">Início rápido</a></li>
  <li><a href="#features">Recursos e escopo</a></li>
  <li><a href="#config">Segurança e config</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contribuidores e tendências</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Todos os recursos grátis e abertos**  
> Este projeto é uma implementação independente sem conexão com nuvem, login, assinaturas, testes ou telemetria. **Todos os recursos locais de gerenciamento de bancos de dados estão disponíveis para qualquer pessoa sem condições.**

---

<a id="highlights"></a>

## ✨ Destaques principais

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 Arquivo único · Zero WebView</h3>
      <p>Construído em Rust puro + <code>egui/eframe</code>, pronto para executar sem dependências de runtime. Traz a fonte <code>NotoSansSC-Regular.ttf</code> embutida para evitar caracteres ausentes; fluido até em telas pequenas (1024×600) e hardware modesto.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ Multimotor e fluxo completo</h3>
      <p>SQLite totalmente real (bundled) e protocolo de rede real do PostgreSQL; edição em linha paginada, árvore de planos Explain, diagramas ER, construtor visual de consultas, sincronização de modelos, data pump e relatórios.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 temas de alto contraste</h3>
      <p>Temas integrados Claro / Escuro / Meia-noite / Floresta / Areia / Grafite. Em todos eles, texto principal, títulos em negrito, cabeçalhos de tabela e botões seguem ajuste de contraste e ficam salvos.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Segurança de credenciais e anti-injeção</h3>
      <p>Criptografa senhas de conexão com <b>DPAPI</b> no Windows e isola permissões com <code>0700</code>/<code>0600</code> no macOS/Linux; gravação atômica de configuração; neutralização de fórmulas CSV e escape XSS em HTML.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Prévia da interface

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="Tela inicial do navicat-rs" />
      <br /><sub><b>Início e área de trabalho</b> · Múltiplas abas / árvore com zoom / grupos recolhíveis</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="6 temas de alto contraste do navicat-rs" />
      <br /><sub><b>6 temas de alto contraste</b> · Claro / Escuro / Meia-noite / Floresta / Areia / Grafite</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Arquitetura

**Arquitetura DDD em 4 camadas e Cargo Workspace paralelo de 7 crates**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · Raiz de composição / shell da janela / HostServices)"]
    UIW["navicat-ui-workspace (Árvore de objetos / grade de dados / SQL / designer / ER)"]
    UIT["navicat-ui-tools (Transferência / governança / análise / operações e IA)"]
    KIT["navicat-ui-kit (6 temas / fonte embutida / widgets comuns)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (JSON atômico / DPAPI / utilitários de arquivo)"]
    DOM["navicat-domain (Modelos / trait DbEngine / utilitários SQL / WorkspaceState)"]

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

### Visão geral da stack

| Camada / Categoria | Tecnologia / Notas |
|---|---|
| Framework GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, sem WebView) |
| Fontes e recursos | `assets/NotoSansSC-Regular.ttf` embutida (sem glifos ausentes entre plataformas) |
| Drivers de BD | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (protocolo PostgreSQL em Rust puro) |
| Proteção de credenciais | `winapi 0.3` (Windows DPAPI); macOS / Linux diretório `0700` / arquivo `0600` |
| Serialização e dados | `serde` / `serde_json` / `csv` / `base64` |
| Imagem de contêiner | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, `--selftest` embutido) |
| Build release | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 Ver benefícios da divisão em 7 crates e estrutura de diretórios</b></summary>

| Camada / Crate | Dependências pesadas isoladas / fronteira de desacoplamento | Benefício direto |
|---|---|---|
| `crates/navicat-domain` | Modelos, trait `DbEngine`, utilitários SQL/arquivo, `WorkspaceState`, `UiDrawCtx` | Quebra o ciclo `NavicatApp <-> ui`; geração rápida de `.rmeta` |
| `crates/navicat-ui-kit` | 6 temas, widgets comuns, fonte de vários MB embutida via `include_bytes!` | Congela o objeto de fonte evitando reempacotamento em edições diárias |
| `crates/navicat-infra-db` | `rusqlite` (build C bundled), `postgres` em Rust puro, `run_selftest()` headless | Isola custo de compilação C; permite `cargo test -p navicat-infra-db` sem GUI |
| `crates/navicat-infra-storage` | Config JSON atômica, utilitários CSV/arquivo, `cfg(windows)` `winapi` DPAPI | Mantém CI Linux/macOS livre do peso das dependências Windows |
| `crates/navicat-ui-workspace` | Árvore de objetos, grade, editor SQL, designer de tabelas, ER, construtor de consultas | `egui` puro, desacoplado de drivers e ferramentas |
| `crates/navicat-ui-tools` | Dividido em 4 submódulos: transferência, governança, análise, operações/IA | Elimina o gargalo antigo de 179 KB em arquivo único; build paralelo em 4 vias |
| `crates/navicat-app` | Raiz de composição fina, entrada `--selftest`, shell `eframe::App` | Mantém `Dockerfile` e CI compatíveis sem mudanças |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Domínio: model / engine / sql / fs / state
│   ├── navicat-ui-kit/         Base UI: theme / fonts / widgets
│   ├── navicat-infra-db/       Bancos: SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  Armazenamento: store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   UI da área de trabalho: árvore / grade / SQL / designer / ER / builder
│   ├── navicat-ui-tools/       UI de ferramentas: análise / transferência / governança / ops e IA
│   └── navicat-app/            Ponto de entrada (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf e capturas de tela
├── docs/                       Manual, análise, matriz, arquitetura, aceitação e notas
├── .github/workflows/          Fluxo unificado de release (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 Plataformas suportadas

| Plataforma | Status | Notas |
|---|---|---|
| Windows x64 | ✅ Compilado e verificado | Toolchain MSVC recomendada; Releases fornecem executável e zip |
| macOS (Intel / Apple Silicon) | ✅ Compilado no CI (universal) | Binário universal gerado por `release.yml` (assinatura ad-hoc) |
| Linux (X11 / Wayland) | ✅ Compilado no CI | Pacote x64 gerado em `ubuntu-22.04` por `release.yml` (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 Início rápido

```bash
# Executar diretamente
navicat-rs              # Abre a GUI (cria automaticamente um BD SQLite de exemplo: 4 tabelas + 1 view)
navicat-rs --selftest   # Autoteste headless (motor SQLite + recursos principais, 22 verificações)

# Imagem de contêiner (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### Compilar a partir do código-fonte (Rust 1.89+)

```bash
# Windows (MSVC requer Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> Binários pré-compilados: [Releases](https://github.com/shuying-code/navicat-rs/releases) (inclui `SHA256SUMS.txt`).

---

<a id="features"></a>

## 📖 Recursos e limites

- **Tabelas de dados**: paginação (10–5000 linhas/página, padrão 200), filtragem, edição em linha, adicionar/remover linhas, ordenação ao clicar no cabeçalho e exportação completa.
- **Consultas SQL**: execução de múltiplas instruções, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, múltiplas grades de resultado (200 linhas/lote, até 5000), árvore de planos Explain, formatador SQL, estrutura/dicas de refatoração e histórico.
- **Design e modelagem**: designer de tabelas (edição de colunas → DDL), diagramas ER, construtor de consultas e designer de modelos (conceitual/lógico/físico · engenharia reversa · comparação · sincronização).
- **Transferência de dados**: transferência (mapeamento de colunas + WHERE), sincronização de dados/estrutura, assistente de importação (CSV/JSON/SQL), assistente de exportação (CSV/JSON/SQL/HTML) e data pump.
- **Operações e extras**: backup/restauração (incluindo `VACUUM INTO` em memória), monitor do servidor, perfilamento de dados, análise de esquema, gerador de dados, mascaramento, gráficos, dicionário de dados, relatórios, gerenciador de objetos, busca global em colunas, assistente de IA, automação/agendamento e snippets de código.
- **Intencionalmente não implementado**: sincronização em nuvem, colaboração em equipe, automação em nuvem e relatórios em nuvem que exijam conta ou pagamento.

### Status de suporte dos motores de BD

| Motor | Status |
|---|---|
| SQLite | **Totalmente nativo**: conexão, consultas, CRUD, DDL, scripts, chaves estrangeiras, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **Protocolo de rede real**: teste de conexão + consultas reais (`postgres` em Rust puro; SSL/TLS e túneis SSH não implementados, rejeitados explicitamente quando ativados) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | Configuração de conexão + schema demo offline (extensível via `crates/navicat-infra-db/src/realdb.rs`) |

---

<a id="config"></a>

## ⚙️ Segurança e configuração

| Plataforma | Caminho do arquivo de configuração |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` ou `~/.config/navicat-rs/navicat-rs.json` |

O diretório padrão de exportação e backup é `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` no Windows).

<details>
<summary><b>Ver variáveis de ambiente, limites de segurança e ajustes para hardware modesto</b></summary>

| Variável | Descrição |
|---|---|
| `NAVICAT_RS_THEME` | Tema inicial: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` abre consulta e tabela de exemplo; `all` abre todas as páginas de recursos |
| `NAVICAT_RS_TAB` | Combinado com demo, alterna para a aba cujo título contenha esta substring |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | Variáveis padrão do sistema para localizar o diretório de configuração |

- **Proteção de credenciais**: Windows DPAPI; macOS / Linux diretório `0700` / arquivo `0600`; gravação via arquivo temporário + substituição atômica (arquivos corrompidos preservados como `.json.corrupt`).
- **Anti-injeção**: exportação CSV neutraliza prefixos de fórmula `= / + / - / @`; relatórios HTML fazem escape contra XSS.
- **Limite de segurança PostgreSQL**: SSL/TLS e túneis SSH não estão implementados; ao ativá-los, a conexão é rejeitada explicitamente em vez de cair silenciosamente em texto puro.
- **Hardware modesto**: janela inicial 960×540, mínima 760×440 (adequada a telas 1024×600); Release ativa thin-LTO + `strip`.
- **Verificação**: todos os 22 testes `--selftest` passam; testes unitários cobrem escrita atômica, limite de linhas, backup/restauração, proteção CSV/HTML, rollback de transações e ciclo de credenciais.

</details>

---

<a id="faq"></a>

## ❓ Perguntas frequentes

<details>
<summary><b>Preciso de uma conta ou licença do Navicat?</b></summary>
Não. O aplicativo abre diretamente na área de trabalho principal, sem login, ativação ou aviso de teste.
</details>

<details>
<summary><b>Por que o binário de macOS é compilado no CI?</b></summary>
A máquina principal de desenvolvimento usa Windows, então o binário universal de macOS é gerado em `macos-latest` no GitHub Actions (veja `.github/workflows/release.yml`).
</details>

<details>
<summary><b>Os motores além do SQLite se conectam de verdade?</b></summary>
Atualmente SQLite é totalmente nativo e PostgreSQL usa protocolo de rede real; os demais oferecem configuração + BD de demonstração offline e podem ser expandidos em `crates/navicat-infra-db/src/realdb.rs`.
</details>

<details>
<summary><b>O texto fica difícil de ler em temas escuros?</b></summary>
Corrigido: em todos os temas, texto principal, títulos em negrito, cabeçalhos e botões são coloridos de acordo com o contraste. Caso ainda encontre algum problema, reporte com uma captura de tela.
</details>

---

<a id="docs"></a>

## 📚 Documentação e licença

<details>
<summary><b>Expandir índice completo da documentação</b></summary>

| Arquivo | Conteúdo |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Manual completo do usuário (ZH / EN) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Desempacotamento, stack e inventário de recursos (ZH) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Matriz de domínios → status de implementação (ZH) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Verificação de liberação total dos recursos (ZH) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Estrutura do projeto e mapeamento de módulos (ZH) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Aceitação, iterações e lacunas (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | Guia de feedback, notas de versão e índice |

</details>

> Este projeto é uma implementação independente de interface e fluxos de trabalho. Não inclui nem invoca binários ou licenças de software comercial de terceiros. "Todos os recursos grátis e abertos" significa que este repositório não impõe restrições próprias de licença ou permissão.

<a id="community"></a>

## 🤝 Contribuição e feedback

Relate bugs ou sugestões em [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) (geralmente triados semanalmente). Leia o [guia de feedback](docs/FEEDBACK.md) antes de enviar.

- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de segurança](SECURITY.md) · ⚖️ [Código de conduta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contribuidores e tendências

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
  <p>⭐ Se o <b>navicat-rs</b> ajudou você, deixe uma Star para apoiar o desenvolvimento open source!</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Mais projetos open source (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Voltar ao topo</a>)</p>
