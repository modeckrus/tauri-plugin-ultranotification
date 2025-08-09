# tauri-plugin-ultranotification

[![Crates.io](https://img.shields.io/crates/v/tauri-plugin-ultranotification?style=for-the-badge&logo=rust)](https://crates.io/crates/tauri-plugin-ultranotification)
[![docs.rs](https://img.shields.io/badge/docs.rs-tauri--plugin--ultranotification-blue?style=for-the-badge&labelColor=555555&logo=docs.rs)](https://docs.rs/tauri-plugin-ultranotification)

Плагин Tauri для унифицированной работы с локальными и push (FCM) уведомлениями на desktop и mobile платформах.

## Keywords
`tauri`, `plugin`, `notification`, `push`, `fcm`

## Возможности
- Запрос и управление разрешениями на уведомления
- Получение токена (FCM)
- Управление показом уведомлений в foreground
- Кросс‑платформенная API (desktop + mobile)

## Установка
Добавьте зависимость:
```shell
cargo add tauri-plugin-ultranotification
```
Или вручную в `Cargo.toml`:
```toml
[dependencies]
tauri-plugin-ultranotification = "0.1"
```

## Использование (Rust)
`src-tauri/src/main.rs`:
```rust
use tauri_plugin_ultranotification as ultranotification;

fn main() {
  tauri::Builder::default()
    .plugin(ultranotification::init())
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
```

## Использование (Frontend)
Пример вызова команд (TypeScript / JS):
```ts
import { invoke } from "@tauri-apps/api/core";

async function initPermissions() {
  await invoke("plugin:ultranotification|request_permissions");
  const token = await invoke<string>("plugin:ultranotification|get_token");
  console.log("Notification token", token);
}
```

## Команды
| Команда | Описание |
|--------|----------|
| `get_token` | Получить (FCM) токен |
| `request_permissions` | Запросить разрешения |
| `set_show_notifications_in_foreground` | Установить поведение показа уведомлений в foreground |
| `get_show_notifications_in_foreground` | Узнать текущие настройки |
| `show_notification` | Показать локальное тестовое уведомление |

## Feature flags
(пока не используются, зарезервировано для будущих возможностей)

## Документация
Подробности: [docs.rs](https://docs.rs/tauri-plugin-ultranotification)

## Лицензия
Двойная лицензия под MIT и Apache-2.0. См. файлы [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) и [NOTICE](NOTICE).

## Вклад
Issue / PR приветствуются: <https://github.com/modeckrus/tauri-plugin-ultranotification>

## Буфер событий (Android)

Начиная с версии (добавьте номер), плагин буферизует ранние события, которые могли прийти до того как фронт подписался на live‑listeners.

Буфер хранит до 200 последних событий (FIFO). Формат элемента буфера:
```json
{
  "type": "token-received" | "notification-received" | "notification-click",
  "timestamp": 1736538293123,
  "delivered": false,
  "payload": { ... оригинальный payload события ... }
}
```

Команда для чтения и очистки буфера:
```ts
import { drainEvents } from "tauri-plugin-ultranotification";

const events = await drainEvents();
for (const ev of events) {
  switch (ev.type) {
    case "token-received":
      console.log("Restored token:", ev.payload.token);
      break;
    case "notification-received":
      console.log("Replay notification:", ev.payload);
      break;
    case "notification-click":
      console.log("Replay click:", ev.payload);
      break;
  }
}
```

Rust (wasm / leptos пример) — вызов через invoke:
```rust
let raw = invoke("plugin:ultranotification|drain_events", JsValue::NULL).await?;
```

Desktop сейчас возвращает пустой массив `events: []` (можно расширить при необходимости).

Рекомендованный порядок инициализации на фронте:
1. Вызвать `drainEvents()` сразу после старта.
2. Реплейнуть события в те же обработчики, что используются для live listeners.
3. Затем зарегистрировать live listeners (`onNotificationReceived`, `onTokenReceived`, `onNotificationClick`).

Если требуется защищаться от двойной обработки (например, событие уже успело прийти live и попало в буфер), можно:
- хранить локально максимальный обработанный `timestamp` и фильтровать
- или использовать поле `delivered` (по умолчанию сейчас `false` — фронт решает, считать ли уже доставленным).

Ограничения / замечания:
- Буфер живёт только в памяти процесса (не переживает перезапуск приложения).
- Размер буфера настраивается в Kotlin (константа `MAX_BUFFER_SIZE`).
- Permission события (`permissionStateChange`) умышленно не буферизуются.

## План
- [ ] iOS поддержка push (и буферизация на iOS)
- [ ] Каналы уведомлений / категории
- [ ] Дополнительные payload данные
- [ ] Persist буфера между запусками (опционально)

---
Авторы: Modeck Rus
