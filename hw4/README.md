# hw4 — паттерны в умном доме

Условие в [TASK.md](TASK.md).

- билдер: `HouseBuilder` → `src/builder.rs`, пример `cargo run --example builder`;
- компоновщик отчётов: `Reporter` → `src/report.rs`, пример `cargo run --example reporter`;
- подписчики комнаты (observer): `Subscriber` → `src/subscriber.rs`, `Room::subscribe`, пример `cargo run --example subscriber`.

Всё из hw3 (имитаторы, `remote_house`) осталось, запуск такой же — см. `../hw3/README.md`.

```
cargo test
```
