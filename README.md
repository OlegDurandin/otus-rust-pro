# OTUS Rust Developer. Professional — домашние работы

| Работа | Тема |
|--------|------|
| [hw1](hw1) | Заготовка библиотеки «Умный дом» |
| [hw2](hw2) | Доработка умного дома: коллекции, ошибки, макрос, трейт отчёта |
| [hw3](hw3) | Розетка по TCP, термометр по UDP, имитаторы устройств |
| [hw4](hw4) | Паттерны: билдер, компоновщик, observer |
| [hw5](hw5) | Умная розетка с Си ABI, статическая и динамическая линковка |
| [hw6](hw6) | Backend + desktop-клиент на Tauri (описание ниже) |

Условие каждой работы — в `hwN/TASK.md`.

---

## hw6 — управление умным домом: backend + Tauri

### Архитектура

```
┌──────────────── desktop (Tauri) ───────────────┐
│  ui/ (HTML, CSS, JS)                           │
│      │ invoke("list_rooms", ...)               │
│      ▼                                         │        HTTP/JSON        ┌──────── backend (axum) ────────┐
│  src/main.rs  #[tauri::command]  ──► src/api.rs ├──────────────────────►│ REST API  ──►  House (в памяти) │
│                                    (reqwest)   │                         └────────────────────────────────┘
└────────────────────────────────────────────────┘
                     shared — общие типы запросов/ответов (Room, Device, Report, ...)
```

Workspace `hw6/`:

- `backend` — REST-сервис на axum + tokio. Данные хранятся в памяти (`Arc<Mutex<House>>`),
  комнаты и устройства получают числовые id. Ошибки отдаются как `{"error": "..."}`
  с кодом 400 (валидация), 404 (не найдено), 409 (такое имя уже есть).
- `desktop` — приложение на Tauri 2. Интерфейс — обычные HTML/CSS/JS в `desktop/ui` (без npm и сборщиков).
  UI вызывает только команды Tauri через `invoke`; команды (`desktop/src/main.rs`) делают
  HTTP-запросы к backend (`desktop/src/api.rs`). Напрямую UI к backend не обращается.
- `shared` — структуры, которые сериализуются в JSON, общие для backend и desktop.

Устройство: `id`, `name`, `kind` (`socket` / `thermometer`), `status` (`on` / `off`).

### REST API

| Метод | Путь | Что делает |
|-------|------|------------|
| GET | `/rooms` | список комнат |
| POST | `/rooms` `{"name"}` | добавить комнату |
| GET | `/rooms/{id}` | информация о комнате |
| DELETE | `/rooms/{id}` | удалить комнату (вместе с устройствами) |
| GET | `/rooms/{id}/devices` | устройства комнаты |
| POST | `/rooms/{id}/devices` `{"name", "kind", "status"?}` | добавить устройство (`status` по умолчанию `off`) |
| GET | `/rooms/{id}/devices/{device_id}` | информация об устройстве |
| DELETE | `/rooms/{id}/devices/{device_id}` | удалить устройство |
| GET | `/report` | отчёт: число комнат и устройств, по типам, по статусам, список комнат с числом устройств |

Пример:

```
curl -X POST localhost:3000/rooms -H 'content-type: application/json' -d '{"name":"Кухня"}'
curl -X POST localhost:3000/rooms/1/devices -H 'content-type: application/json' -d '{"name":"Чайник","kind":"socket","status":"on"}'
curl localhost:3000/report
```

### Запуск backend

```
cd hw6
cargo run -p backend
```

### Запуск desktop-приложения

В другом терминале, при запущенном backend:

```
cd hw6
cargo run -p desktop
```

Tauri CLI и Node.js не нужны, хватает `cargo`. Под Linux для Tauri нужны системные пакеты
(webkit2gtk и др., см. https://tauri.app/start/prerequisites/), на macOS — Xcode Command Line Tools.

В приложении: список комнат и добавление комнаты (слева), информация о выбранной комнате,
её устройства и добавление устройства (по центру), информация о выбранном устройстве и отчёт
о доме (справа, кнопка «Отчёт о доме»). Пока идёт запрос, в шапке видно «загрузка…»,
ошибки backend (в т.ч. если он не запущен) показываются красной плашкой.

### Тесты

```
cd hw6
cargo test
```

- `backend/tests/api.rs` — интеграционные тесты: поднимают backend на свободном порту и проверяют
  по HTTP создание/получение/список/удаление комнат и устройств, отчёт и ошибочные запросы;
- `backend/src/house.rs` — модульные тесты логики дома;
- `desktop/src/api.rs` — HTTP-клиент desktop против настоящего backend и случай, когда backend недоступен.

### Конфигурация

| Переменная | Кто читает | По умолчанию | Описание |
|------------|-----------|--------------|----------|
| `BACKEND_ADDR` | backend | `127.0.0.1:3000` | адрес, на котором слушает backend |
| `SMART_HOME_API` | desktop | `http://127.0.0.1:3000` | адрес backend для desktop-приложения |

Например, на другом порту:

```
BACKEND_ADDR=127.0.0.1:8080 cargo run -p backend
SMART_HOME_API=http://127.0.0.1:8080 cargo run -p desktop
```
