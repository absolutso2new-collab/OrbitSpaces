<div align="center">
  <img src="docs/assets/logo.svg" width="76" height="76" alt="CoGravity Logo" />
  <h1>CoGravity</h1>
  <p>
    <strong>面向未修改官方 Google Antigravity 2.0 的本地 Windows 配置文件与桌面快捷方式管理工具。</strong><br />
    采用类似 Chrome 多配置文件的独立目录隔离，方便同一名用户在一台电脑上并行打开 2 个以上本人合法授权的账号。<br />
    <strong>100% 账号隔离：零 OAuth 代理、零配额号池、零二进制修补、零自动轮换。</strong> 彩色徽章桌面快捷方式 · 后台 <code>0 MB</code> 内存。
  </p>

  <p>
    <a href="README.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <strong>简体中文</strong>
  </p>

  <p>
    <a href="https://github.com/keithligh/CoGravity/releases/tag/v0.1.9"><img src="https://img.shields.io/badge/Release-v0.1.9-10b981?style=flat-square" alt="Release v0.1.9" /></a>
    <a href="https://github.com/keithligh/CoGravity/releases/latest"><img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-6366f1?style=flat-square" alt="Platform Windows 10/11 x64" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT%20%C2%B7%20100%25%20Free-3b82f6?style=flat-square" alt="License MIT 100% Free" /></a>
    <img src="https://img.shields.io/badge/Idle%20Overhead-0%20MB%20RAM-0ea5e9?style=flat-square" alt="0 MB Idle RAM" />
    <img src="https://img.shields.io/badge/UI-English%20%C2%B7%20%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87%20%C2%B7%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-8b5cf6?style=flat-square" alt="Languages EN, Traditional Chinese, Simplified Chinese" />
  </p>

  <p>
    <a href="#download-for-windows"><strong>立即下载</strong></a> ·
    <a href="#visual-tour">界面导览</a> ·
    <a href="#why-cogravity">为什么选择 CoGravity</a> ·
    <a href="#quick-start">30 秒快速上手</a> ·
    <a href="#clean-architecture">纯净架构</a> ·
    <a href="#fair-use-disclaimer">合理使用与免责声明</a> ·
    <a href="#under-the-hood">底层技术细节</a> ·
    <a href="#faq">常见问题</a>
  </p>

  <p>
    <a href="https://github.com/keithligh/CoGravity"><img src="https://img.shields.io/github/stars/keithligh/CoGravity?style=for-the-badge&logo=github&logoColor=fbbf24&label=%E2%98%85%20%E5%9C%A8%20GitHub%20%E4%B8%BA%20CoGravity%20%E7%82%B9%20Star&color=d97706&labelColor=18181b" alt="在 GitHub 为 CoGravity 点 Star" /></a>
    <br />
    <strong>100% 免费开源。</strong> 如果 CoGravity 在你的多个并行 Antigravity 2.0 工作区中为你省下大量时间，欢迎点击右上角 <a href="https://github.com/keithligh/CoGravity"><strong>★ Star</strong></a>，让更多 Vibe Coders 发现它。
  </p>

  <br />

  <img src="docs/assets/dashboard-spaces.png" alt="CoGravity 主界面显示主程序 Antigravity 2.0 以及四个独立彩色徽章账号空间" width="900" />
</div>

---

<a id="why-cogravity"></a>
## 专为重度 Antigravity 2.0 Vibe Coders 打造

如果你每天都在 **Google Antigravity 2.0 的 Agent Mode** 中高强度并行开发，单个最高档付费套餐仍不够用而需要自行加购第二个全价付费订阅（或者需要将个人 Google 账号与获得授权的工作／客户 Google Workspace 账号清晰隔离），你一定希望在 **同一台 Windows 电脑** 上让各个账号与项目并行运行，而不必为了同时打开两个属于自己的账号在桌上摆放两台实体电脑，或折腾多台远程桌面（Remote Desktop）虚拟机。

在 AI Agent 开发时代，CLI 是留给 Agent 用的，人类值得拥有清爽直观的原生 Windows 图形界面（GUI）：你不应该为了切账号而打断开发心流、折腾复杂的命令行参数、运行来路不明的本地 API 代理，或冒着覆盖主程序 Antigravity 2.0 配置的风险。

> [!IMPORTANT]
> **100% 账号隔离，绝无账号号池（订阅省钱金额 = `$0`）：** CoGravity **不做**账号号池、配额合并、凭证轮换或 API 代理。本项目做的恰恰相反：**严格的账号隔离（Account Isolation）**。账号隔离在订阅费用上为你省下的钱是 **`$0`**，因为每个空间都需要各自独立且合法授权的全价账号，纯粹解决“一张桌子上放一台电脑还是两台电脑”的工作区问题，与省钱或绕过限额毫无关系。每个空间只是启动一个独立且未修改的官方 `Antigravity.exe` 窗口，绑定单个独立的 Google 账号与独立项目，就像各自独立的 Chrome 浏览器配置文件一样。

**CoGravity 在底层自动处理所有 Windows 系统细节，不打扰你的开发节奏：**

