# hw5 — умная розетка с Си ABI

Условие в [TASK.md](TASK.md).

Workspace:

- `smart_socket` — библиотека розетки. Собирается в три артефакта: `libsmart_socket.rlib` (Rust),
  `libsmart_socket.a` (статическая, Си ABI), `libsmart_socket.dylib` / `.so` / `.dll` (динамическая, Си ABI).
  Си-функции в `src/ffi.rs`, заголовок для C — `smart_socket.h`;
- `static_app` — линкует `libsmart_socket.a` статически (см. `build.rs`);
- `dynamic_app` — загружает динамическую библиотеку в рантайме через `libloading`.

## Запуск

Сначала собрать весь workspace (иначе `libsmart_socket.a` и `.dylib` не появятся в `target/debug`):

```
cargo build
cargo run -p static_app
cargo run -p dynamic_app
```

`dynamic_app` ищет библиотеку рядом со своим exe, путь можно передать аргументом:

```
cargo run -p dynamic_app -- /path/to/libsmart_socket.dylib
```

Тесты: `cargo test`
