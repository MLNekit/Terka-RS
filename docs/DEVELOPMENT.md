# Разработка

## Окружение

- Windows 10/11, PowerShell (`pwsh`).
- Rust stable (проверено на 1.100.0). Тулчейн на этой машине:
  `C:\Users\Nikita\.cargo\bin` (не в PATH по умолчанию):

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

- Кэш Cargo держим внутри проекта, чтобы ничего не создавать за пределами рабочей папки:

```powershell
$env:CARGO_HOME = "E:\Documents\MyAPP\rust_terraria\.cache\cargo"
```

- Игра для чтения данных: `D:\SteamLibrary\steamapps\common\Terraria`
  (`$env:TERRARIA_DIR`), tModLoader: `D:\SteamLibrary\steamapps\common\tModLoader`.

## Команды

```powershell
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo doc --workspace --no-deps
```

## Уровни тестов

1. **Unit/synthetic** — всегда, без внешних данных (сборка XNB в памяти и т.п.).
2. **Real-data** — включаются `TERRARIA_DIR`; без него тест печатает `skipping ...` и
   проходит. Читают файлы установки только для чтения.
3. **Heavy check** — `terraria-tools assets check --install <dir> --all`: все файлы
   установки, отчёт об ошибках.

## Правила кода

- `#![forbid(unsafe_code)]`; никакого `unsafe` без отдельного ADR.
- В библиотеках запрещены `unwrap`, `expect`, `panic!`; ошибки — `thiserror`-энумы.
- Внешние байты читаются только через `ByteReader` с проверкой границ.
- Не выделять память по размеру из недоверенного заголовка без верхней границы.
- Публичные элементы документированы; модули начинаются с описания формата.
- Форматирование: `cargo fmt` (стиль rustfmt по умолчанию), линты workspace.
- Зависимости: только permissive-лицензии (см. LEGAL.md), добавлять осознанно.

## Работа с субагентами

Доступны: `explorer` (разведка, поиск, документация), `fixer` (механические
многофайловые правки), `oracle` (архитектура, сложные решения), `designer` (UI/UX).

- Параллельно запускаем независимые исследования (форматы файлов, протокол, AI NPC).
- Результаты фиксируются в `docs/reference/` (сырые наблюдения и выводы), а не только в чате.
- Крупные изменения сначала проектируются (ADR/план), потом делаются.

## Документация

- `docs/GOAL.md` — требования и их проверка.
- `docs/ARCHITECTURE.md` — крейты и инварианты.
- `docs/ROADMAP.md` — этапы.
- `docs/COMPATIBILITY.md` — форматы, сохранения, сеть, tML.
- `docs/LEGAL.md` — юридические рамки.
- `docs/LEDGER.md` — контрольные точки: сделано/проверено/дальше.
- `docs/adr/` — принятые решения.
- `docs/reference/` — собранные факты об игре (без ассетов и чужого кода).

## Коммиты

Маленькие, по смыслу: `M1: XNB container + LZX`, `docs: архитектура`. Язык сообщений —
английский или русский, единообразно в пределах изменения.
