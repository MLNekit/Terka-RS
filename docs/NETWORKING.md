# Сеть

Цель: собственный клиент/сервер на Rust с протоколом Terraria и безопасной обработкой
недоверенных данных.

## Реализовано (`terraria-net`)

### Frame

```
u16 little-endian length   // длина всей рамки, включая эти 2 байта и id
u8  message id
..  payload
```

- Минимальная рамка: 3 байта.
- Максимум: 65 535 байт (предел `u16`).
- Чтение: проверка длины, точное чтение payload, `None` только при чистом EOF.
- Запись: отказ, если рамка не влезает в `u16`.

### Payload primitives

- Little-endian целые.
- .NET `7BitEncodedInt`.
- Строка: 7-bit длина + UTF-8.
- Все чтения bounds-checked; лишние байты после разбора поля отвергаются.

### Handshake

Реализован первый обмен:

```
client -> server: ConnectRequest(1)   [string "Terraria<release>"]
server -> client: ContinueConnecting(3) [u8 slot, u8 server flags]
```

- Сервер проверяет release и назначает слот.
- Клиент принимает слот.
- TCP-транспорт: blocking `TcpStream`, timeouts в тесте, localhost.

Release для 1.4.6.2 сейчас передаётся параметром (в тестах 329); точное значение
`Main.curRelease` ещё нужно подтвердить по оригиналу.

### World Info (7)

Разбирается стабильный префикс: time, day/moon flags, moon phase, размеры мира,
spawn, surface/rock layer, world id, имя, game mode. Остаток payload сохраняется
без изменений и записывается обратно, поэтому сообщение round-trip'ится
побайтово.

### Tile Section (10)

- Читается header: compressed flag, start X/Y, width/height.
- Размеры проверяются; произведение ограничено 32M тайлов.
- Payload при `compressed` распаковывается zlib-декодером с лимитом 64 MiB.
- Tile stream декодируется построчно с RLE:
  - 1–3 flag-байта;
  - block id (`u8` или `u16`), frame X/Y для frame-important блоков;
  - wall id (`u8` + опциональный старший байт), paint;
  - жидкость (water/lava/honey), wires, slope/half-block, actuator.
- Chests и signs разбираются в типизированные записи.
- Tile entities: count и payload сохраняются в секции; типизированный разбор
  доступен через `TileSection::tile_entities(version)`.
- Исходные stored bytes сохраняются, поэтому запись не зависит от повторного
  сжатия.
- `TileSection::rebuild` пересобирает payload из модели:
  - RLE-раны разбиваются по пределу `i16` (до 32 768 тайлов);
  - one-byte/two-byte RLE выбирается по длине;
  - flags, block/wall, frame, paint, liquid, wires, slope, actuator кодируются
    обратно;
  - chests/signs и tile-entity tail пишутся из модели;
  - при `compressed` данные снова сжимаются zlib.
- `TileSection::new` собирает секцию из модели тайлов, после чего `rebuild`
  готовит payload к отправке.

### Синхронизация мира

Сервер кодирует свой мир в `WorldInfo` + `TileSection` кадры
(`terraria-server::world_sync`):

- секции 200×150 тайлов, row-major;
- chest-записи передают позицию и имя; содержимое сундуков идёт отдельно;
- `GameServer::publish_world` сохраняет кадры в `SessionServer`, и каждый
  новый клиент получает их сразу после session response, до snapshot
  сущностей;
- клиент (`--connect`) применяет секции к локальному миру и один раз
  пересчитывает освещение после серии секций;
- провода/склоны/actuator/half-block из packed flags пока не маппятся в
  протокол;
- frame-important bitset не передаётся: frame-координаты блоков не
  синхронизируются.

## Устойчивость и лимиты

- Сетевые парсеры проверяют все длины и не паникуют на усечённых данных.
- Мутационные тесты перемешивают валидные frame/Tile Section и требуют, чтобы
  разбор завершался `Ok` или типизированной ошибкой.
- `TokenBucket` (packet rate limiting): burst, пополнение по времени, отказ при
  cost больше burst.
- `Server` loop: `bind`, `accept`, `serve_handshake`.
  - connection bucket ограничивает новые подключения;
  - на каждое соединение выдаётся отдельный packet bucket;
  - handshake читает и пишет по одному пакету, каждый расходует токен.

### Update Player (13)

Разбирается и пишется префикс: player slot, control/pulley/misc/sleeping flags,
selected item, позиция `f32` и опциональная скорость (при pulley bit 2).
Остаток payload сохраняется lossless.

Клиент кодирует movement в `control` (биты left/right/up/down/jump) и добавляет
в хвост сообщения `u32` sequence (наше расширение). Session-слой сохраняет
последний `PlayerSync` слота в `SessionRegistry` (позиция, control, sequence).

`GameServer::tick` применяет вводы подключённых сессий к `GameState`
(создаёт игрока по первому sync, если его ещё нет), симулирует шаг и публикует
авторитетный `PlayerSync` для каждого сетевого слота с последней обработанной
последовательностью. Клиент по своему слоту отбрасывает подтверждённые вводы и
проигрывает неподтверждённые заново от авторитетной позиции/скорости
(client-side prediction + reconciliation); позиции остальных слотов
сглаживаются интерполяцией.

