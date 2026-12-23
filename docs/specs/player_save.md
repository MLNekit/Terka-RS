# Сохранение игрока (.plr)

Статус: research (публичная вики и community-документация).
Реализация: **частично** — `terraria-saves::plr` (AES-128-CBC, заголовок,
метаданные).

## Контейнер

- Файл зашифрован **AES-128-CBC**; ключ и IV — строка `h3y_gUyZ`
  в кодировке UTF-16 LE (16 байт). Ключ публично известен и встроен в игру.
- Payload дополняется нулями до границы блока (community-парсер TEdit
  использует `PaddingMode.None`), а не PKCS7.
- Официальной спецификации нет: terraria.wiki.gg описывает только страницу
  Character (расширение `.plr`, имя хранится внутри файла). Поля документированы
  community-парсерами (TEdit, gopheria, terra-plr, plr-parser, Hydra и др.).
- Контрольной суммы/подписи в публичной документации нет (утверждение одного
  проекта, средняя уверенность).

## Заголовок

1. `version` — int32, **версия формата**, не версия игры.
2. Для `version >= 135` блок метаданных:
   - `word` u64: младшие 7 байт — magic `relogic`, старший байт — тип файла
     (**3** для игрока);
   - `revision` u32 (сколько раз сохранялся);
   - `flags` u64: `favorite` — бит 0.

## Остальные поля (community-документация, не реализовано)

Последовательный поток полей без таблицы секций; наличие зависит от версии:
имя (.NET-строка), сложность (0 Classic, 1 Mediumcore, 2 Hardcore, 3 Journey),
внешность (7 цветов RGB, hair, skinVariant, hideVisual и т.д.), статы
(life/mana/max), флаги прогресса (extraAccessory, biome torches, aegis-фрукты,
deaths, super cart и др.), инвентарь 50 + 4 монеты + 4 патрона, экипировка
(броня 3, аксессуары 7, vanity, dye), miscEquip/miscDye (pet, light, mount,
hook), хранилища (~40 слотов: Piggy Bank, Safe, Defender's Forge, Void Vault),
loadouts (v269), баффы (44 слота на v269+), spawn points, Journey research
и powers (v220), creative sacrifices (v218), temporary items (v214).

Пороговые версии: 10/17 (difficulty), 125, 128, 135, 138, 182, 214, 218, 220,
229, 253, 254, 256, 260, 269, 282, 324.

## Реализация в проекте

- `plr::KEY` (16 байт UTF-16LE), `plr::MAGIC`, `plr::PLAYER_FILE_TYPE`.
- `plr::decrypt` / `plr::encrypt` (AES-128-CBC, нулевой padding).
- `plr::parse` → `PlrFile`: версия, метаданные, имя, сложность, время игры,
  внешность (hair/hairDye/skin), 4 стата, 7 цветов, для v≥124 экипировка
  (20 слотов), красители (10) и основной инвентарь (58 слотов), misc-экипировка
  и красители (5), банки 1–4 (по 40 слотов; favorite только в банке 4 с v≥255),
  Void Vault, баффы (44 сырых слота на v≥252), spawn points, Journey-полномочия
  (цикл `bool → u16 id → bool/f32`), super cart, три loadout-а, voice (пропуск),
  crafting refunds и one-time dialogues.
- `plr::write` сериализует `PlrFile` обратно в расшифрованный payload (зеркально `parse`); тест `character_core_roundtrips` проверяет побайтовое равенство `write(parse(x)) == x`.
- Ошибки: `SaveError::BadPlayerMagic`, `BadPlayerFileType`, `BadPadding`,
  `UnsupportedCreativePower`.
- 4 unit-теста (полное чтение и запись персонажа, не-игрок, мусор,
  старый формат).

## Ограничения и открытые вопросы

- Полная раскладка полей для всех версий не документирована; массив баннеров
  публично не описан.
- Нет эталонного реального `.plr` в проекте: тесты синтетические
  (шифрование тем же публичным ключом).
- Запись поддержана полностью для v≥124; более старые layout'ы
  экипировки не разбираются и потому не переписываются.
- Совпадение с реальным файлом сохранения не проверено.
