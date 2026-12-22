# Снаряды: таксономия и отрисовка

Статус: частично подтверждено (id и размеры текстур измерены; поворот и кадры
частично). Источники: terraria.wiki.gg (Projectile IDs), установка игры только
на чтение, декодирование XNB инструментами проекта.

## Конвенция ассетов

- `Content/Images/Projectile_<TerrariaId>.xnb`; в клиенте это
  `SpriteKey::Projectile(id)`.
- Размер кадра берётся из текстуры (`Main.projFrames`), а не из хитбокса:
  хитбокс `Projectile` 8×8 и `Hazard` 12×12 не задают размер спрайта.

## Наши типы → Terraria

Внутренние id `ProjectileType` не совпадают с Terraria id.

| наш снаряд | Terraria id | текстура | размер | кадр × число | поворот | уверенность |
|---|---|---|---|---|---|---|
| Arrow | 1 Wooden Arrow | Projectile_1 | 14×32 | 14×32 × 1 | по скорости, +90° | id верно; кадр гипотеза |
| EyeLaser | 83 Eye Laser | Projectile_83 | 2×60 | 2×60 × 1 | по скорости, +90° | аналог, не подтверждено |
| Feather | 38 Harpy Feather | Projectile_38 | 14×24 | 14×24 × 1 | по скорости, +90° | высокая |
| Stinger | 55 Stinger | Projectile_55 | 10×18 | 10×18 × 1 | по скорости, +90° | высокая |
| WaterSphere | 33 Water Sphere (NPC-снаряд) | NPC_33 | 16×16 | 16×16 × 1 | без вращения | высокая |
| ShadowBeam | 290 Shadow Beam | Projectile_290 | 1×1 | 4×4 (растяжение) | по скорости | средняя |
| Javelin | 508 Javelin (hostile) | Projectile_508 | 16×68 | 16×68 × 1 | по скорости, +90° | высокая |
| FrostBlast | 128 Frost Blast | Projectile_128 | 16×16 | 16×16 × 1 | без вращения | высокая |
| PaladinsHammer | 300 Paladin's Hammer (hostile) | Projectile_300 | 38×38 | 38×38 × 1 | по скорости | высокая |
| InfernoBolt | 291 Inferno Bolt (hostile) | 1×1 прозрачная (суррогат Projectile_295) | 12×12 | 12×12 × 1 | без вращения | средняя |
| DesertCurse | 596 Desert Spirit's Curse | Projectile_596 | 20×120 | 20×20 × 6 | без вращения | средняя |
| FrostBeam | 257 Frost Beam | Projectile_257 | 2×120 | 2×120 × 1 | по скорости, +90° | средняя |
| AncientStorm | 657 Ancient Storm (hostile) | Projectile_657 | 60×60 | 60×60 × 1 | без вращения | высокая |
| LostSoul | 293 Lost Soul (hostile) | Projectile_293 (прозрачная) → суррогат Projectile_295 | 12×12 | 12×12 × 1 | без вращения | средняя |
| Rocket | 303 Rocket (Skeleton Commando) | Projectile_303 | 14×20 | 14×20 × 1 | по скорости, +90° | высокая |
| SniperBullet | 302 Sniper Bullet | Projectile_302 | 2×136 | 2×136 × 1 | по скорости, +90° | средне-высокая |
| DeadeyeBullet | 180 Deadeye Bullet | Projectile_180 | 2×20 | 2×20 × 1 | по скорости, +90° | средне-высокая |
| RuneBlast | 129 Rune Blast | Projectile_129 | 16×16 | 16×16 × 1 | без вращения | средняя |
| DemonSickle | 44 Demon Sickle (hostile) | Projectile_44 | 48×48 | 48×48 × 1 | по скорости | средняя |
| UnholyTrident | 115 Unholy Trident (hostile) | Projectile_115 | 48×48 | 48×48 × 1 | по скорости, +45° | высокая |
| BloodShot | 811 Blood Shot | Projectile_811 | 72×72 | 72×72 × 1 | без вращения | высокая |
| JungleSpike | 176 Jungle Spike | Projectile_176 | 10×20 | 10×20 × 1 | по скорости, +90° | высокая |
| Nail | 498 Nail (hostile) | Projectile_498 | 6×14 | 6×14 × 1 | по скорости, +90° | высокая |
| PoisonSpit | 572 Poison Spit | Projectile_572 (прозрачная) | 16×16 | 16×16 × 1 | без вращения | высокая |
| Shadowflame | 299 Shadowflames (hostile) | Projectile_299 (прозрачная) | 1×1 | 1×1 × 1 | без вращения | средняя |
| Skull | 270 Skull | Projectile_270 | 26×90 | 26×30 × 3 | по скорости | высокая |

