# OrbitSpaces

**[English](README.md)** · **[Русский](README.ru.md)** · **[简体中文](README.zh-CN.md)**

Локальный менеджер изолированных профилей (Spaces) и ярлыков для официального Google Antigravity 2.0 на Windows (Rust + Tauri + React).

## Возможности
- **Строгая изоляция аккаунтов**: каждый Space запускается как отдельный процесс `Antigravity.exe` со своим `--user-data-dir` и изолированным хранилищем токенов `.gemini`.
- **Обновлённый UI (Obsidian Teal)**: чистая тёмная тема с акцентными карточками и интуитивным тулбаром.
- **Ярлыки и цветовые метки**: отдельные ярлыки на рабочем столе и лёгкая цветовая подсветка окон для каждого профиля.
- **100% локально**: без прокси, без перехвата трафика, только официальный Google OAuth.

## Сборка из исходников
Требуется Windows 10/11, Rust (MSVC) и Node.js 20+:
```powershell
cd crates\cogravity-app
npm install
npm run tauri build
```

## Лицензия
MIT — см. [LICENSE](LICENSE).
