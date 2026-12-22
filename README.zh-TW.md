<div align="center">
  <img src="docs/assets/logo.svg" width="76" height="76" alt="CoGravity Logo" />
  <h1>CoGravity</h1>
  <p>
    <strong>Google Antigravity 2.0 專用的本機 Windows 設定檔與桌面捷徑管理工具（啟動未修改官方主程式）。</strong><br />
    採用類似 Chrome 多設定檔的獨立資料夾隔離，讓同一位使用者可在單一電腦上並排開啟 2 個以上本人合法授權的帳號。<br />
    <strong>100% 帳號隔離：零 OAuth 代理、零額度共用池、零執行檔修補、零自動輪替。</strong> 彩色徽章桌面捷徑 · 背景 <code>0 MB</code> 記憶體。
  </p>

  <p>
    <a href="README.md">English</a> · <strong>繁體中文</strong> · <a href="README.zh-CN.md">简体中文</a>
  </p>

  <p>
    <a href="https://github.com/keithligh/CoGravity/releases/tag/v0.1.9"><img src="https://img.shields.io/badge/Release-v0.1.9-10b981?style=flat-square" alt="Release v0.1.9" /></a>
    <a href="https://github.com/keithligh/CoGravity/releases/latest"><img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-6366f1?style=flat-square" alt="Platform Windows 10/11 x64" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT%20%C2%B7%20100%25%20Free-3b82f6?style=flat-square" alt="License MIT 100% Free" /></a>
    <img src="https://img.shields.io/badge/Idle%20Overhead-0%20MB%20RAM-0ea5e9?style=flat-square" alt="0 MB Idle RAM" />
    <img src="https://img.shields.io/badge/UI-English%20%C2%B7%20%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87%20%C2%B7%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-8b5cf6?style=flat-square" alt="Languages EN, Traditional Chinese, Simplified Chinese" />
  </p>

  <p>
    <a href="#download-for-windows"><strong>立即下載</strong></a> ·
    <a href="#visual-tour">視覺導覽</a> ·
    <a href="#why-cogravity">為什麼選擇 CoGravity</a> ·
    <a href="#quick-start">30 秒快速上手</a> ·
    <a href="#clean-architecture">純淨架構</a> ·
    <a href="#fair-use-disclaimer">合理使用與免責聲明</a> ·
    <a href="#under-the-hood">底層技術細節</a> ·
    <a href="#faq">常見問題</a>
  </p>

  <p>
    <a href="https://github.com/keithligh/CoGravity"><img src="https://img.shields.io/github/stars/keithligh/CoGravity?style=for-the-badge&logo=github&logoColor=fbbf24&label=%E2%98%85%20%E5%9C%A8%20GitHub%20%E7%82%BA%20CoGravity%20%E6%8C%89%20Star&color=d97706&labelColor=18181b" alt="在 GitHub 為 CoGravity 按 Star" /></a>
    <br />
    <strong>100% 免費開源。</strong> 如果 CoGravity 在您的多個平行 Antigravity 2.0 工作區中為您省下大量時間，歡迎點擊右上角 <a href="https://github.com/keithligh/CoGravity"><strong>★ Star</strong></a>，讓更多 Vibe Coders 發現它。
  </p>

  <br />

  <img src="docs/assets/dashboard-spaces.png" alt="CoGravity 主畫面顯示主程式 Antigravity 2.0 與四個獨立彩色徽章帳號空間" width="900" />
</div>

---

<a id="why-cogravity"></a>
## 專為重度 Antigravity 2.0 Vibe Coders 打造

如果您每天都在 **Google Antigravity 2.0 的 Agent Mode** 中高強度平行開發，單一最高階付費方案仍不敷使用而需要自行加購第二個全額付費訂閱（或需要將個人 Google 帳號與經授權的工作／客戶 Google Workspace 帳號乾淨隔離），您一定希望在 **同一台 Windows 電腦** 上讓各個帳號與專案並排執行，而不必為了同時開啟兩個屬於自己的帳號在桌上擺放兩台實體電腦，或開多台遠端桌面（Remote Desktop）虛擬機。

在 AI Agent 開發時代，CLI 是留給 Agent 用的，人類值得擁有乾淨直覺的原生 Windows 圖形介面（GUI）：您不需要為了切換帳號而中斷開發心流、研究複雜的命令列參數、安裝來路不明的本機 API 代理，或冒著覆寫主程式 Antigravity 2.0 設定的風險。

> [!IMPORTANT]
> **100% 帳號隔離，絕無帳號共用池（訂閱省錢金額 = `$0`）：** CoGravity **不做**帳號池、額度合併、憑證輪替或 API 代理。本專案做的恰恰相反：**嚴格的帳號隔離（Account Isolation）**。帳號隔離在訂閱費用上為您省下的錢是 **`$0`**，因為每個空間都需要各自獨立且合法授權的全額帳號，純粹解決「一張書桌放一台電腦還是兩台電腦」的工作區問題，與省錢或繞過限額毫無關係。每個空間只是以獨立且未修改的官方 `Antigravity.exe` 視窗啟動，綁定單一獨立的 Google 帳號與獨立專案，就像各自獨立的 Chrome 瀏覽器設定檔一樣。

**CoGravity 在底層自動處理所有 Windows 系統細節，讓您專心開發：**