Стрелок-скелет на сервере стреляет враждебной стрелой (`Projectile_82`,
Flaming Arrow, 14×32).

## Представительные id для стреляющих NPC

| владелец | Terraria id | размер | кадр × число |
|---|---|---|---|
| SkeletonArcher | 82 Flaming Arrow | 14×32 | 1 |
| Skeletron | 270 Skull | 26×90 | 26×30 × 3 |
| Wall of Flesh | 83 Eye Laser | 2×60 | 1 |
| The Destroyer | 100 Death Laser | 2×60 | 1 |
| Retinazer | 83 / 100 | 2×60 | 1 |
| Spazmatism | 96 Cursed Flame / 101 Eye Fire | 16×16 | 1 |
| Skeletron Prime | 102 Bomb (+100 лучи) | 22×48 | 22×22 × 2 |
| Deerclops | 961 Ice Spike / 962 Debris | 200×240 / 102×136 | 200×48 × 5 / 102×34 × 4 |
| Martian Saucer | 447 Deathray / 448 Rocket / 449 Laser | 42×48 / 14×84 / 6×10 | 1 / 14×28 × 3 / 1 |
| Ice Queen | 348 Frost Wave / 349 Frost Shard | 80×48 / 12×150 | 1 / 12×30 × 5 |
| Everscream | 346 Ornament / 345 Pine Needle | 18×52 / 6×32 | 18×24 × 2 / 1 |
| Golem | 259 Eye Beam | 8×48 | 1 |
| Empress of Light | 873 Prismatic Bolt / 919 Ethereal Lance | 72×72 / 120×24 | 1 / 1 |

Остальные владельцы (Plantera, Duke Fishron, Moon Lord, Queen Slime, Pumpking,
Flying Dutchman, Lunatic Cultist, Martian Drone) — в таблице исследования с
представительными id и средней уверенностью.

## Общие правила отрисовки

1. Кадр `i` = строка `i` сверху: `source = (0, i·frameHeight, width, frameHeight)`.
2. `frameCounter` растёт каждый тик; порог зависит от AI.
3. Поворот чаще всего `atan2(vy, vx)`; для спрайтов, нарисованных «вверх»
   (стрелы, жало, перо, лазеры 2×60), добавляется +90°.
4. Зеркалирование: `FlipHorizontally` при отрицательном направлении; симметричным
   снарядам (шары, вода) не нужно.
5. Магические орбы и вода обычно не следуют строго за скоростью; бомбы крутятся.
6. Origin по умолчанию центр кадра; у части снарядов есть `DrawOffsetX`/
   `DrawOriginOffsetY` (не измерены).

## Что нужно для сетевой синхронизации

`ProjectileSpawn` уже несёт `id, owner, x, y, vx, vy, damage, kind`. Минимум для
одинакового рисования: `kind` + позиция + скорость (поворот выводится из
скорости). Для полного паритета пригодятся `frame`/`frame_age`, `rotation` для
не-скоростных типов, `sprite_direction`, `scale`.

## Реализация

- `ProjectileType` покрывает 0..=23; в 24 ветках боссов серверного AI тип
  выбирается один раз на ветку (`let shot = ...`) и передаётся в
  `push_hazard_typed`; ветка `_` остаётся `Generic`.
- Одна представительная текстура на ветку босса: разные атаки одной ветки
  (фазы, веера) пока не различаются.
- Хитбокс hazard (12×12) не равен размеру спрайта; спрайт рисуется в
  натуральную величину вокруг центра.

## Не подтверждено

- Число кадров у листов без прозрачных разделителей (`Main.projFrames` задаётся
  кодом и из текстуры не выводится).
- Точные origin/DrawOffset по id.
- Поворот и зеркалирование по конкретным id (применено общее правило).
- У Eye of Cthulhu нет vanilla-снаряда; 83 — подбор.
- Water Sphere — «projectile NPC» 33 (не projectile id): текстура `NPC_33`,
  скорость 22.5 тайла/с (≈360 px/s), проходит сквозь блоки. `Projectile_27` —
  это Water Bolt игрока, не снаряд Dark Caster.
- Полностью прозрачные `Projectile_433` и `Projectile_922` в этой установке.
- Тайминги анимации и режимы blend/lighting по id.
