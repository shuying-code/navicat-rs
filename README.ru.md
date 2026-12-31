<p align="center">🌐 <b>Язык</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

# navicat-rs

**Кроссплатформенный однофайловый** настольный клиент управления БД на **Rust + egui/eframe** (интерфейс и сценарии вдохновлены Navicat Premium 18).
**Все функции бесплатны и открыты: без входа, триала и ограничений лицензии.**

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/navicat-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.89%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/navicat-rs?display_name=tag">
</p>

> **Local-first** независимая реализация: без облака, входа, подписок, триала и телеметрии.

![Добро пожаловать](assets/screenshot-welcome.png)

---

## Почему navicat-rs (почему «без ограничений»)

Платные ограничения Navicat в основном касаются **облачных / подписных** функций. Этот инструмент реализует только **локальное** управление БД, поэтому аккаунт, оплата и квоты не требуются.

- **Один файл без WebView**: чистый Rust + `egui/eframe`, встроенный CJK-шрифт.
- **7-Crate параллельный Workspace**: разделение по 4 слоям DDD.

---

## Возможности

Таблицы (пагинация, фильтры, inline-редактирование, сортировка, экспорт), SQL-запросы (Explain, форматирование, история), дизайнер таблиц, ER-диаграмма, конструктор запросов, дизайнер моделей, перенос и синхронизация данных, импорт/экспорт, резервное копирование (`VACUUM INTO`), мониторинг, профилирование, генерация и маскирование данных, графики, отчёты, AI-ассистент, автоматизация, **6 тем**.

## Стек технологий и архитектура

| Слой | Технологии |
|---|---|
| GUI | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, без WebView) |
| Драйверы БД | `rusqlite 0.31` (SQLite `bundled` + `backup`); `postgres 0.19` |
| Защита паролей | `winapi 0.3` (Windows DPAPI); права `0700`/`0600` на macOS / Linux |
| Сборка | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

```text
navicat-app (bin: navicat-rs)
  ├── navicat-ui-workspace / navicat-ui-tools / navicat-ui-kit
  ├── navicat-infra-db / navicat-infra-storage
  └── navicat-domain
```

## GUI

Чистый Rust + `egui/eframe`, трёхпанельный интерфейс, масштабируемое дерево объектов, вкладки, 6 контрастных тем.

## Поддерживаемые платформы

| Платформа | Статус | Примечание |
|---|---|---|
| Windows x64 | ✅ проверено | Рекомендуется MSVC; exe/zip в Releases |
| macOS (Intel / Apple Silicon) | ✅ сборка CI (universal) | Собирается в `release.yml` |
| Linux (X11 / Wayland) | ✅ сборка CI | `release.yml` (`ubuntu-22.04`, x64) |

## Сборка

Требуется Rust **1.89+** (`edition = "2021"`).

```bash
cargo build --release
```

## Готовые / кроссплатформенные артефакты

- **Releases**: <https://github.com/shuying-code/navicat-rs/releases>
- **Единый workflow**: `.github/workflows/release.yml` (`Release Build`) — ручной запуск и теги `vXX.XX.XX`, сборка Windows / macOS universal / Linux x64, `SHA256SUMS.txt` и GHCR-образ.

```bash
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

## Использование

```bash
navicat-rs              # запуск GUI
navicat-rs --selftest   # самопроверка без GUI (22 теста)
```

## Конфигурация

| Переменная | Описание |
|---|---|
| `NAVICAT_RS_THEME` | Тема: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` — демо-запросы; `all` — все вкладки |
| `NAVICAT_RS_TAB` | Переключить на вкладку с подстрокой |

## Рабочая область и данные

| Платформа | Путь к конфигу |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` или `~/.config/navicat-rs/navicat-rs.json` |

## API / CLI и бэкенды БД

- **SQLite**: полностью рабочий (`rusqlite` bundled).
- **PostgreSQL**: реальный сетевой протокол (TLS/SSH явно отклоняются до реализации).
- **Остальные**: конфигурация + демо-схема (расширяемо по `crates/navicat-infra-db/src/realdb.rs`).

## Структура проекта

**7-Crate параллельный Cargo Workspace**: `crates/navicat-domain`, `crates/navicat-ui-kit`, `crates/navicat-infra-db`, `crates/navicat-infra-storage`, `crates/navicat-ui-workspace`, `crates/navicat-ui-tools`, `crates/navicat-app` (`assets/`, `docs/`, `.github/workflows/release.yml`, `Dockerfile`).

## Проверка

`--selftest` (22 проверки), `cargo test` (границы безопасности), проверка читаемости 6 тем (`assets/themes.png`).

## FAQ

**Q: Нужен ли аккаунт Navicat?** Нет. **Q: Где собирается macOS-версия?** В `.github/workflows/release.yml` на `macos-latest`.

## Обратная связь (Issues)

<https://github.com/shuying-code/navicat-rs/issues/new/choose> (см. **[руководство](docs/FEEDBACK.md)**). Разбор обычно **раз в неделю**.

## Сводка обновлений

- **7-Crate Workspace (v0.2.0)**, единый **`.github/workflows/release.yml`**, китайские построчные комментарии в коде, усиление безопасности (DPAPI, атомарная запись, защита от инъекций). См. [CHANGELOG.md](CHANGELOG.md).

## Документация

| Файл | Описание |
|---|---|
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Руководство (EN) |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Руководство (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Обратная связь |
| [docs/README.md](docs/README.md) | Индекс документации |
| [CHANGELOG.md](CHANGELOG.md) | Журнал изменений |

## Лицензия

[MIT](LICENSE)
