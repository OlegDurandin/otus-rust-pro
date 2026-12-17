# hw3 — умные устройства по сети

Условие в [TASK.md](TASK.md).

- розетка: `SmartSocket::new(on, power)` — имитация для тестов, `SmartSocket::remote(addr)` — работа по TCP;
- термометр: `SmartThermometer::new(t)` — имитация, `SmartThermometer::listen(addr)` — слушает UDP в отдельном потоке;
- `src/bin/socket_sim.rs` — имитатор розетки (адрес из аргументов);
- `src/bin/thermo_sim.rs` — имитатор термометра (адрес и период из файла в `config/`).

Протокол розетки: строка-команда `on` / `off` / `state` / `power`, в ответ одна строка.

## Запуск

Имитаторы, каждый в своём терминале:

```
cargo run --bin socket_sim -- 127.0.0.1:7001 1800
cargo run --bin socket_sim -- 127.0.0.1:7002 40
cargo run --bin thermo_sim -- config/kitchen_thermo.conf
cargo run --bin thermo_sim -- config/bedroom_thermo.conf
```

Пример с удалёнными устройствами (без имитаторов покажет ошибки):

```
cargo run --example remote_house
```

Старый пример и тесты:

```
cargo run
cargo test
```