### NPC Update (23)

Разбираются: NPC slot, позиция/скорость, target, flags 1/2, AI-float'ы по
установленным AI-битам, net id, опциональные multiplayer-difficulty поля,
strength multiplier и life (1/2/4 байта). Хвост payload сохраняется lossless.

### Player HP (16)

`u8 slot`, `i16 hp`, `i16 maxHp`. Сервер публикует сообщение при изменении
здоровья игрока; значение также сохраняется в snapshot-состоянии для новых
подключений.

### Item Drop (21)

Разбираются: item slot, позиция/скорость, stack, prefix, no-delay flag и
item net id. Поля проверяются на точное потребление payload.

### Projectile Spawn (252, расширение)

`u8 owner`, позиция/скорость `f32`×4, `i32 damage`. Сервер проверяет
конечность чисел и неотрицательный урон, кладёт спавн в очередь сессии;
`GameServer::tick` создаёт снаряд в `GameState`, дальше он живёт
авторитетной симуляцией. Клиент отправляет сообщение при выстреле, локальный
снаряд остаётся визуальным.

### Item Pickup (253, расширение)

`i16 item_id` стабильного сетевого id дропа. Клиент отправляет запрос после
полного подбора; сервер удаляет дроп из `GameState` и рассылает `Item Drop`
с `stack = 0`, что для клиентов означает удаление. Id дропов выдаёт сервер,
поэтому они не зависят от индекса в массиве.

### Сессии и reconnect

`SessionRegistry` хранит до 255 слотов, состояние игрока (имя, позиция, жизнь)
и identity-token сессии из OS CSPRNG (`getrandom`). Если CSPRNG недоступен,
слот не выдаётся (fail closed). После обрыва слот резервируется на grace-период
и не выдаётся новым клиентам; reconnect принимается только с совпадающим
токеном. После истечения grace состояние и токен очищаются, слот
переиспользуется.

Расширение протокола (не vanilla):

```
SessionRequest  (250): u8 hasToken, [u64 token]
SessionResponse (251): u8 slot, u64 token, u8 reconnected
```

`SessionServer` принимает соединения, запускает handler-поток на клиента,
выполняет handshake и обмен session-сообщениями. Затем handler читает
`Update Player` до EOF и обновляет состояние игрока; при обрыве слот получает
grace-статус. Время передаётся параметром, поэтому логика детерминирована.

Каждое соединение имеет writer-поток и sender в общем hub. Входящие
`NPC Update`/`Item Drop` валидируются кодеком, сохраняются в серверном
`ServerEntities` и рассылаются остальным подключённым клиентам (без эха
отправителю). Новый клиент после session response получает snapshot всех
известных NPC/items.

`SessionServer::tick(dt)` выполняет авторитетный шаг:
- NPC двигается к ближайшему подключённому игроку со скоростью из
  `SimulationConfig`;
- item получает гравитацию, движется и отражается от границ мира;
- обновлённые frames рассылаются всем клиентам.

TCP-тесты проверяют доставку от A к B, snapshot для поздно подключившегося C
и то, что после `tick` клиент получает изменённое сервером состояние, а не
исходное клиентское.

## Tile entities

`tile_entity::TileEntity` кодирует и декодирует все типы формата 1.4:

- TrainingDummy, ItemFrame, LogicSensor;
- DisplayDoll (items/dyes/misc, pose, extra slots по версии);
- WeaponsRack, HatRack, FoodPlatter, Pylon;
- DeadCellsDisplayJar, KiteAnchor, CritterAnchor.

Неизвестный тип и усечённый payload возвращают типизированную ошибку.

## Безопасность

- Длина рамки ограничена `u16`.
- Payload не выделяется больше объявленной рамки.
- Нет паник на усечённых/испорченных данных: ошибки типизированы.
- Handshake-state-machine отвергает чужие message id, неверную версию и
  повторные шаги.

## Тесты

- Round-trip одной и двух рамок подряд.
- Длины 0/1/2 отвергаются.
- Усечённый payload.
- Слишком большая запись.
- Все усечения валидной рамки.
- In-memory handshake.
- Неверная версия, неверный id, хвостовые байты.
- Реальный TCP handshake на `127.0.0.1:0`.

## Не реализовано

- Полная паритетная симуляция Terraria NPC/items (есть базовый серверный
  tick, но без мира, AI-контента и урона по серверным правилам).
- World-data sync реализована частично: World Info и Tile Sections отправляются и применяются, но без frame-important bits, содержимого сундуков и предсказания игрока.
- Полная совместимость с живым сервером 1.4.6.2 (session-сообщения 250/251 —
  наше расширение).
- Steam P2P.
- Переподключение, rate limiting, защита от медленных клиентов.
- Steam P2P и совместимость с оригинальным сервером.
- Точная версия протокола для 1.4.6.2.