| | 开箱即用的核心体验 |
| :--- | :--- |
| **一键创建并行空间** | 3 秒钟即可为每个 Google 账号创建专属**空间**。每个空间各自拥有独立的 Google 登录、聊天记录和 Antigravity 2.0 项目侧边栏，同时让你的**主程序 Antigravity 2.0** 保持 100% 原封不动。 |
| **彩色徽章快捷方式（后台 `0 MB` 内存）** | 每个空间通过原生 Win32 COM（零 `powershell.exe` 子进程）在你的桌面（完整兼容 OneDrive 备份桌面）和开始菜单 (`Win + S`) 创建带有专属色标的 `Antigravity (<Name>).lnk` 图标。双击即可直接打开对应账号并立即退出启动器，无需任何后台常驻托盘进程。 |
| **安心透明与重复配额提醒** | CoGravity 会在顶部以只读方式显示未被改动的**主程序 Antigravity 2.0** 账号，自动检测每个空间登录的 Google 邮箱，若两个空间误登同一账号会立即提醒，并提供一键**切换账号**而不必删除空间。 |
| **安全共享技能、插件与预设配置** | 勾选一个选项即可通过防误删 NTFS 目录联接安全复用主程序已安装的 Antigravity 2.0 技能、插件、Sidecar 和 `node_modules`，并以清洗后的白名单复制权限与模型预设（`Turbo`、沙盒开关、偏好模型，自动剥离远程控制与账单字段），同时保持登录和对话 100% 隔离。 |
| **真正零残留便携模式（Portable Mode）** | 将 `CoGravity-Portable\` 解压到任意 NTFS 磁盘（本地硬盘、第二块 SSD 或 NTFS 格式 U 盘）即可直接运行 `CoGravity.exe`。配置文件 (`spaces.json`)、独立 `Spaces\` 目录与 WebView2 缓存全部留在该文件夹内，即使日后移动或重命名文件夹也会自动重新锚定 `Spaces\` 路径。 |
| **即时 `EN · 繁 · 简` 界面切换** | 默认使用**英文**界面，一键切换为**繁体中文**或**简体中文**，并自动记住你的语言偏好。 |

---

<a id="visual-tour"></a>
## 界面导览

界面清爽直白、一目了然：没有隐藏配置文件，也无需记忆终端命令。

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/assets/onboarding-welcome.png" alt="CoGravity 三步欢迎指南新手引导界面" />
      <p align="center"><strong>清晰的三步新手引导</strong><br />直观的首次使用指南，日后随时可通过 <strong>快速指南</strong> 或 <strong>帮助</strong> 内的 <strong>显示欢迎指南</strong> 重新打开。</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/assets/create-space-modal.png" alt="CoGravity 创建新空间弹窗，提供 6 款柔和暗色窗口色调与安全共享开关" />
      <p align="center"><strong>3 秒创建与 6 款柔和窗口色调</strong><br />自定义名称和柔和暗色 Hub 背景色调（<code>星云靛蓝</code> 到 <code>纯粹曜黑</code>），并排打开多个窗口也能一眼区分。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/assets/how-it-works-modal.png" alt="CoGravity 设置弹窗显示便携运行模式、Antigravity.exe 路径以及空间目录的打开文件夹与复制路径按钮" />
      <p align="center"><strong>100% 透明的运行环境信息</strong><br />随时打开 <strong>设置</strong> 查看或更改当前模式（<code>便携版</code> 或 <code>安装版</code>）、检测到的 <code>Antigravity.exe</code> 路径和 <code>空间目录</code>（附带一键 <strong>打开文件夹</strong> 与 <strong>复制路径</strong>），或点击 <strong>帮助</strong> 查看通俗的工作原理说明。</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/assets/multilingual-cjk.png" alt="CoGravity 四空间中文主界面与 EN、繁、简 语言切换栏" />
      <p align="center"><strong>原生 <code>EN · 繁 · 简</code> 语言切换</strong><br />默认英文界面，一键切换繁体中文或简体中文，匹配区域优化的 Windows 中文字体排版。</p>
    </td>
  </tr>
</table>

---

<a id="download-for-windows"></a>
## Windows 版本下载

前往 [**GitHub Releases**](https://github.com/keithligh/CoGravity/releases/latest) 获取最新版 Windows x64 构建包：完全免费，由 GitHub Actions 公开自动构建，每个版本均附带 SHA-256 校验和。

| 版本类型 | 适用场景 | 数据存放位置 |
| :--- | :--- | :--- |
| **[`CoGravity_<version>_x64-portable.zip`](https://github.com/keithligh/CoGravity/releases/latest)** | **免安装便携文件夹：** 将 `CoGravity-Portable\` 解压至任意路径（如 `D:\Tools\CoGravity-Portable\`）直接运行 `CoGravity.exe`，随时可移动或备份。 | 100% 保存在 `CoGravity-Portable\` 内（`spaces.json`、`Spaces\`、`WebView2\`），对系统 `%LOCALAPPDATA%` 零侵入 |
| **[`CoGravity_<version>_x64-setup.exe`](https://github.com/keithligh/CoGravity/releases/latest)** | **标准 Windows 安装程序（大多数用户推荐）：** 完整集成开始菜单与干净卸载支持。 | `%APPDATA%\CoGravity\spaces.json` 与 `%USERPROFILE%\.cogravity\spaces\` |
| **[`CoGravity_<version>_x64_en-US.msi`](https://github.com/keithligh/CoGravity/releases/latest)** | **Windows MSI 安装包：** 适合偏好标准 `.msi` 安装包或受管电脑环境。 | `%APPDATA%\CoGravity\spaces.json` 与 `%USERPROFILE%\.cogravity\spaces\` |

正在下载 CoGravity 吗？欢迎趁安装包下载时点击[本页右上角的 **★ Star**](https://github.com/keithligh/CoGravity)，让更多 Antigravity 2.0 Vibe Coders 发现这款干净透明、零代理的账号隔离启动器。

> [!NOTE]
> **首次启动 Windows SmartScreen 提示：** CoGravity 是 100% 免费的 MIT 开源软件，未购买付费商业 EV 代码签名证书。首次运行时，Windows Defender SmartScreen 可能会提示 *“Windows 已保护你的电脑”*。点击 **更多信息** -> **仍要运行** 即可启动；你也可以在 GitHub Release 页面核对 SHA-256 校验和，或按照下方指南直接从源码本地编译。

---

<a id="quick-start"></a>
## 30 秒快速上手

1. **打开 CoGravity 并同意条款：** 从开始菜单或 `CoGravity-Portable\CoGravity.exe` 启动 CoGravity，阅读并同意一次性的内置 **使用条款、合理使用政策与免责声明**（支持 `EN · 繁 · 简` 阅读，日后随时可从 **设置** 或底部页脚重新查看）。
   - 顶部会以只读方式展示未被改动的 **主程序 Antigravity 2.0** 账号，让你随时清楚主安装正在使用哪个 Google 账号。
2. **创建空间：** 点击 **创建第一个空间**（或右上角 **新建空间**），起一个名字（例如 `SaaS Studio` 或 `Account 2`），挑选柔和的窗口色调，并保持勾选 **添加彩色徽章快捷方式到桌面与开始菜单** 与 **共享我已安装的技能、插件与预设配置**。
3. **创建、启动并登录一次：** 点击 **创建并启动**（或先选 **仅创建**，稍后再点击卡片上的 **启动 Antigravity**）。在新打开的 Antigravity 2.0 窗口中正常登录你的第二个 Google 账号，并打开对应项目。
4. **关闭 CoGravity 并正常开发：** 关闭 CoGravity 后，所有已打开的 Antigravity 2.0 窗口仍会保持运行。此后只需双击彩色徽章 **`Antigravity (<Name>)`** 桌面快捷方式（或按 `Win + S` 搜索）即可直达启动，后台内存占用为 **`0 MB`**。需要重温引导时，随时点击账号空间上方的 **快速指南**（或 **帮助** 内的 **显示欢迎指南**）即可。

> [!TIP]
> **不小心在两个空间登录了同一个 Google 账号？** CoGravity 会自动检测主程序与各空间之间的重复账号，并弹出提醒横幅和一键 **切换账号**，仅清除该空间的登录会话，你的项目、聊天记录、窗口色调和桌面快捷方式均完好保留。

---

<a id="clean-architecture"></a>
## 安心透明的纯净架构 · 永久免费

CoGravity 从第一天起就坚持**克制、干净、透明、值得信赖**的工程理念，就像 Google Antigravity 2.0 专属的 Chrome 多配置文件管理器，绝不做代理转发或凭证劫持。

| 设计原则 | CoGravity（纯净配置启动器） | 常见的代理／多路复用工具 |
| :--- | :--- | :--- |
| **Antigravity 主程序** | 启动 Google **未修改的官方 `Antigravity.exe`**，通过独立 `--user-data-dir` 与隔离的 `USERPROFILE` / `HOME` 环境变量分离配置（详见[风险披露](#risk-disclosure)与[底层技术细节](#under-the-hood)） | 经常注入 DLL、修改二进制文件或套壳非官方客户端 |
| **Google 登录与鉴权** | 每个空间均在各自窗口内走 **官方 Google 浏览器 OAuth 流程**；CoGravity 从不接触密码，也不内置 OAuth 客户端 | 拦截、抓取或跨账号汇聚 OAuth 令牌 |
| **API 流量与配额** | **零代理、零中间人拦截、零配额伪造。** 每个空间直接使用各自合法授权的独立 Google 账号与订阅套餐 | 通过本地代理转发 API 请求以轮换或绕过限额 |
| **网络与遥测** | **零后端／API 调用、`0` 数据分析、`0` 追踪 SDK。** 采用 Windows 原生字体 100% 离线运行（无论桌面交互界面还是无界面 `--launch` 快捷方式均为 `0` 外部字体或 CDN 请求） | 经常上报遥测或连接外部服务器 |
| **开源许可与费用** | **100% 免费开源（[MIT 许可证暨原创作者归属声明](LICENSE)）：** 个人与商业用途皆免费、零付费墙、零授权码；使用本源代码须保留对 **Keith Li**（[LinkedIn](https://www.linkedin.com/in/keithlihk/) · [keithli.com](https://keithli.com)）的原创作者归属 | 付费订阅、闭源分发或收费解锁功能 |

完整的隐私与凭据隔离细节请参阅 [**SECURITY.md**](SECURITY.md)，使用前也请务必仔细阅读下方的 [**合理使用政策、风险披露与法律免责声明**](#fair-use-disclaimer)。

---

<a id="fair-use-disclaimer"></a>
## 合理使用政策、风险披露与法律免责声明

> *(翻译说明：本节中文翻译仅供阅读参考；如与英文原文有任何歧义，一切以英文版 [**README.md**](README.md) 与 [**TERMS_AND_DISCLAIMER.txt**](TERMS_AND_DISCLAIMER.txt) 为准。)*

### 1. 合理使用范围（仅限合法授权的个人账号）

CoGravity 仅作为本地 Windows 配置与快捷方式管理工具，专为**单一自然人合法授权的多账号并行工作流**而提供，例如在独立项目上并行使用你个人合法付费的多个 Google AI / Antigravity 订阅套餐，或在同一台 Windows 电脑上将个人 Google 账号与获得授权的工作／客户 Google Workspace 账号清晰隔离。

你必须对所登录的每一个 Google 账号持有有效且合法的使用授权，并完整遵守 [Google 服务条款](https://policies.google.com/terms)、[Google Antigravity 附加服务条款](https://antigravity.google/terms)（包括第 6 条）、所有适用的第三方模型提供商条款，以及任何适用的雇主或 Google Workspace 管理员政策。

### 2. 严格禁止滥用行为（零容忍）

> [!CAUTION]
> **严格禁止滥用：** CoGravity 的作者与维护者**严格禁止**任何使用本软件滥用、规避、干扰或违反 Google 服务条款、第三方模型条款或适用法律法规的行为。CoGravity **并非**为以下用途而构建，且**绝不得**用于任何下列禁止活动：
>
> - **刷取免费、试用或促销配额（"Sybil 滥用"）：** 创建、轮换或操作批量、虚假或一次性免费账号，以规避速率限制、使用配额或付费订阅分层。
> - **账号共享、号池（Pooling）或转售：** 将个人账号权益或席位跨多人共享、合并池化、转授权或转售，或搭建共享／商业代理服务（`antigravity.google/terms` 第 6(c) 条明令禁止）。
> - **未经授权访问或规避封禁：** 访问你未拥有或未获明确许可的账号、规避既有的封禁或访问限制，或绕过雇主／Workspace 安全策略。
> - **干扰服务或违法自动化：** 任何损害、中断、抓取或滥用 Google 基础设施，或违反适用法律的手动／自动化活动。

<a id="risk-disclosure"></a>
### 3. 技术与账号风险披露（风险自担）

- **非官方 Windows 隔离机制：** 尽管 CoGravity 启动未修改的官方 `Antigravity.exe` 可执行文件，不改动二进制文件也不代理网络流量，但其避免 Windows 凭据管理器冲突的隔离方案（`--user-data-dir`、`USERPROFILE` / `HOME` 隔离、`SSH_CONNECTION` 与本地 `-keyring-unavailable` 缓存标记）依赖 Antigravity 内部的环境与文件回退存储行为，而非 Google 官方支持或背书的多账号桌面功能。未来的 Antigravity 更新可能随时变更、限制或使该行为失效，恕不另行通知。
- **本地凭据与便携存储安全风险：** 为防止多个并行空间覆盖你的主 Windows 凭据管理器条目，次要空间依赖 Antigravity 保存在 `<space>\home\.gemini\` 内的本地文件型令牌存储（包含可自动刷新的 OAuth 会话文件），由 Windows 操作系统和文件系统权限保护，而非 Windows 凭据管理器。你须独自负责保护电脑安全、避免在公共或不信任主机上使用、切勿将 `Spaces\` 同步至公开或共享云盘，并在通过 U 盘运行便携模式时启用磁盘加密（例如 BitLocker）。
- **条款执法的唯一裁量权归属 Google：** 在同一台机器或同一个公网 IP 下并行运行多个会话对 Google 均可见。Google LLC 保留解释与执行其服务条款、施加限流、发起验证挑战，或暂停／终止 Antigravity 或账号访问的唯一决定权。**使用 CoGravity 并不享有针对 Google 服务条款或反滥用执法的任何豁免。**
- **本地工作区与数据备份责任：** 使用任何第三方启动器或配置管理工具时，你始终须独自负责维护代码仓库、本地工作区与配置文件的备份。

### 4. 无担保免责声明、责任限制与用户独立责任

- **按“现状 (AS IS)”提供，无任何担保：** 依据 [MIT 许可证](LICENSE)，CoGravity 严格按 **“现状 (AS IS)”与“可用现状 (AS AVAILABLE)”提供，不附带任何明示或默示担保**，包括但不限于适销性、特定用途适用性、不侵权、准确性或与 Google Antigravity 持续兼容性的担保。
- **对他人使用本软件的方式不承担任何责任：** **CoGravity 的作者、维护者与贡献者不对任何用户或第三方选择如何使用或滥用本软件承担任何责任或义务。** 在适用法律允许的最大范围内，无论基于合同、侵权、过失、严格责任或其他任何法律理论，作者、维护者与贡献者在任何情况下均不对因 CoGravity 或使用／无法使用本软件而引发的任何索赔、损失，或直接、间接、附带、特殊、惩罚性或后果性损害负责（包括但不限于 **Antigravity 访问受限、账号标记、停用、封禁、配额或订阅损失、凭据泄露、数据丢失或业务中断**）。
- **用户独立责任与免责赔偿：** 下载、编译、安装或运行 CoGravity，即表示你确认**完全自行承担全部风险**，你独自对自己的账号、行为以及遵守所有第三方条款与适用法律负责；并且在适用法律允许的最大范围内，你同意就因你滥用本软件或违反第三方条款／法律所产生的任何索赔、责任或损害，使作者、维护者与贡献者免受损害并承担赔偿责任。
- **不支持滥用与随时终止权利：** 维护者不为任何滥用或违反条款的用法提供技术支持，并保留随时修改、暂停、停止维护 CoGravity 或移除发行版本的权利，恕不另行通知。
- **许可范围边界：** [MIT 许可证](LICENSE) 仅规范 CoGravity 自身源代码的著作权许可，不授予 Google 或任何第三方服务条款下的任何权利、许可、背书或豁免。

### 5. 非关联声明、商标与非法律建议声明

CoGravity 是独立的社区开源工具，**与 Google LLC 或 Alphabet Inc. 毫无关联、合作、授权、赞助或背书关系**。“Google”和“Google Antigravity”是 Google LLC 的商标或注册商标，在此仅作兼容性说明之用。*本 README 或本仓库中的任何内容均不构成法律建议。*

---

<a id="under-the-hood"></a>
## 底层技术细节全自动处理

所有棘手的 Windows 与 Antigravity 2.0 边界细节均由纯 Rust（[`crates/cogravity-core`](crates/cogravity-core)）妥善解决，并公开记录在 [**docs/SYSTEM_KNOWLEDGE.md**](docs/SYSTEM_KNOWLEDGE.md) 中：

```mermaid
flowchart LR
    Primary["主程序 Antigravity 2.0 (账号 1 · 项目 A，原封不动)"]
    Shared["主机技能、插件与 Sidecar (可选防误删 NTFS 目录联接)"]
    Space2["CoGravity 空间 2 (账号 2 · 项目 B，独立配置与凭据隔离)"]
    Space3["CoGravity 空间 3 (账号 3 · 项目 C，独立配置与凭据隔离)"]
    Shortcut2["彩色徽章桌面快捷方式 (后台 0 MB 内存)"]
    Shortcut3["彩色徽章桌面快捷方式 (后台 0 MB 内存)"]

    Primary -. 只读账号邮箱核对 .- Space2
    Shared --> Space2
    Shared --> Space3
    Shortcut2 --> Space2
    Shortcut3 --> Space3
