<div align="center">
  <img src="crates/cogravity-app/src-tauri/icons/icon.png" width="84" height="84" alt="OrbitSpaces Logo" />
  <h1>OrbitSpaces</h1>
  <p><strong>Local Windows profile (Spaces) &amp; shortcut manager for Google Antigravity 2.0.</strong></p>
  <p><strong><a href="README.md">English</a></strong> · <strong><a href="README.ru.md">Русский</a></strong> · <strong><a href="README.zh-CN.md">简体中文</a></strong></p>
</div>

![OrbitSpaces Demo](docs/media/orbitspaces_demo.gif)

### Screenshots
| Spaces Dashboard | How It Works |
| :---: | :---: |
| ![Dashboard](docs/media/os_main.png) | ![How It Works](docs/media/os_help.png) |

## Features
- **100% Account Isolation**: each Space runs as an independent `Antigravity.exe` process with its own `--user-data-dir` and isolated `.gemini` token store — zero proxy, zero quota pooling, zero binary patching.
- **Color-Badged Desktop Shortcuts**: distinct Desktop & Start Menu shortcuts with subtle window tinting and `0 MB` background RAM once launched.
- **Obsidian Teal UI**: clean dark interface with multilingual support (EN / 繁 / 简).

## Build from Source
Requires Windows 10/11, [Rust](https://rustup.rs/) (MSVC), and Node.js 20+:
```powershell
cd crates\cogravity-app
npm install
npm run tauri build
```

## License
MIT — see [LICENSE](LICENSE).
