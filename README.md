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

## План
- [ ] iOS поддержка push
- [ ] Каналы уведомлений / категории
- [ ] Дополнительные payload данные

---
Авторы: Modeck Rus
