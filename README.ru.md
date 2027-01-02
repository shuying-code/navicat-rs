<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="navicat-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>navicat-rs</h1>

  <p><b>Кроссплатформенный десктоп-клиент управления БД в одном бинарном файле · Rust + egui/eframe · Без WebView</b><br />
  Интерфейс и сценарии работы вдохновлены Navicat Premium 18 — мультидвижковость, 6 высококонтрастных тем, все локальные функции бесплатны и открыты.</p>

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
    <a href="#highlights"><b>Ключевые особенности</b></a> ·
    <a href="#preview"><b>Скриншоты</b></a> ·
    <a href="#architecture"><b>Архитектура</b></a> ·
    <a href="#quick-start"><b>Быстрый старт</b></a> ·
    <a href="#features"><b>Функции и границы</b></a> ·
    <a href="#config"><b>Безопасность и конфиг</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Обратная связь</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases/latest">📥 Скачать последнюю версию</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues/new/choose">🐛 Создать Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Руководство пользователя</a> ·
    <a href="CHANGELOG.md">📜 История изменений</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Содержание</kbd></summary>
  <ul>
  <li><a href="#highlights">Ключевые особенности</a></li>
  <li><a href="#preview">Скриншоты</a></li>
  <li><a href="#architecture">Архитектура</a></li>
  <li><a href="#quick-start">Быстрый старт</a></li>
  <li><a href="#features">Функции и границы</a></li>
  <li><a href="#config">Безопасность и конфиг</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Обратная связь</a></li>
  <li><a href="#contributors-trends">Участники и динамика</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Все функции бесплатны и открыты**  
> Проект является независимой реализацией: никаких облачных подключений, логинов, подписок, триалов и телеметрии. **Все локальные функции управления базами данных доступны каждому без ограничений.**

---

<a id="highlights"></a>

## ✨ Ключевые особенности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🪶 Один файл · Без WebView</h3>
      <p>Написан на чистом Rust + <code>egui/eframe</code>, запускается без установки рантаймов. Встроен шрифт <code>NotoSansSC-Regular.ttf</code> (без пустых квадратов); плавно работает даже на небольших экранах (1024×600) и слабом железе.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🛢️ Мультидвижковость и полный цикл работы</h3>
      <p>Полноценный SQLite (bundled) и реальный сетевой протокол PostgreSQL. Постраничное встроенное редактирование, дерево плана Explain, ER-диаграммы, визуальный конструктор запросов, синхронизация моделей, Data Pump и отчёты.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎨 6 высококонтрастных тем</h3>
      <p>Встроены Светлая / Тёмная / Полночь / Лес / Песок / Графит. В каждой теме цвета текста, жирных заголовков, шапок таблиц и кнопок подобраны по контрасту и сохраняются между запусками.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🔐 Безопасность учётных данных и защита экспорта</h3>
      <p>Шифрование паролей через <b>DPAPI</b> на Windows и изоляция прав <code>0700</code>/<code>0600</code> на macOS/Linux; атомарная запись конфигурации; нейтрализация формул CSV и экранирование XSS в HTML.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Предпросмотр интерфейса

<table>
  <tr>
    <td width="50%" align="center" valign="middle">
      <img src="assets/screenshot-welcome.png" width="100%" alt="Экран приветствия navicat-rs" />
      <br /><sub><b>Приветствие и рабочая область</b> · Вкладки / масштабирование дерева объектов / сворачиваемые группы</sub>
    </td>
    <td width="50%" align="center" valign="middle">
      <img src="assets/themes.png" width="100%" alt="6 высококонтрастных тем navicat-rs" />
      <br /><sub><b>6 высококонтрастных тем</b> · Светлая / Тёмная / Полночь / Лес / Песок / Графит</sub>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Архитектура

**Четырёхслойная архитектура DDD и параллельный Cargo Workspace из 7 крейтов**