```

### 每一项技术细节都已为你周全考虑

| Windows / Antigravity 2.0 系统细节 | CoGravity 如何自动处理 |
| :--- | :--- |
| **Windows 凭据管理器冲突 (`gemini:antigravity`)** | 隔离 `USERPROFILE` / `HOME` 并设置 `SSH_CONNECTION`，在启动时刷新 `-keyring-unavailable` 缓存标记（`jetski-standalone-keyring-unavailable`、`antigravity-keyring-unavailable`、`jetski-cli-keyring-unavailable`），令 `compositeTokenStorage` 将 OAuth 令牌私密保存在各自空间目录中，同时绝不设置 `WSL_INTEROP=1`，确保原生 Windows 工具不会误判为 WSL。 |
| **Agent 终端开发工具 (`npm`、`git`、`cargo`、浏览器)** | 完整保留真实的 Windows `APPDATA`、`LOCALAPPDATA` 和 `PATH`，让 Antigravity 2.0 Agent 终端中的各类 CLI 工具、SDK 缓存和浏览器与主程序体验完全一致。 |
| **原生 Win32 COM 快捷方式与 OneDrive 桌面支持** | 通过 `SHGetKnownFolderPath`（`directories::UserDirs`）解析真实 Windows 已知文件夹（`FOLDERID_Desktop`、`Documents`、`Downloads`），规范化快捷方式名称中的 Unicode 空白字符，并以原生 Win32 COM（`IShellLinkW` + `IPersistFile`）写入 `.lnk` 文件，全程零 `powershell.exe` 子进程，在 OneDrive 备份桌面及企业 PowerShell 受限语言模式／AppLocker 环境下依然可靠。 |
| **Windows 资源管理器 `IconCache.db` 图标缓存** | 使用纯 Rust（零外部图像依赖）将抗锯齿空间彩色徽章直接合成到 `resources\app.asar.unpacked\icon.ico` 的 32-bpp BGRA DIB 帧上，并以原子方式写入 `<space>\space-<theme>.ico` 后再清理旧图标，切换色调后资源管理器立即刷新图标徽章。 |
| **安全共享技能、插件、Sidecar 与权限预设** | 通过防误删 NTFS 目录联接挂载 `.gemini/antigravity/skills`、`.gemini/config/{plugins,skills,sidecars,node_modules}`、`.gemini/skills` 与 `.agents/skills`，按白名单清洗复制 `.gemini/config/config.json`（`permissionPreset`、`enableTerminalSandbox`、`autoExecutionPolicy`、模型偏好；显式剔除 `remoteControlEnabled`、`remoteControlHostname`、`globalPermissionGrants`、`useAiCredits` 及各空间专属 `mcp` 变量），并在保持主程序严格只读的前提下，跨主程序与共享空间自动汇聚并补齐市场插件与技能 `installedFrom` 记录（共享目标目录不可读时自动 Fail-Closed、卸载或关闭共享时自动清理残留共享记录，同时保留内置插件开关和空间本地安装项）。 |
| **防误删 NTFS 目录联接解除机制** | 删除空间时会先显式解除所有受管 NTFS 目录联接（`Desktop`、`Documents`、`Downloads` 及共享技能／插件目录），*随后*再删除空间文件夹，宿主真实文件绝不会被误删。 |
| **干净退出与官方更新后自动自愈** | 次要空间默认写入 `runInBackground: "false"`，关闭窗口即可干净退出对应的 `language_server.exe` 并抑制冲突的后台自动更新重启；每次启动还会校验 `Antigravity.exe` 版本指纹，在 Google 更新 Antigravity 2.0 后自动清理过期崩溃锁文件与临时缓存。 |
| **低开销账号与令牌过期检测** | 严格只读解析 `app_storage.json`、`google_accounts.json` 与 Go `StoredToken` JSON（`id_token_email` 结合 `refresh_token` 状态判定），通过有上限的 `(len, mtime)` 元数据缓存（含无刷新令牌 JWT 过期 TTL）以及窗口隐藏／最小化时自动暂停的界面轮询降低稳态系统开销。 |
| **跨进程锁定与防损坏原子写入** | 通过独占式 Win32 OS 文件锁（`spaces.json.lock` 上的 `LockFileEx`）序列化界面操作与无界面 `--launch` 快捷方式对 `spaces.json` 的并发修改，并采用同目录 `.tmp` + `sync_data()` + 原子替换写入 `spaces.json`、`config.json`、`app_storage.json`、`GEMINI.md` 与 `space-<theme>.ico`，突发断电或崩溃也不会损坏状态。 |
| **真正零残留、可随意移动的便携模式** | 当 `CoGravity.exe` 同目录存在 `portable.flag` 时，移动或重命名文件夹后会自动重新锚定 `Spaces\`，并通过 Tauri v2 单窗口 API `WebviewWindowBuilder::data_directory(<portable>\WebView2)` 隔离浏览器配置，完全不触碰 `%LOCALAPPDATA%\dev.cogravity.app`，也不会向启动的 `Antigravity.exe` 子进程泄漏进程级 `WEBVIEW2_USER_DATA_FOLDER`。 |

### 空间的实际磁盘目录结构

每个空间透明存放在 `%USERPROFILE%\.cogravity\spaces\<space-id>\`（便携模式下位于 `<portable-folder>\Spaces\<space-id>\`）：

```text
<spaces-root>\<space-id>\
├── user-data\            # 通过 --user-data-dir=... 传入（独立 Electron 存储与 app_storage.json）
├── home\                 # 分配为 USERPROFILE / HOME（独立 .gemini OAuth 令牌、对话与安全联接）
└── space-<theme>.ico     # 纯 Rust 合成的多分辨率彩色徽章 Windows 快捷方式图标
```

---

<a id="faq"></a>
## 常见问题

- **CoGravity 会改动我原来的主程序 Antigravity 2.0 账号、聊天记录或项目吗？**  
  绝不会。主程序 Antigravity 2.0 对 CoGravity 完全只读（仅用于展示主账号邮箱以防重复配额，以及按你的勾选建立安全的技能／插件共享联接）。
- **我可以同时打开 2、3 或 4 个 Antigravity 2.0 窗口吗？**  
  可以。每个空间都以独立分离的 `Antigravity.exe` 进程树运行，各自拥有独立的 `--user-data-dir`、隔离的 `.gemini` 令牌存储和柔和的窗口色调。
- **CoGravity 的 Chrome 式本地配置文件隔离，与 OAuth 代理、运行时修补工具或自动切号器有什么区别？**  
  [Google Antigravity 附加服务条款](https://antigravity.google/terms)第 6 条与[官方常见问题](https://antigravity.google/docs/faq)所涉及的第三方工具，通常会提取或复用 Antigravity OAuth 凭据供外部客户端（如 `OpenClaw`、`OpenCode`）调用、将 Antigravity 暴露为 `localhost` 模型代理、修改 `app.asar` 或官方二进制文件、将无界面 `agy -p` 封装进其他代理工具，或监控限额自动轮换与池化账号。CoGravity **完全不做**上述任何操作：它纯粹是本地 Windows 配置目录与 `.lnk` 快捷方式管理工具（其无界面 `--launch` 桌面快捷方式在拉起 `Antigravity.exe` 后立即退出，后台 `0 MB` 内存且无常驻进程），通过独立 `--user-data-dir`、分离的 `USERPROFILE` / `HOME` 目录以及本地 Windows 凭据管理器防冲突隔离（`SSH_CONNECTION` / `SSH_CLIENT` 环境变量配合 `<space>\home\.gemini\` 内的 `-keyring-unavailable` 缓存标记，防止次要空间覆盖主程序凭据条目）来启动 Google **未修改的官方 `Antigravity.exe`**。每个窗口均由你本人在窗口内通过 Google 官方浏览器 OAuth 手动登录并手动使用；CoGravity 仅在内存中只读解析本地账号元数据以展示邮箱，并在两个空间误登同一 Google 账号时主动发出提醒。CoGravity 是独立开源工具（与 Google LLC 无关亦未获背书），Google 对服务条款的解释与执行保留唯一裁量权；详见 [**合理使用政策、风险披露与法律免责声明**](#fair-use-disclaimer)。
- **我需要在每个 Antigravity 2.0 窗口里重复安装市场插件吗？为什么重复点 Install 会提示 `Another plugin is already installed in the folder "<name>"`？**  
  对于已启用**共享我已安装的技能、插件与预设配置**且实际通过 NTFS 目录联接共享 `.gemini\config\plugins` 的空间而言不需要（若关闭共享，或该空间保留了已有的本地 `plugins` 目录，主程序安装的插件文件则不会出现在该空间，仍保持各自独立）：每个共享市场插件只需**在主程序 Antigravity 2.0 中安装一次**即可，不要在多个窗口重复点击 Install。因为 CoGravity 通过 NTFS 目录联接共享 `.gemini\config\plugins`（以及 `.gemini\config\skills`），安装一次后插件文件会立即在主程序与所有共享空间生效，而插件的 OAuth 登录状态（`plugin_data` 和 MCP 令牌）仍按空间独立隔离（在需要使用的窗口里打开 **Skills & Customizations -> Installed -> Plugins** 登录即可）。Antigravity 2.0 会把插件文件解压到共享的 `plugins\<name>` 目录，并仅在执行安装的那一个窗口的 `config.json` 中记录市场来源凭证（`installedFrom`）；CoGravity 会在启动空间时自动跨主程序与共享空间汇聚并补齐 `installedFrom` 记录，同时保持主程序严格只读，因此优先在主程序安装一次可以让各窗口的市场 `Installed` 状态、`<plugin-card>` 登录提示和自动更新保持一致（如果之前先在某个空间安装了插件，主程序仍会在 **Installed -> Plugins** 自动加载启用，也可以在该空间卸载一次后改由主程序安装）。
- **Git、GitHub CLI (`gh`) 和 CodeRabbit CLI 会跨空间共享吗？为什么在 Windows Antigravity 2.0 里 `gh auth status`（`The token in keyring is invalid`）或 WebSocket CLI（`403 WebSocket upgrades are not allowed`）可能会失败？**  
  会的，`git`、`gh` 以及 `%LOCALAPPDATA%` 下的 CLI（例如 `coderabbit.exe`）默认跨所有空间共享（`GIT_CONFIG_GLOBAL`、`%APPDATA%\GitHub CLI`、`%LOCALAPPDATA%` 与 Windows 凭据管理器均保持不变，CoGravity 仅隔离 Google Antigravity OAuth），因此 `git push` 和 `git pull` 开箱即用。在 Windows 版 Antigravity 2.0（`v2.38.0+`）中，只要开启 **Terminal Sandbox**，或者即便在 **Turbo** 模式下启用了 `auth.json` 未声明 `"clis"` 列表的插件（特别是 **Scientific Literature** / `scientific-literature`，即使未连接任何 API 密钥也会触发；而 `gmail`、`gdrive`、`gdocs`、`gslides` 等 Google Workspace 插件声明了 `"clis"`，不会触发），Antigravity 都会向 Agent 终端注入本地 Layer-7 代理（`127.0.0.1:<port>`、`CN=antigravity CA`）。该代理会导致 Go 编译的 `gh.exe` 因忽略 `SSL_CERT_FILE` 发生 TLS `x509` 错误并被误报为 `"The token in keyring is invalid"`、Windows Schannel `curl.exe` 以 `exit 60` 失败，且拦截 WebSocket 升级（`403`，导致 `coderabbit.exe v0.9.1+` 报错 `con_err: webSocket connection failed`）。在 **Turbo** 模式下，只需在 **Skills & Customizations -> Installed -> Plugins** 中停用 **Scientific Literature** 以及所有其他 `auth.json` 未声明 `"clis"` 的已启用插件，即可免重启立即移除 `HTTPS_PROXY`，让 `gh.exe`、`curl.exe` 和 `coderabbit.exe` 全部直接连接（已有空间也请同步停用；新建空间会自动继承主程序的插件停用状态）。如果你需要继续开启 Terminal Sandbox 或此类插件，请在宿主机 PowerShell 窗口（非隔离空间终端）将可选的 [**`extras/windows-github-bridge`**](extras/windows-github-bridge) 插件复制一次到 `%USERPROFILE%\.gemini\config\plugins\windows-github-bridge\`（会通过 `plugins` NTFS 目录联接自动同步到已联接共享的空间；对于关闭共享或保留本地独立 `plugins` 目录的独立空间，请单独复制到该空间），Agent 就会通过内存中的 `gh auth token` 配合 PowerShell `Invoke-RestMethod` 调用 `https://api.github.com`，不再误弹重新登录提示。