| | 開箱即用的核心體驗 |
| :--- | :--- |
| **一鍵建立平行空間** | 3 秒鐘即可為每個 Google 帳號建立專屬**空間**。每個空間各自擁有獨立的 Google 登入、對話紀錄與 Antigravity 2.0 專案側邊欄，同時讓您的**主程式 Antigravity 2.0** 維持 100% 原封不動。 |
| **彩色徽章捷徑（背景 `0 MB` 記憶體）** | 每個空間透過原生 Win32 COM（零 `powershell.exe` 子行程）在您的桌面（完整支援 OneDrive 備份桌面）與開始功能表 (`Win + S`) 建立專屬色標的 `Antigravity (<Name>).lnk` 圖示。雙擊即可直接開啟對應帳號並立即結束啟動器，完全不需要背景常駐程式。 |
| **安心透明與重複額度提醒** | CoGravity 會在頂部以唯讀方式顯示未被更動的**主程式 Antigravity 2.0** 帳號，自動偵測每個空間登入的 Google 電子郵件，若兩個空間誤登同一帳號會立即提醒，並提供一鍵**切換帳號**而不必刪除空間。 |
| **安全共用技能、外掛與預設設定** | 勾選單一選項即可透過防誤刪 NTFS 目錄連結安全共用主程式已安裝的 Antigravity 2.0 技能、外掛、Sidecar 與 `node_modules`，並以淨化後的白名單複製權限與模型預設（`Turbo`、沙盒開關、慣用模型，自動剝離遠端控制與帳單金鑰），同時維持登入與對話 100% 隔離。 |
| **真正零殘留可攜模式（Portable Mode）** | 將 `CoGravity-Portable\` 解壓縮至任何 NTFS 磁碟機（本機硬碟、第二顆 SSD 或 NTFS 格式隨身碟）即可直接執行 `CoGravity.exe`。設定檔 (`spaces.json`)、獨立 `Spaces\` 與 WebView2 快取全數留在該資料夾內，就算日後搬移或重新命名資料夾也會自動重新對齊 `Spaces\` 路徑。 |
| **即時 `EN · 繁 · 简` 介面切換** | 預設為**英文**介面，可一鍵切換為**繁體中文**與**簡體中文**，並自動記住您的語言偏好。 |

---

<a id="visual-tour"></a>
## 視覺導覽

介面簡潔直覺、一目了然：沒有隱藏設定檔，也不需要記憶終端機指令。

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/assets/onboarding-welcome.png" alt="CoGravity 三步驟歡迎指南新手導覽畫面" />
      <p align="center"><strong>清晰的三步驟引導</strong><br />清楚的初次使用導覽，日後隨時可透過 <strong>快速指南</strong> 或 <strong>說明</strong> 內的 <strong>顯示歡迎指南</strong> 重新開啟。</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/assets/create-space-modal.png" alt="CoGravity 建立新空間對話框，提供 6 款柔和暗色視窗色調與安全共用選項" />
      <p align="center"><strong>3 秒設定與 6 款柔和視窗色調</strong><br />自訂名稱與柔和暗色 Hub 背景色調（<code>星雲靛藍</code> 至 <code>純粹曜黑</code>），並排開啟多個視窗也能一眼分辨。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/assets/how-it-works-modal.png" alt="CoGravity 設定視窗顯示可攜模式、Antigravity.exe 路徑以及空間資料夾的開啟資料夾與複製路徑按鈕" />
      <p align="center"><strong>100% 透明的執行環境資訊</strong><br />隨時開啟 <strong>設定</strong> 檢視或變更目前模式（<code>可攜版</code> 或 <code>安裝版</code>）、偵測到的 <code>Antigravity.exe</code> 路徑與 <code>空間資料夾</code>（附帶一鍵 <strong>開啟資料夾</strong> 與 <strong>複製路徑</strong>），或點擊 <strong>說明</strong> 查看白話運作原理。</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/assets/multilingual-cjk.png" alt="CoGravity 四空間繁體中文主畫面與 EN、繁、简 語言切換列" />
      <p align="center"><strong>原生 <code>EN · 繁 · 简</code> 語言切換</strong><br />預設英文介面，一鍵切換繁體中文或簡體中文，搭配區域最佳化的 Windows 中文字型排版。</p>
    </td>
  </tr>
</table>

---

<a id="download-for-windows"></a>
## Windows 版本下載

前往 [**GitHub Releases**](https://github.com/keithligh/CoGravity/releases/latest) 取得最新版 Windows x64 執行檔：完全免費，由 GitHub Actions 公開自動編譯，每個版本皆提供 SHA-256 校驗碼。

| 版本類型 | 最適合的使用情境 | 資料儲存位置 |
| :--- | :--- | :--- |
| **[`CoGravity_<version>_x64-portable.zip`](https://github.com/keithligh/CoGravity/releases/latest)** | **免安裝可攜資料夾：** 將 `CoGravity-Portable\` 解壓至任意位置（例如 `D:\Tools\CoGravity-Portable\`）直接執行 `CoGravity.exe`，隨時可搬移或備份。 | 100% 位於 `CoGravity-Portable\` 內（`spaces.json`、`Spaces\`、`WebView2\`），完全不寫入系統 `%LOCALAPPDATA%` |
| **[`CoGravity_<version>_x64-setup.exe`](https://github.com/keithligh/CoGravity/releases/latest)** | **標準 Windows 安裝程式（多數使用者推薦）：** 完整整合開始功能表與乾淨移除支援。 | `%APPDATA%\CoGravity\spaces.json` 與 `%USERPROFILE%\.cogravity\spaces\` |
| **[`CoGravity_<version>_x64_en-US.msi`](https://github.com/keithligh/CoGravity/releases/latest)** | **Windows MSI 安裝套件：** 適合習慣標準 `.msi` 套件或企業環境部署。 | `%APPDATA%\CoGravity\spaces.json` 與 `%USERPROFILE%\.cogravity\spaces\` |

正在下載 CoGravity 嗎？歡迎趁安裝程式下載時點擊[本頁右上角的 **★ Star**](https://github.com/keithligh/CoGravity)，讓更多 Antigravity 2.0 Vibe Coders 發現這款乾淨透明、零代理的帳號隔離啟動器。

> [!NOTE]
> **首次執行 Windows SmartScreen 提示：** CoGravity 是 100% 免費的 MIT 開源軟體，未購買付費商業 EV 程式碼簽章憑證。首次執行時，Windows Defender SmartScreen 可能會顯示 *「Windows 已保護您的電腦」*。點擊 **其他資訊** -> **仍要執行** 即可啟動；您也可以在 GitHub Release 頁面核對 SHA-256 雜湊值，或依照下方步驟直接從原始碼本機編譯。

---

<a id="quick-start"></a>
## 30 秒快速上手

1. **開啟 CoGravity 並同意條款：** 從開始功能表或 `CoGravity-Portable\CoGravity.exe` 啟動 CoGravity，閱讀並同意一次性的內建 **使用條款、合理使用政策與免責聲明**（支援 `EN · 繁 · 简` 閱讀，日後隨時可從 **設定** 或底部頁尾重新檢視）。
   - 頂部會以唯讀方式顯示未被更動的 **主程式 Antigravity 2.0** 帳號，讓您一眼掌握主程式正在使用的 Google 帳號。
2. **建立空間：** 點擊 **建立第一個空間**（或右上角 **新增空間**），輸入名稱（例如 `SaaS Studio` 或 `Account 2`）、選擇喜歡的柔和視窗色調，並保持勾選 **加入彩色徽章捷徑至桌面與開始功能表** 與 **共用我已安裝的技能、外掛與偏好設定**。
3. **建立、啟動並登入一次：** 點擊 **建立並啟動**（或先選 **僅建立**，稍後再點擊卡片上的 **啟動 Antigravity**）。在新開啟的 Antigravity 2.0 視窗中正常登入您的第二個 Google 帳號，並開啟對應專案。
4. **關閉 CoGravity 並如常開發：** 關閉 CoGravity 後，所有已開啟的 Antigravity 2.0 視窗仍會繼續運作。之後只要直接雙擊彩色徽章 **`Antigravity (<Name>)`** 桌面捷徑（或按 `Win + S` 搜尋）即可直接啟動，背景記憶體佔用為 **`0 MB`**。想再次查看引導時，點擊帳號空間上方的 **快速指南**（或 **說明** 內的 **顯示歡迎指南**）即可。

> [!TIP]
> **不小心在兩個空間登入了同一個 Google 帳號？** CoGravity 會自動偵測主程式與各空間之間的重複帳號，並顯示警告橫幅與一鍵 **切換帳號**，僅清除該空間的登入工作階段，您的專案、對話紀錄、色調與桌面捷徑都會完好保留。

---

<a id="clean-architecture"></a>
## 安心透明的純淨架構 · 永久免費

CoGravity 從第一天起就堅持**簡單、乾淨、透明、值得信賴**的設計原則，就像 Google Antigravity 2.0 專屬的 Chrome 多設定檔管理員，絕不做代理劫持或憑證竊取。

| 設計原則 | CoGravity（純淨設定檔啟動器） | 常見的代理／多工中轉工具 |
| :--- | :--- | :--- |
| **Antigravity 執行檔** | 啟動 Google **未修改的官方 `Antigravity.exe`**，透過獨立 `--user-data-dir` 與隔離的 `USERPROFILE` / `HOME` 環境變數分離設定檔（詳見[風險揭露](#risk-disclosure)與[底層技術細節](#under-the-hood)） | 常注入 DLL、修補執行檔或封裝非官方客戶端 |
| **Google 登入與驗證** | 每個空間皆在自己的視窗內使用 **官方 Google 瀏覽器 OAuth 流程**；CoGravity 絕不接觸您的密碼，也不內建 OAuth 用戶端 | 攔截、擷取或跨帳號匯集 OAuth 權杖 |
| **API 流量與額度** | **零代理、零中間人攔截、零額度偽造。** 每個空間直接使用各自合法授權的獨立 Google 帳號與訂閱方案 | 透過本機代理轉發 API 請求來輪替或偽造限額 |
| **網路與遙測** | **零後端／API 呼叫、`0` 數據分析、`0` 追蹤 SDK。** 使用 Windows 原生字型 100% 離線運作（無論互動桌面介面或無介面 `--launch` 捷徑皆為 `0` 外部字型或 CDN 請求） | 經常回傳遙測或連向外部伺服器 |
| **授權與費用** | **100% 免費開源（[MIT 授權暨原創作者歸屬聲明](LICENSE)）：** 個人與商業用途皆免費、零付費牆、零序號；使用本原始碼須保留對 **Keith Li**（[LinkedIn](https://www.linkedin.com/in/keithlihk/) · [keithli.com](https://keithli.com)）之原創作者歸屬 | 訂閱收費、閉源執行檔或付費解鎖功能 |

完整的隱私與憑證隔離說明請參閱 [**SECURITY.md**](SECURITY.md)，使用前也請務必詳閱下方的 [**合理使用政策、風險揭露與法律免責聲明**](#fair-use-disclaimer)。

---

<a id="fair-use-disclaimer"></a>
## 合理使用政策、風險揭露與法律免責聲明

> *(翻譯說明：本節中文翻譯僅供閱讀參考；如與英文原文有任何出入，一切以英文版 [**README.md**](README.md) 與 [**TERMS_AND_DISCLAIMER.txt**](TERMS_AND_DISCLAIMER.txt) 為準。)*

### 1. 合理使用範圍（僅限合法授權之個人帳號）

CoGravity 僅作為本機 Windows 設定檔與捷徑管理工具，專為**單一自然人合法授權的多帳號平行工作流程**而提供，例如在獨立專案上並排使用您個人合法付費的多個 Google AI / Antigravity 訂閱方案，或在同一台 Windows 電腦上將個人 Google 帳號與經授權的工作／客戶 Google Workspace 帳號乾淨隔離。

您必須對所登入的每一個 Google 帳號持有有效且合法的使用授權，並完整遵守 [Google 服務條款](https://policies.google.com/terms)、[Google Antigravity 附加服務條款](https://antigravity.google/terms)（包含第 6 條）、所有適用的第三方模型供應商條款，以及任何適用的雇主或 Google Workspace 管理員政策。

### 2. 嚴格禁止濫用行為（零容忍）

> [!CAUTION]
> **嚴格禁止濫用：** CoGravity 的作者與維護者**嚴格禁止**任何使用本軟體濫用、規避、干擾或違反 Google 服務條款、第三方模型條款或適用法規的行為。CoGravity **並非**為以下用途而打造，且**絕不得**用於任何下列禁止行為：
>
> - **刷取免費、試用或促銷額度（"Sybil 濫用"）：** 建立、輪替或操作大量、虛假或一次性免費帳號，以規避速率限制、使用配額或付費訂閱分級。
> - **帳號共享、共用池（Pooling）或轉售：** 將個人帳號權益或席次跨多人共享、合併共用、轉授權或轉售，或架設共享／商業代理服務（`antigravity.google/terms` 第 6(c) 條明文禁止）。
> - **未經授權存取或規避停權：** 存取您未擁有或未獲明確許可的帳號、規避既有的停權或存取限制，或繞過雇主／Workspace 安全政策。
> - **干擾服務或違法自動化：** 任何損害、中斷、抓取或濫用 Google 基礎設施，或違反適用法律的手動／自動化活動。

<a id="risk-disclosure"></a>
### 3. 技術與帳號風險揭露（風險自負）

- **非官方 Windows 隔離機制：** 儘管 CoGravity 啟動未修改的官方 `Antigravity.exe` 執行檔，不更動二進位檔也不代理網路流量，但其避免 Windows 認證管理員衝突的隔離方式（`--user-data-dir`、`USERPROFILE` / `HOME` 隔離、`SSH_CONNECTION` 與本機 `-keyring-unavailable` 快取標記）係依賴 Antigravity 內部的環境變數與檔案備援儲存行為，而非 Google 官方支援或背書的多帳號桌面功能。未來 Antigravity 更新可能隨時變更、限制或使此行為失效，恕不另行通知。
- **本機憑證與可攜儲存安全風險：** 為避免多個平行空間覆寫您的主 Windows 認證管理員項目，次要空間會仰賴 Antigravity 存於 `<space>\home\.gemini\` 內的本機檔案型權杖儲存（包含具自動更新能力的 OAuth 工作階段檔案），其安全性由 Windows 作業系統與檔案系統權限保護，而非 Windows 認證管理員。您須自行確保電腦安全、避免在共用或不信任的主機上使用、切勿將 `Spaces\` 同步至公開或共用雲端硬碟，並在透過 USB 隨身碟執行可攜模式時啟用磁碟加密（例如 BitLocker）。
- **條款執法之唯一裁量權歸屬 Google：** 在同一台電腦或同一個公網 IP 下並排執行多個工作階段對 Google 而言皆為可見。Google LLC 保留解釋與執行其服務條款、套用限流、要求驗證、或暫停／終止 Antigravity 或帳號存取的唯一決定權。**使用 CoGravity 不代表享有 Google 服務條款或反濫用機制的任何豁免。**
- **本機工作區與資料備份責任：** 使用任何第三方啟動器或設定檔管理工具時，您始終須自行負責備份您的程式碼儲存庫、本機工作區與設定檔。

### 4. 無擔保免責聲明、責任限制與使用者單獨責任

- **依「現況 (AS IS)」提供，無任何擔保：** 依據 [MIT 授權條款](LICENSE)，CoGravity 係嚴格按 **「現況 (AS IS)」與「可用現狀 (AS AVAILABLE)」提供，不附帶任何明示或默示之擔保**，包含但不限於適售性、特定用途適用性、未侵權、正確性或與 Google Antigravity 持續相容之擔保。
- **對他人使用本軟體的方式不負任何責任：** **CoGravity 的作者、維護者與貢獻者不對任何使用者或第三方選擇如何使用或濫用本軟體承擔任何責任或義務。** 在適用法律允許的最大範圍內，不論基於契約、侵權、過失、無過失責任或其他任何法律理論，作者、維護者與貢獻者在任何情況下均不對因 CoGravity 或使用／無法使用本軟體所引起的任何索賠、損失，或直接、間接、附帶、特殊、懲罰性或衍生損害負責（包含但不限於 **Antigravity 存取受限、帳號標記、停權、封鎖、額度或訂閱損失、憑證外洩、資料遺失或業務中斷**）。
- **使用者單獨責任與免責補償：** 下載、編譯、安裝或執行 CoGravity，即表示您確認**完全自行承擔所有風險**，您單獨對您的帳號、行為及遵守所有第三方條款與適用法律負責；且在適用法律允許的最大範圍內，您同意就因您濫用本軟體或違反第三方條款／法律所衍生的任何索賠、責任或損害，使作者、維護者與貢獻者免受損害並承擔補償責任。
- **不支援濫用與隨時終止權利：** 維護者不對任何濫用或違反條款的使用提供技術支援，並保留隨時修改、暫停、停止開發 CoGravity 或下架發行版本之權利，恕不另行通知。
- **授權範圍界線：** [MIT 授權條款](LICENSE) 僅規範 CoGravity 自身原始碼的著作權授權，並不授予 Google 或任何第三方服務條款下的任何權利、許可、背書或豁免。

### 5. 非關聯聲明、商標與非法律意見聲明

CoGravity 為獨立的社群開發開源工具，**與 Google LLC 或 Alphabet Inc. 絕無關聯、合作、授權、贊助或背書關係**。「Google」與「Google Antigravity」為 Google LLC 的商標或註冊商標，在此僅作相容性指稱之用。*本 README 或本儲存庫之任何內容均不構成法律意見。*

---

<a id="under-the-hood"></a>
## 底層技術細節全自動處理

所有棘手的 Windows 與 Antigravity 2.0 邊界情況均以純 Rust（[`crates/cogravity-core`](crates/cogravity-core)）妥善解決，並完整記錄於 [**docs/SYSTEM_KNOWLEDGE.md**](docs/SYSTEM_KNOWLEDGE.md)：

```mermaid
flowchart LR
    Primary["主程式 Antigravity 2.0 (帳號 1 · 專案 A，原封不動)"]
    Shared["主機技能、外掛與 Sidecar (選用防誤刪 NTFS 目錄連結)"]
    Space2["CoGravity 空間 2 (帳號 2 · 專案 B，獨立設定檔與金鑰隔離)"]
    Space3["CoGravity 空間 3 (帳號 3 · 專案 C，獨立設定檔與金鑰隔離)"]
    Shortcut2["彩色徽章桌面捷徑 (背景 0 MB 記憶體)"]
    Shortcut3["彩色徽章桌面捷徑 (背景 0 MB 記憶體)"]

    Primary -. 唯讀帳號信箱核對 .- Space2
    Shared --> Space2
    Shared --> Space3
    Shortcut2 --> Space2
    Shortcut3 --> Space3
