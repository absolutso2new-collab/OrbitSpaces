<div align="center">
  <img src="crates/cogravity-app/src-tauri/icons/icon.png" width="84" height="84" alt="OrbitSpaces Logo" />
  <h1>OrbitSpaces</h1>
  <p><strong>Локальный менеджер изолированных профилей (Spaces) и ярлыков для Google Antigravity 2.0 на Windows.</strong></p>
  <p><strong><a href="README.md">English</a></strong> · <strong><a href="README.ru.md">Русский</a></strong> · <strong><a href="README.zh-CN.md">简体中文</a></strong></p>
</div>

![OrbitSpaces Demo](docs/media/orbitspaces_demo.gif)

### Скриншоты
| Главный экран | Как это работает |
| :---: | :---: |
| ![Главный экран](docs/media/os_main.png) | ![Как это работает](docs/media/os_help.png) |

## Возможности
- **100% изоляция аккаунтов**: каждый Space запускается как отдельный процесс `Antigravity.exe` со своим `--user-data-dir` и изолированным `.gemini` — без прокси, без патчинга бинарников и без смешивания квот.
- **Ярлыки и цветовые метки**: отдельные ярлыки на рабочем столе и в меню Пуск, `0 МБ` фоновой памяти после запуска.
- **Интерфейс Obsidian Teal**: тёмная тема с поддержкой нескольких языков (EN / 繁 / 简).

## Сборка из исходников
Требуется Windows 10/11, [Rust](https://rustup.rs/) (MSVC) и Node.js 20+:
```powershell
cd crates\cogravity-app
npm install
npm run tauri build
```

## Лицензия
MIT — см. [LICENSE](LICENSE).