- **Google 更新 Antigravity 2.0 后会发生什么？**  
  只有 **主程序 Antigravity 2.0** 会自动检查更新并提示 **Restart to Update**（CoGravity 会在次要空间写入 `autoCheckForUpdates: "false"`，防止多个窗口同时下载到 `%LOCALAPPDATA%\antigravity-updater\` 产生冲突；如果你先在次要空间内手动点击检查或更新提示，第一次点击只会检查／确认更新包，不会关闭任何窗口）。由于主程序与所有空间共用同一个 `%LOCALAPPDATA%\Programs\Antigravity\Antigravity.exe` 安装目录，在主程序点击 **Restart to Update** 时**最初只会关闭主程序本身**，其他打开的空间窗口仍会在屏幕上保持打开约 10 到 12 秒，随后 Google 的 NSIS 安装程序才会在后台通过 PowerShell `Stop-Process`（`TerminateProcess` 强制终止）直接强杀其余运行中的 `Antigravity.exe` 与 `language_server.exe` 以替换文件并重启主程序（各空间的 Google 登录、项目、聊天记录与 `Antigravity (<Name>).lnk` 快捷方式均完全不受影响）。**推荐做法：** 当主程序提示 **Restart to Update** 时，请先等待运行中的 Agent 任务完成并**手动关闭打开的空间窗口**，再在主程序中点击 **Restart to Update**，让每个空间正常保存退出，避免在十余秒后被安装程序后台强行终止（如果繁忙的 `language_server.exe` 尚未释放文件锁而短暂弹出 **重试 (Retry)** 窗口，请等待 2 到 3 秒后点击 **Retry**，切勿点击 **Abort**）。更新完成后从桌面快捷方式重新打开各空间时，CoGravity 会检测到新的 `Antigravity.exe` 文件／版本指纹，自动清理过期崩溃锁文件与临时缓存并刷新彩色徽章 `.ico`。
- **以后可以把 `CoGravity-Portable` 文件夹移动或复制到别的磁盘吗？**  
  可以。只要保留 `CoGravity.exe` 旁的 `portable.flag`，CoGravity 会自动将 `Spaces\` 重新定位到 `<portable-folder>\Spaces`，并继续将 `WebView2\` 保留在便携文件夹内。
- **删除一个空间时，我共享的技能、插件或 `Documents` 里的文件会被删吗？**  
  完全不会受影响。CoGravity 会先解除所有 NTFS 目录联接，再删除该空间目录。
- **CoGravity 能保证我的 Google 账号绝对不会被标记或限制吗？**  
  不能。架构上，CoGravity 启动 Google 未修改的官方 `Antigravity.exe`、使用官方 Google 浏览器 OAuth，且零代理、零凭证抓取、零配额号池，不会修改 Google 软件或拦截流量。但是，Google LLC 对其服务条款的解释和执行拥有唯一裁量权，CoGravity 不对合规性作任何法律保证，严格禁止任何滥用行为（例如刷取免费配额或多人共享个人账号），使用 CoGravity 的全部风险由你自行承担；详见 [**合理使用政策、风险披露与法律免责声明**](#fair-use-disclaimer)。

---

## 在 Windows 本地编译

环境要求：[Rust](https://rustup.rs/)（MSVC 工具链）和 [Node.js 26.15.1 LTS](https://nodejs.org/)（推荐版本，最低需 `22.18.0+`）。

```powershell
# 1. 运行完整工作区 Rust 单元测试（cogravity-core + cogravity-app）
cargo test --workspace