```

### 每一項技術細節都已為您設想周全

| Windows / Antigravity 2.0 系統細節 | CoGravity 如何自動處理 |
| :--- | :--- |
| **Windows 認證管理員衝突 (`gemini:antigravity`)** | 隔離 `USERPROFILE` / `HOME` 並注入 `SSH_CONNECTION`，且於啟動時更新 `-keyring-unavailable` 快取標記（`jetski-standalone-keyring-unavailable`、`antigravity-keyring-unavailable`、`jetski-cli-keyring-unavailable`），讓 `compositeTokenStorage` 將 OAuth 權杖私密存於各空間內，同時絕不設定 `WSL_INTEROP=1`，確保原生 Windows 工具不會誤判為 WSL。 |
| **Agent 終端機開發工具 (`npm`、`git`、`cargo`、瀏覽器)** | 完整保留真實 Windows `APPDATA`、`LOCALAPPDATA` 與 `PATH`，讓 Antigravity 2.0 Agent 終端機中的所有 CLI 工具、SDK 快取與瀏覽器運作體驗與主程式完全一致。 |
| **原生 Win32 COM 捷徑與 OneDrive 桌面支援** | 透過 `SHGetKnownFolderPath`（`directories::UserDirs`）解析真實 Windows 已知資料夾（`FOLDERID_Desktop`、`Documents`、`Downloads`），正規化捷徑檔名中的 Unicode 空白，並以原生 Win32 COM（`IShellLinkW` + `IPersistFile`）寫入 `.lnk` 檔案，完全不呼叫 `powershell.exe` 子行程，在 OneDrive 備份桌面與企業 PowerShell 受限語言模式／AppLocker 環境下皆可穩定執行。 |
| **Windows 檔案總管 `IconCache.db` 舊圖示快取** | 以純 Rust（零外部影像套件）將反鋸齒空間彩色徽章直接合成至 `resources\app.asar.unpacked\icon.ico` 的 32-bpp BGRA DIB 圖幀，並以原子寫入輸出 `<space>\space-<theme>.ico` 後才清除舊圖示，切換色調後檔案總管立即更新徽章。 |
| **安全共用技能、外掛、Sidecar 與權限預設** | 透過防誤刪 NTFS 目錄連結掛載 `.gemini/antigravity/skills`、`.gemini/config/{plugins,skills,sidecars,node_modules}`、`.gemini/skills` 與 `.agents/skills`，以白名單淨化複製 `.gemini/config/config.json`（`permissionPreset`、`enableTerminalSandbox`、`autoExecutionPolicy`、模型偏好；明確剔除 `remoteControlEnabled`、`remoteControlHostname`、`globalPermissionGrants`、`useAiCredits` 與各空間專屬 `mcp` 變數），並在維持主程式嚴格唯讀的前提下，跨主程式與共用空間自動彙整並補齊市集外掛與技能 `installedFrom` 紀錄（目標目錄無法讀取時自動 Fail-Closed、於解除安裝或關閉共用時自動清理殘留的共用紀錄，同時保留內建外掛開關與空間本機安裝項目）。 |
| **防誤刪 NTFS 目錄連結解除機制** | 刪除空間時會先明確解除所有受管 NTFS 目錄連結（`Desktop`、`Documents`、`Downloads` 與共用技能／外掛資料夾）*之後*才移除空間目錄，絕不會誤刪本機真實檔案。 |
| **乾淨結束與官方更新後自動修復** | 次要空間預設寫入 `runInBackground: "false"`，關閉視窗即可乾淨結束對應的 `language_server.exe` 並抑制衝突的背景自動更新重啟；每次啟動也會比對 `Antigravity.exe` 版本指紋，於 Google 更新 Antigravity 2.0 後自動清理過期崩潰鎖定檔與暫存快取。 |
| **低負擔帳號偵測與過期檢查** | 嚴格唯讀解析 `app_storage.json`、`google_accounts.json` 與 Go `StoredToken` JSON（`id_token_email` 搭配 `refresh_token` 感知檢查），透過有上限的 `(len, mtime)` 中繼資料快取（含無刷新權杖 JWT 過期 TTL）與視窗隱藏／最小化時自動暫停的介面輪詢降低常態系統開銷。 |
| **跨行程鎖定與防損毀原子寫入** | 透過獨占式 Win32 OS 檔案鎖（`spaces.json.lock` 上的 `LockFileEx`）序列化介面操作與無介面 `--launch` 捷徑對 `spaces.json` 的並發修改，並以同目錄 `.tmp` + `sync_data()` + 原子置換寫入 `spaces.json`、`config.json`、`app_storage.json`、`GEMINI.md` 與 `space-<theme>.ico`，即使斷電或當機也不會損毀資料。 |
| **真正零殘留、可任意搬移的可攜模式** | 當 `CoGravity.exe` 同目錄存在 `portable.flag` 時，搬移或改名資料夾後會自動重新定位 `Spaces\`，並透過 Tauri v2 單一視窗 API `WebviewWindowBuilder::data_directory(<portable>\WebView2)` 隔離瀏覽器資料，完全不碰 `%LOCALAPPDATA%\dev.cogravity.app`，也不會向啟動的 `Antigravity.exe` 子行程外洩全域 `WEBVIEW2_USER_DATA_FOLDER`。 |

### 空間的實際磁碟目錄結構

每個空間透明存放在 `%USERPROFILE%\.cogravity\spaces\<space-id>\`（可攜模式下則位於 `<portable-folder>\Spaces\<space-id>\`）：

```text
<spaces-root>\<space-id>\
├── user-data\            # 透過 --user-data-dir=... 傳入（獨立 Electron 儲存與 app_storage.json）
├── home\                 # 指派為 USERPROFILE / HOME（獨立 .gemini OAuth 權杖、對話與安全連結）
└── space-<theme>.ico     # 純 Rust 合成之多解析度彩色徽章 Windows 捷徑圖示
```

---

<a id="faq"></a>
## 常見問題

- **CoGravity 會更動我原本的主程式 Antigravity 2.0 帳號、對話或專案嗎？**  
  絕不會。主程式 Antigravity 2.0 對 CoGravity 而言是嚴格唯讀的（僅用於顯示主帳號信箱以防止重複額度，以及依您勾選建立安全的技能／外掛共用連結）。
- **我可以同時開啟 2、3 或 4 個 Antigravity 2.0 視窗嗎？**  
  可以。每個空間都以獨立分離的 `Antigravity.exe` 行程樹運作，各自具備獨立的 `--user-data-dir`、隔離的 `.gemini` 權杖目錄與柔和視窗色調。
- **CoGravity 的 Chrome 式本機設定檔隔離，與 OAuth 代理、執行檔修補工具或自動切號器有何不同？**  
  [Google Antigravity 附加服務條款](https://antigravity.google/terms)第 6 條與[官方常見問題](https://antigravity.google/docs/faq)所規範的第三方工具，通常會擷取或重用 Antigravity OAuth 憑證供外部軟體（如 `OpenClaw`、`OpenCode`）連線、將 Antigravity 封裝為 `localhost` 模型代理、修補 `app.asar` 或官方執行檔、將無介面 `agy -p` 包裝進其他代理工具，或偵測限額以自動輪替與合併帳號池。CoGravity **完全不做**上述任何行為：它純粹是本機 Windows 設定檔資料夾與 `.lnk` 捷徑管理工具（其無介面 `--launch` 桌面捷徑在拉起 `Antigravity.exe` 後立即結束，背景 `0 MB` 記憶體且無常駐服務），透過獨立 `--user-data-dir`、分離的 `USERPROFILE` / `HOME` 目錄與本機 Windows 認證管理員防衝突隔離（`SSH_CONNECTION` / `SSH_CLIENT` 環境變數搭配 `<space>\home\.gemini\` 內的 `-keyring-unavailable` 快取標記，避免次要空間覆寫主程式金鑰）來啟動 Google **未修改的官方 `Antigravity.exe`**。每個視窗皆由您本人在視窗內透過 Google 官方瀏覽器 OAuth 手動登入並手動操作；CoGravity 僅於記憶體中唯讀解析本機帳號資訊以顯示信箱，並在兩個空間誤登同一 Google 帳號時主動提醒。CoGravity 為獨立開源工具（與 Google LLC 無關亦未獲背書），Google 對服務條款之解釋與執行保有唯一裁量權；詳見 [**合理使用政策、風險揭露與法律免責聲明**](#fair-use-disclaimer)。
- **我需要在每個 Antigravity 2.0 視窗裡重複安裝市集外掛嗎？為什麼重複點 Install 會出現 `Another plugin is already installed in the folder "<name>"`？**  
  對於已啟用**共用我已安裝的技能、外掛與偏好設定**且實際透過 NTFS 目錄連結共用 `.gemini\config\plugins` 的空間而言不需要（若關閉共用，或該空間保留了既有的本機 `plugins` 資料夾，主程式安裝的外掛檔案則不會出現在該空間，仍維持各自獨立）：每個共用市集外掛只需**在主程式 Antigravity 2.0 中安裝一次**即可，不必在多個視窗重複點擊 Install。因為 CoGravity 透過 NTFS 目錄連結共用 `.gemini\config\plugins`（與 `.gemini\config\skills`），安裝一次後檔案就會立即同步至主程式與所有共用空間，而外掛的 OAuth 登入狀態（`plugin_data` 與 MCP 權杖）則依空間各自隔離（只要在需要使用的視窗前往 **Skills & Customizations -> Installed -> Plugins** 完成登入即可）。Antigravity 2.0 會將外掛檔案寫入共用的 `plugins\<name>` 資料夾，並僅在執行安裝的那個視窗的 `config.json` 中寫入市集來源紀錄（`installedFrom`）；CoGravity 會在啟動空間時自動跨主程式與共用空間補齊並同步 `installedFrom` 紀錄，同時維持主程式完全唯讀，因此在主程式安裝一次即可讓各視窗的市集 `Installed` 狀態、`<plugin-card>` 登入提示與自動更新保持一致（若您先在某個空間裡安裝了外掛，主程式仍會在 **Installed -> Plugins** 直接載入啟用，或可在該空間解除安裝一次後改由主程式重新安裝）。
- **Git、GitHub CLI (`gh`) 與 CodeRabbit CLI 會跨空間共用嗎？為什麼在 Windows Antigravity 2.0 裡 `gh auth status`（`The token in keyring is invalid`）或 WebSocket CLI（`403 WebSocket upgrades are not allowed`）可能會失敗？**  
  會的，`git`、`gh` 以及 `%LOCALAPPDATA%` 下的 CLI（例如 `coderabbit.exe`）都會跨所有空間共用（`GIT_CONFIG_GLOBAL`、`%APPDATA%\GitHub CLI`、`%LOCALAPPDATA%` 與 Windows 認證管理員都原封保留，CoGravity 只隔離 Google Antigravity OAuth），因此 `git push` 與 `git pull` 開箱即用。在 Windows 版 Antigravity 2.0（`v2.38.0+`）中，只要開啟 **Terminal Sandbox**，或即使在 **Turbo** 模式下啟用了 `auth.json` 未宣告 `"clis"` 清單的外掛（特別是 **Scientific Literature** / `scientific-literature`，即使未連結任何 API 金鑰也會觸發；而 `gmail`、`gdrive`、`gdocs`、`gslides` 等 Google Workspace 外掛有宣告 `"clis"`，不會觸發），Antigravity 就會向 Agent 終端機注入本機 Layer-7 代理（`127.0.0.1:<port>`、`CN=antigravity CA`）。該代理會導致 Go 編譯的 `gh.exe` 因忽略 `SSL_CERT_FILE` 發生 TLS `x509` 錯誤並被誤報成 `"The token in keyring is invalid"`、Windows Schannel `curl.exe` 以 `exit 60` 失敗，且封鎖 WebSocket 升級（`403`，導致 `coderabbit.exe v0.9.1+` 出現 `con_err: webSocket connection failed`）。在 **Turbo** 模式下，只需前往 **Skills & Customizations -> Installed -> Plugins** 停用 **Scientific Literature** 以及所有其他 `auth.json` 未宣告 `"clis"` 的已啟用外掛，即可免重啟即時移除 `HTTPS_PROXY`，讓 `gh.exe`、`curl.exe` 與 `coderabbit.exe` 全部直接連線（既有空間也請一併停用；新建立的空間會自動繼承主程式的外掛停用狀態）。若您需要保持開啟 Terminal Sandbox 或這類外掛，請在本機宿主 PowerShell 視窗（非隔離空間終端機）將選用的 [**`extras/windows-github-bridge`**](extras/windows-github-bridge) 外掛複製一次至 `%USERPROFILE%\.gemini\config\plugins\windows-github-bridge\`（會透過 `plugins` NTFS 目錄連結自動同步至已連結共用的空間；若空間關閉共用或保留本機獨立 `plugins` 資料夾，請另行複製至該獨立空間），Agent 就會透過記憶體中的 `gh auth token` 搭配 PowerShell `Invoke-RestMethod` 呼叫 `https://api.github.com`，不再誤跳重新登入提示。
