# Firebase Notifications Demo - Leptos Example

Минималистичное demo приложение для демонстрации работы с Firebase уведомлениями в Tauri.

## Настройка Firebase

1. Создайте проект в [Firebase Console](https://console.firebase.google.com/)
2. Добавьте Android приложение с package name: `com.modeck.leptos_example`
3. Скачайте `google-services.json` файл
4. Замените файл `src-tauri/gen/android/app/google-services.json` на скачанный

## Запуск

### Web версия
```bash
cd examples/leptos-example/ui
trunk serve
```

### Android версия
```bash
cd examples/leptos-example/src-tauri
tauri android dev
```

## Функциональность

- **Get Firebase Token** - получение токена устройства для отправки push уведомлений
- **Request Permissions** - запрос разрешений на отправку уведомлений

## Тестирование уведомлений

После получения токена, вы можете отправить тестовое уведомление через Firebase Console:
1. Перейдите в Firebase Console → Cloud Messaging
2. Создайте новое сообщение
3. Вставьте полученный токен в поле "Registration token"
4. Отправьте сообщение

## Структура

- `ui/src/app.rs` - основной UI компонент
- `src-tauri/src/lib.rs` - Tauri приложение с подключенным плагином
- `ui/styles.css` - минималистичные стили