```mermaid
flowchart TB
    APP["navicat-app (bin: navicat-rs · Корень композиции / оболочка окна / HostServices)"]
    UIW["navicat-ui-workspace (Дерево объектов / таблица данных / SQL / дизайнер таблиц / ER)"]
    UIT["navicat-ui-tools (Перенос данных / управление / аналитика / эксплуатация и AI)"]
    KIT["navicat-ui-kit (6 тем / встроенный шрифт / общие виджеты)"]
    DB["navicat-infra-db (SQLite bundled / PostgreSQL / --selftest)"]
    STO["navicat-infra-storage (Атомарный JSON / DPAPI / файловые утилиты)"]
    DOM["navicat-domain (Модели / trait DbEngine / SQL-утилиты / WorkspaceState)"]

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

### Обзор стека технологий

| Слой / Категория | Технология / Описание |
|---|---|
| GUI-фреймворк | `egui 0.29` / `eframe 0.29` (`glow` + `default_fonts`, без WebView) |
| Шрифты и ресурсы | Встроенный `assets/NotoSansSC-Regular.ttf` (без недостающих глифов на всех ОС) |
| Драйверы БД | `rusqlite 0.31` (`bundled` + `backup`, SQLite); `postgres 0.19` (протокол PostgreSQL на чистом Rust) |
| Защита учётных данных | `winapi 0.3` (Windows DPAPI); на macOS / Linux права каталога `0700` / файла `0600` |
| Сериализация и данные | `serde` / `serde_json` / `csv` / `base64` |
| Контейнер | `Dockerfile` (`rust:1-bookworm` + `debian:bookworm-slim`, встроен `--selftest`) |
| Релизная сборка | Rust `1.89+`, `edition = "2021"`, thin-LTO, `strip = true` |

<details>
<summary><b>🧩 Преимущества разделения на 7 крейтов и структура каталогов</b></summary>

| Слой / Крейт | Изолированные тяжёлые зависимости / граница | Прямой эффект |
|---|---|---|
| `crates/navicat-domain` | Модели данных, `DbEngine` trait, SQL/файловые утилиты, `WorkspaceState`, `UiDrawCtx` | Разрывает цикл `NavicatApp <-> ui`, мгновенная генерация `.rmeta` |
| `crates/navicat-ui-kit` | 6 тем, общие виджеты, `include_bytes!` со встроенным шрифтом на несколько МБ | Замораживает крупный бинарный шрифт, избегая пересборки кэша при правках |
| `crates/navicat-infra-db` | `rusqlite` (сборка C-кода bundled), чистый Rust `postgres`, headless `run_selftest()` | Изолирует компиляцию C, позволяет запускать `cargo test -p navicat-infra-db` без GUI |
| `crates/navicat-infra-storage` | Атомарный JSON-конфиг, CSV/файловые утилиты, `cfg(windows)` `winapi` DPAPI | Освобождает CI для Linux/macOS от зависимостей Windows |
| `crates/navicat-ui-workspace` | Дерево объектов, таблица данных, SQL-редактор, дизайнер таблиц, ER-диаграмма, конструктор запросов | Чистый `egui`, отвязан от драйверов и инструментов |
| `crates/navicat-ui-tools` | Разбит на 4 подмодуля: перенос данных, управление, аналитика, эксплуатация/AI | Устраняет узкое место монолитного файла 179 КБ, 4-кратная параллельная сборка |
| `crates/navicat-app` | Тонкий корень композиции, вход `--selftest`, оболочка `eframe::App` | Полная совместимость с `Dockerfile` и CI без изменений |

```text
navicat-rs/
├── crates/
│   ├── navicat-domain/         Доменный слой: model / engine / sql / fs / state
│   ├── navicat-ui-kit/         Базовый UI: theme / fonts / widgets
│   ├── navicat-infra-db/       БД: SQLite / PostgreSQL / selftest
│   ├── navicat-infra-storage/  Хранилище: store / secrets (DPAPI) / fsutil
│   ├── navicat-ui-workspace/   Рабочая область: дерево / грид / SQL / дизайнер / ER / конструктор
│   ├── navicat-ui-tools/       Инструменты: аналитика / перенос / управление / эксплуатация и AI
│   └── navicat-app/            Точка входа (package/bin: navicat-rs)
├── assets/                     NotoSansSC-Regular.ttf и скриншоты предпросмотра
├── docs/                       Руководство, анализ, матрица функций, архитектура, приёмка и релизы
├── .github/workflows/          Единый workflow релизов (release.yml)
├── Dockerfile / rustfmt.toml / CHANGELOG.md / LICENSE
```

</details>

---

<a id="platforms"></a>

## 💻 Поддерживаемые платформы

| Платформа | Статус | Примечание |
|---|---|---|
| Windows x64 | ✅ Собрано и проверено | Рекомендуется тулчейн MSVC; в Releases доступны бинарник и zip |
| macOS (Intel / Apple Silicon) | ✅ Сборка в CI (universal) | Универсальный бинарник собирается в `release.yml` (ad-hoc подпись) |
| Linux (X11 / Wayland) | ✅ Сборка в CI | Архив x64 собирается в `release.yml` на `ubuntu-22.04` (glibc 2.35) |

---

<a id="quick-start"></a>

## 🚀 Быстрый старт

```bash
# Прямой запуск
navicat-rs              # Запуск GUI (при первом старте создаётся тестовая SQLite БД: 4 таблицы + 1 представление)
navicat-rs --selftest   # Автономная самопроверка (движок SQLite + ключевые функции, 22 проверки)