- **Google 更新 Antigravity 2.0 之後會怎樣？**  
  只有 **主程式 Antigravity 2.0** 會自動檢查更新並顯示 **Restart to Update**（CoGravity 會在次要空間寫入 `autoCheckForUpdates: "false"`，避免多個視窗同時下載至 `%LOCALAPPDATA%\antigravity-updater\` 發生衝突；若您先在次要空間內手動點擊檢查或更新提示，第一次點擊只會檢查／確認更新檔，不會關閉任何視窗）。由於主程式與所有空間皆共用同一個 `%LOCALAPPDATA%\Programs\Antigravity\Antigravity.exe` 安裝目錄，在主程式點擊 **Restart to Update** 的當下**只會先關閉主程式本身**，其他開啟中的空間視窗仍會在畫面上維持開啟約 10 至 12 秒，接著 Google 的 NSIS 安裝程式才會在背景透過 PowerShell `Stop-Process`（`TerminateProcess` 強制終止）直接關閉其餘執行中的 `Antigravity.exe` 與 `language_server.exe` 以替換執行檔並重啟主程式（各空間的 Google 登入、專案、對話紀錄與 `Antigravity (<Name>).lnk` 捷徑皆完全不受影響）。**建議做法：** 當主程式提示 **Restart to Update** 時，請先讓執行中的 Agent 任務完成並**手動關閉已開啟的空間視窗**，再於主程式點擊 **Restart to Update**，讓每個空間都能正常儲存結束，避免在 10 多秒後遭安裝程式背景強制終止（若忙碌的 `language_server.exe` 尚未釋放檔案鎖定而短暫跳出 **重試 (Retry)** 視窗，請等待 2 至 3 秒後點 **Retry**，切勿點 **Abort**）。更新完成後從桌面捷徑重新啟動各空間時，CoGravity 會偵測到新的 `Antigravity.exe` 檔案／版本指紋，自動清理過期崩潰鎖定檔與暫存快取並刷新彩色徽章 `.ico`。
- **我之後可以把 `CoGravity-Portable` 資料夾搬移或複製到其他磁碟機嗎？**  
  可以。只要保留 `CoGravity.exe` 旁的 `portable.flag`，CoGravity 會自動將 `Spaces\` 重新對齊至 `<portable-folder>\Spaces`，並持續將 `WebView2\` 留在可攜資料夾內。
- **刪除一個空間時，我共用的技能、外掛或 `Documents` 資料會被刪掉嗎？**  
  完全不會受影響。CoGravity 一定會先解除所有 NTFS 目錄連結，才會移除該空間資料夾。
- **CoGravity 能保證我的 Google 帳號絕對不會被標記或限制嗎？**  
  不能。在架構上，CoGravity 啟動 Google 未修改的官方 `Antigravity.exe`、使用官方 Google 瀏覽器 OAuth，且完全不做代理、憑證擷取或額度共用池，不會修改 Google 軟體或攔截流量。然而，Google LLC 對其服務條款的解釋與執行擁有唯一裁量權，CoGravity 不對合規性作任何法律保證，嚴格禁止任何濫用行為（例如刷取免費額度或多人共享個人帳號），且您須完全自行承擔使用風險；詳見 [**合理使用政策、風險揭露與法律免責聲明**](#fair-use-disclaimer)。

---

## 在 Windows 本機編譯

前置需求：[Rust](https://rustup.rs/)（MSVC 工具鏈）與 [Node.js 26.15.1 LTS](https://nodejs.org/)（建議版本，最低需 `22.18.0+`）。

```powershell
# 1. 執行整個工作區 Rust 單元測試（cogravity-core + cogravity-app）
cargo test --workspace