# 2. 验证整个工作区零 Clippy 与 Rustdoc 警告
cargo clippy --workspace --all-targets -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --no-deps --workspace

# 3. 安装前端依赖、运行跨端契约测试并构建 CoGravity.exe 与 Windows 安装包
Set-Location crates\cogravity-app
npm ci
npm test
npx tauri build
```

构建产物位于：
- `target\release\CoGravity.exe`
- `target\release\bundle\nsis\`（Windows `.exe` 安装程序）
- `target\release\bundle\msi\`（Windows `.msi` 安装包）

---

## 支持 CoGravity

<div align="center">
  <p>
    <a href="https://github.com/keithligh/CoGravity"><img src="https://img.shields.io/github/stars/keithligh/CoGravity?style=for-the-badge&logo=github&logoColor=fbbf24&label=%E2%98%85%20%E5%9C%A8%20GitHub%20%E4%B8%BA%20CoGravity%20%E7%82%B9%20Star&color=d97706&labelColor=18181b" alt="在 GitHub 为 CoGravity 点 Star" /></a>
  </p>
  <p>
    <strong>CoGravity 100% 免费且完全开源，零付费墙、零遥测追踪。</strong><br />
    如果它能帮助你在多个并行的 Antigravity 2.0 工作区之间顺畅保持心流，欢迎在 GitHub 点击 <a href="https://github.com/keithligh/CoGravity"><strong>★ Star</strong></a> 并分享给身边的 Vibe Coders。
  </p>
</div>

---

## 项目文档

- [**English README (Primary)**](README.md) · [**繁體中文說明 (README.zh-TW.md)**](README.zh-TW.md)：英文主文档与繁体中文翻译
- [**Windows GitHub CLI Bridge 插件 (extras/windows-github-bridge)**](extras/windows-github-bridge)：可选 Antigravity 2.0 插件，避免 Windows 代理导致 `gh auth status` 误报 `"The token in keyring is invalid"`
- [**TERMS_AND_DISCLAIMER.txt**](TERMS_AND_DISCLAIMER.txt)：具有权威效力的英文纯文本使用条款、合理使用政策、风险披露、免责声明与 MIT 许可（随安装程序与便携 ZIP 一同打包）
- [**SECURITY.md**](SECURITY.md)：隐私模型、凭据隔离保障与安全漏洞报告方式
- [**CONTRIBUTING.md**](CONTRIBUTING.md)：产品理念、工作区架构与贡献检查清单
- [**CHANGELOG.md**](CHANGELOG.md)：完整版本历史与更新亮点
- [**docs/SYSTEM_KNOWLEDGE.md**](docs/SYSTEM_KNOWLEDGE.md)：编码在源码中的 Windows 与 Antigravity 2.0 平台实证规律
- [**LICENSE**](LICENSE)：附带原创作者归属要求的 MIT 许可证（原创作者：**Keith Li**，[LinkedIn](https://www.linkedin.com/in/keithlihk/) · [keithli.com](https://keithli.com)；使用本源代码须保留原创作者归属声明）

---

<p align="center">
  <em>由 <a href="https://www.linkedin.com/in/keithlihk/">Keith Li</a>（<a href="https://keithli.com">keithli.com</a>）原创打造。CoGravity 为独立开源工具，依据 <a href="LICENSE">附带原创作者归属要求的 MIT 许可证</a> 按“现状 (AS IS)”无担保提供（该许可仅规范 CoGravity 源代码，不授予第三方条款下的任何权利）。本项目与 Google LLC 毫无关联或背书关系；用户须自行承担全部风险并独自负责遵守 Google 服务条款。</em>
</p>