# Контейнер (GHCR)
docker pull ghcr.io/shuying-code/navicat-rs:latest
docker run --rm ghcr.io/shuying-code/navicat-rs:latest --selftest
```

### Сборка из исходников (Rust 1.89+)

```bash
# Windows (для MSVC нужны Visual Studio Build Tools) / macOS (xcode-select --install)
cargo build --release

# Linux (Debian / Ubuntu)
sudo apt-get install -y build-essential pkg-config \
  libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev \
  libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
```

> Готовые сборки: [Releases](https://github.com/shuying-code/navicat-rs/releases) (с файлом `SHA256SUMS.txt`).

---

<a id="features"></a>

## 📖 Функции и границы

- **Таблицы данных**: пагинация (10–5000 строк/стр., по умолчанию 200), фильтрация, встроенное редактирование, добавление/удаление строк, сортировка по клику на заголовок, полный экспорт.
- **SQL-запросы**: многооператорное выполнение, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>, несколько сеток результатов (200 строк/пакет, до 5000), дерево плана Explain, форматирование SQL, структура/подсказки рефакторинга и история запросов.
- **Проектирование и моделирование**: дизайнер таблиц (редактирование колонок → DDL), ER-диаграммы, конструктор запросов, дизайнер моделей (концептуальная/логическая/физическая · реверс-инжиниринг · сравнение · синхронизация).
- **Перенос данных**: передача данных (маппинг колонок + WHERE), синхронизация данных/структуры, мастер импорта (CSV/JSON/SQL), мастер экспорта (CSV/JSON/SQL/HTML), Data Pump.
- **Эксплуатация и расширения**: резервное копирование/восстановление (включая `VACUUM INTO` для in-memory БД), мониторинг сервера, профилирование данных, анализ схем, генератор данных, маскирование, графики, словарь данных, отчёты, менеджер объектов, поиск значений по всем таблицам, AI-помощник, автоматизация/расписание, сниппеты.
- **Намеренно не реализовано**: облачная синхронизация, командная работа, облачная автоматизация и облачные отчёты, требующие аккаунта или оплаты.

### Статус поддержки движков БД

| Движок | Статус |
|---|---|
| SQLite | **Полностью нативный**: подключение, запросы, CRUD, DDL, скрипты, внешние ключи, PRAGMA (`rusqlite` bundled) |
| PostgreSQL | **Реальный сетевой протокол**: тест подключения + реальные запросы (чистый Rust `postgres`; SSL/TLS и SSH-туннели не реализованы и явно отклоняются при включении) |
| MySQL / MariaDB / Oracle / SQL Server / MongoDB / Redis / Snowflake / DM / ODBC | Конфигурация подключения + офлайн демо-схема (можно подключать по одному в `crates/navicat-infra-db/src/realdb.rs`) |

---

<a id="config"></a>

## ⚙️ Безопасность и конфигурация

| Платформа | Путь к файлу конфигурации |
|---|---|
| Windows | `%APPDATA%\navicat-rs\navicat-rs.json` |
| macOS | `~/Library/Application Support/navicat-rs/navicat-rs.json` |
| Linux | `$XDG_CONFIG_HOME/navicat-rs/navicat-rs.json` или `~/.config/navicat-rs/navicat-rs.json` |

Каталог экспорта и резервных копий по умолчанию: `~/Documents/navicat-rs` (`%USERPROFILE%\Documents\navicat-rs` на Windows).

<details>
<summary><b>Переменные окружения, границы безопасности и оптимизация для слабых ПК</b></summary>

| Переменная | Описание |
|---|---|
| `NAVICAT_RS_THEME` | Тема при запуске: `light` / `dark` / `midnight` / `forest` / `sand` / `graphite` |
| `NAVICAT_RS_DEMO` | `1` — открыть пример запроса и таблицы; `all` — открыть все разделы |
| `NAVICAT_RS_TAB` | Вместе с demo переключает на вкладку с указанной подстрокой в заголовке |
| `APPDATA` / `XDG_CONFIG_HOME` / `HOME` | Стандартные системные переменные каталогов конфигурации |

- **Защита учётных данных**: Windows DPAPI; macOS / Linux каталог `0700` / файл `0600`; запись конфига через временный файл + атомарную замену (повреждённый файл сохраняется как `.json.corrupt`).
- **Защита от инъекций**: при экспорте CSV нейтрализуются префиксы формул `= / + / - / @`; в HTML-отчётах включено экранирование против XSS.
- **Границы безопасности PostgreSQL**: SSL/TLS и SSH-туннели пока не реализованы; при их включении подключение явно отклоняется вместо молчаливого отката к открытому тексту.
- **Слабые устройства**: стартовое окно 960×540, минимальное 760×440 (адаптировано под 1024×600); в Release включены thin-LTO + `strip`.
- **Проверка**: все 22 проверки `--selftest` пройдены; юнит-тесты покрывают атомарную запись, лимиты строк, бэкап/восстановление, защиту CSV/HTML от инъекций, откат транзакций и сохранение/чтение паролей.

</details>

---

<a id="faq"></a>

## ❓ Частые вопросы

<details>
<summary><b>Нужен ли аккаунт или лицензия Navicat?</b></summary>
Нет. Приложение сразу открывает рабочую область без логинов, активации и напоминаний о триале.
</details>

<details>
<summary><b>Почему бинарник для macOS собирается в CI?</b></summary>
Основная рабочая машина — Windows, поэтому универсальный бинарник для macOS собирается на раннере GitHub Actions `macos-latest` (см. `.github/workflows/release.yml`).
</details>

<details>
<summary><b>Могут ли другие движки (кроме SQLite) реально подключаться?</b></summary>
Сейчас SQLite полностью нативен, PostgreSQL работает по реальному сетевому протоколу; остальные движки содержат настройки подключения и офлайн демо-БД и могут расширяться в `crates/navicat-infra-db/src/realdb.rs`.
</details>

<details>
<summary><b>Плохо ли читается текст в тёмной теме?</b></summary>
Исправлено: во всех темах текст, жирные заголовки, шапки таблиц и подписи кнопок подбираются по контрасту. Если вы всё же заметили проблему — прикрепите скриншот в Issue.
</details>

---

<a id="docs"></a>

## 📚 Документация и лицензия

<details>
<summary><b>Развернуть полный индекс документации</b></summary>

| Файл | Содержание |
|---|---|
| [docs/用户操作手册.md](docs/用户操作手册.md) · [EN](docs/用户操作手册.en.md) | Полное руководство пользователя (ZH / EN) |
| [docs/01_逆向分析总报告.md](docs/01_逆向分析总报告.md) | Распаковка пакета, стек технологий и перечень возможностей (ZH) |
| [docs/02_功能矩阵与业务逻辑.md](docs/02_功能矩阵与业务逻辑.md) | Матрица доменов функциональности → статус реализации (ZH) |
| [docs/03_收费与权限去除说明.md](docs/03_收费与权限去除说明.md) | Проверка открытости всех функций (ZH) |
| [docs/04_Rust复刻架构与映射.md](docs/04_Rust复刻架构与映射.md) | Структура проекта и маппинг модулей (ZH) |
| [docs/05_验收报告.md](docs/05_验收报告.md) · [06_十次迭代记录.md](docs/06_十次迭代记录.md) · [07_功能覆盖与差距清单.md](docs/07_功能覆盖与差距清单.md) | Приёмка, итерации и список пробелов (ZH) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) · [docs/RELEASE_NOTES_v0.1.0.md](docs/RELEASE_NOTES_v0.1.0.md) · [docs/README.md](docs/README.md) | Руководство по обратной связи, заметки о релизе и индекс документации |

</details>

> Данный проект является независимой реализацией интерфейса и рабочих процессов. Он не содержит и не вызывает бинарные файлы или лицензии стороннего коммерческого ПО. «Все функции бесплатны и открыты» означает, что сам этот репозиторий не накладывает никаких лицензионных ограничений.

<a id="community"></a>

## 🤝 Участие и обратная связь

Сообщить о проблеме или предложить улучшение можно в [GitHub Issues](https://github.com/shuying-code/navicat-rs/issues/new/choose) (мейнтейнер обычно разбирает их раз в неделю). Перед отправкой ознакомьтесь с [руководством по обратной связи](docs/FEEDBACK.md).

- 📜 [История изменений](CHANGELOG.md) · 🤝 [Руководство для участников](CONTRIBUTING.md) · 🔐 [Политика безопасности](SECURITY.md) · ⚖️ [Кодекс поведения](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Участники и динамика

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
  <p>⭐ Если <b>navicat-rs</b> оказался полезен, поставьте Star для поддержки открытой разработки!</p>
  <p>
    <a href="https://github.com/shuying-code/navicat-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/navicat-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Другие open-source проекты (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Наверх</a>)</p>