# 2. 檢查整個工作區零 Clippy 與 Rustdoc 警告
cargo clippy --workspace --all-targets -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --no-deps --workspace

# 3. 安裝前端相依套件、執行跨端契約測試並編譯 CoGravity.exe 與 Windows 安裝檔
Set-Location crates\cogravity-app
npm ci
npm test
npx tauri build
```

編譯產物位置：
- `target\release\CoGravity.exe`
- `target\release\bundle\nsis\`（Windows `.exe` 安裝程式）
- `target\release\bundle\msi\`（Windows `.msi` 安裝套件）

---

## 支持 CoGravity

<div align="center">
  <p>
    <a href="https://github.com/keithligh/CoGravity"><img src="https://img.shields.io/github/stars/keithligh/CoGravity?style=for-the-badge&logo=github&logoColor=fbbf24&label=%E2%98%85%20%E5%9C%A8%20GitHub%20%E7%82%BA%20CoGravity%20%E6%8C%89%20Star&color=d97706&labelColor=18181b" alt="在 GitHub 為 CoGravity 按 Star" /></a>
  </p>
  <p>
    <strong>CoGravity 100% 免費且完全開源，零付費牆、零遙測追蹤。</strong><br />
    如果它能讓您在多個並行的 Antigravity 2.0 工作區之間順暢保持心流，歡迎在 GitHub 點擊 <a href="https://github.com/keithligh/CoGravity"><strong>★ Star</strong></a> 並分享給身邊的 Vibe Coders。
  </p>
</div>

---

## 專案文件

- [**English README (Primary)**](README.md) · [**简体中文说明 (README.zh-CN.md)**](README.zh-CN.md)：英文主說明文件與簡體中文翻譯
- [**Windows GitHub CLI Bridge 外掛 (extras/windows-github-bridge)**](extras/windows-github-bridge)：選用 Antigravity 2.0 外掛，避免 Windows 代理導致 `gh auth status` 誤報 `"The token in keyring is invalid"`
- [**TERMS_AND_DISCLAIMER.txt**](TERMS_AND_DISCLAIMER.txt)：具法律效力之英文純文字使用條款、合理使用政策、風險揭露、免責聲明與 MIT 授權（隨安裝程式與可攜 ZIP 一同封裝）
- [**SECURITY.md**](SECURITY.md)：隱私保護模型、憑證隔離保證與安全性回報方式
- [**CONTRIBUTING.md**](CONTRIBUTING.md)：產品理念、工作區架構與貢獻檢核清單
- [**CHANGELOG.md**](CHANGELOG.md)：完整版本歷史與更新重點
- [**docs/SYSTEM_KNOWLEDGE.md**](docs/SYSTEM_KNOWLEDGE.md)：實證記錄於程式碼中的 Windows 與 Antigravity 2.0 平台關鍵真相
- [**LICENSE**](LICENSE)：附帶原創作者歸屬要求之 MIT 授權條款（原創作者：**Keith Li**，[LinkedIn](https://www.linkedin.com/in/keithlihk/) · [keithli.com](https://keithli.com)；使用本原始碼須保留原創作者歸屬聲明）

---

<p align="center">
  <em>由 <a href="https://www.linkedin.com/in/keithlihk/">Keith Li</a>（<a href="https://keithli.com">keithli.com</a>）原創打造。CoGravity 為獨立開源工具，依據 <a href="LICENSE">附帶原創作者歸屬要求之 MIT 授權條款</a> 按「現況 (AS IS)」無擔保提供（該授權僅規範 CoGravity 原始碼，不授予第三方條款下之任何權利）。本專案與 Google LLC 絕無關聯或背書關係；使用者須自行承擔全部風險並單獨負責遵守 Google 服務條款。</em>
</p>
