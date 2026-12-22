<div align="center">
  <img src="crates/cogravity-app/src-tauri/icons/icon.png" width="84" height="84" alt="OrbitSpaces Logo" />
  <h1>OrbitSpaces</h1>
  <p><strong>适用于 Windows 的 Google Antigravity 2.0 本地隔离工作区（Spaces）与快捷方式管理器。</strong></p>
  <p><strong><a href="README.md">English</a></strong> · <strong><a href="README.ru.md">Русский</a></strong> · <strong><a href="README.zh-CN.md">简体中文</a></strong></p>
</div>

![OrbitSpaces Demo](docs/media/orbitspaces_demo.gif)

### 界面截图
| 主界面 | 工作原理 |
| :---: | :---: |
| ![主界面](docs/media/os_main.png) | ![工作原理](docs/media/os_help.png) |

## 核心功能
- **100% 账号隔离**：每个 Space 作为独立 `Antigravity.exe` 进程运行，拥有独立的 `--user-data-dir` 与 `.gemini` 令牌目录——无代理、无配额池化、不修改原版程序。
- **彩色桌面快捷方式**：独立桌面与开始菜单快捷方式，启动后后台占用 `0 MB` 内存。
- **Obsidian Teal 界面**：清爽深色主题，支持多语言切换（EN / 繁 / 简）。

## 从源码构建
需要 Windows 10/11、[Rust](https://rustup.rs/)（MSVC）与 Node.js 20+：
```powershell
cd crates\cogravity-app
npm install
npm run tauri build
```

## 许可证
MIT — 详见 [LICENSE](LICENSE)。
