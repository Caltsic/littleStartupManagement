<div align="center">

<img src="src-tauri/icons/128x128.png" width="88" height="88" alt="StartupCleaner Logo" />

# StartupCleaner

**高颜值、极度轻量、无损可逆的 Windows 启动项管理与防复活工具**

基于微软官方 Sysinternals `autorunsc` 引擎 · 平时零驻留 · 一键无损禁用与撤销

[![Release](https://img.shields.io/github/v/release/Caltsic/littleStartupManagement?style=flat-square&color=2563eb&label=Release)](https://github.com/Caltsic/littleStartupManagement/releases)
[![Tests](https://img.shields.io/badge/Tests-23%2F23%20passing-10b981?style=flat-square&logo=checkmarx)](CHANGELOG.md)
[![Downloads](https://img.shields.io/github/downloads/Caltsic/littleStartupManagement/total?style=flat-square&color=0ea5e9&label=Downloads)](https://github.com/Caltsic/littleStartupManagement/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-amber.svg?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0ea5e9?style=flat-square&logo=windows)](https://github.com/Caltsic/littleStartupManagement/releases)

![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?style=flat-square&logo=tauri&logoColor=black)
![Rust](https://img.shields.io/badge/Rust-Workspace-000000?style=flat-square&logo=rust)
![React 19](https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black)
![Tailwind CSS v4](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white)

[⬇️ 下载最新版](#-快速下载) · [📸 实机画面](#-实机画面预览) · [⚖️ 对比优势](#️-为什么选择-startupcleaner) · [✨ 核心功能](#-核心功能) · [🔧 技术架构](#-技术架构与底层细节) · [🛠️ 本地构建](#️-本地编译与测试) · [❓ 常见问题](#-常见问题)

<br />

<img src="docs/screenshots/tray-wysiwyg.png" alt="StartupCleaner v0.2.0 主界面 — 系统托盘所见即所得与 Quiet Mica 侧边栏" width="100%" />

<sub>▲ <b>系统托盘所见即所得（WYSIWYG）与 Quiet Mica 极简侧边栏</b>：直接映射 Windows 右下角任务栏运行中图标，绿点标识已关联开机自启项，点击图标即可定位并一键禁用开机自启、加入防复活黑名单或退出托盘进程</sub>

</div>

---

## 📸 实机画面预览

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/hero-light-apps.png" alt="应用与进程分离 · 智能关闭建议与首字母索引" />
      <br />
      <b>应用 / 进程分离与智能清理建议</b>
      <br />
      <sub>自动识别残留失效、后台更新与遥测项，配合 A–Z 首字母快速定位</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/dark-vendor-cards.png" alt="暗色模式 · 按厂商分组与卡片视图" />
      <br />
      <b>暗色 Fluent 模式 · 按厂商分组</b>
      <br />
      <sub>一键聚合同厂商的自启项与后台服务（如 Adobe、ASUS），快速批量排查</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/guard-modal.png" alt="CleanerGuard 防复活静默巡检器" />
      <br />
      <b>零驻留防复活守护（CleanerGuard）</b>
      <br />
      <sub>仅 326 KB 的独立守护程序，注册 AtLogOn 计划任务，开机毫秒级压制复活项</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/undo-drawer.png" alt="变更备份与一键撤销历史" />
      <br />
      <b>完整操作备份与一键撤销历史</b>
      <br />
      <sub>每次手动禁用或 CleanerGuard 自动拦截前均原子备份原始状态，随时零风险回滚</sub>
    </td>
  </tr>
</table>

---

## 📥 快速下载

前往 [GitHub Releases](https://github.com/Caltsic/littleStartupManagement/releases/latest) 选择适合你的分发包：

| 分发包 | 格式 | 适用场景 |
| :--- | :--- | :--- |
| **`StartupCleaner_x.y.z_x64-setup.exe`** | NSIS 安装包（~2.0 MB） | **推荐**：标准 Windows 安装体验，自动创建桌面/开始菜单快捷方式 |
| **`StartupCleaner_x.y.z_x64_en-US.msi`** | MSI 安装包（~2.8 MB） | 企业批量部署或静默安装场景 |
| **`StartupCleaner_x.y.z_x64_portable.zip`** | 绿色便携压缩包（~2.5 MB） | 解压即用，内含 `startup-cleaner.exe`、`CleanerGuard.exe` 与 `autorunsc.exe` |

> [!TIP]
> **系统要求**：Windows 10 / Windows 11（依赖系统自带 WebView2，无需安装额外运行库）。  
> 如需验证安装包完整性，可核对 Release 页面附带的 `SHA256SUMS.txt`。

---

## ⚖️ 为什么选择 StartupCleaner？

| 对比维度 | **StartupCleaner** | Windows 任务管理器 | 原版 Autoruns | 传统安全卫士 |
| :--- | :---: | :---: | :---: | :---: |
| **系统托盘所见即所得直关自启** | ✅ 实时映射托盘图标 + 关联多路径自启 | ❌ 无 | ❌ 无 | ❌ 无 |
| **扫描范围（Run / 任务 / 服务 / UWP）** | ✅ 全量（基于 `autorunsc` + UWP 补齐） | ⚠️ 仅基础启动项 | ✅ 全量 | ⚠️ 覆盖不全 |
| **应用与后台进程降噪分离** | ✅ Quiet Mica 极简侧边栏 + 默认隐藏系统项 | ❌ 混合展示 | ❌ 上千条原始列表 | ⚠️ 仅简单分类 |
| **清理决策辅助（残留/更新/遥测/安全）** | ✅ 自动识别并标注建议 | ❌ 无建议 | ❌ 需专业知识 | ⚠️ 常伴随推广捆绑 |
| **无损禁用 + 随时一键撤销** | ✅ `AutorunsDisabled` + `StartupApproved` + JSON 事务日志 | ⚠️ 仅开关 | ✅ 原生无损（无可视化撤销历史） | ❌ 部分会直接删键 |
| **防止软件更新后复活** | ✅ **326 KB** 开机秒巡检，平时零驻留 | ❌ 无 | ❌ 无 | ⚠️ 需常驻后台服务吃内存 |
| **体积与纯净度** | ✅ ~4.4 MB · 开源零广告 | 系统自带 | ~1.5 MB（无现代 UI） | 数百 MB · 广告弹窗多 |

---

## ✨ 核心功能

- **🧩 系统托盘所见即所得（WYSIWYG）**
  - 打开软件即见 Windows 任务栏右下角正在运行的真实托盘应用（包括普通桌面软件、游戏启动器与 UWP / Copilot 等现代应用），不再为「知道它开机弹托盘但搜不到进程名」发愁。
  - **托盘视觉 Dock + 绿点状态联动**：点击顶部实时托盘条中的任意图标即可快速定位卡片；绿点代表当前已关联启用中的开机自启项，支持直接 **一键禁用自启**、**加入防复活黑名单** 或 **安全退出当前托盘进程**（系统受保护核心托盘如 `SecurityHealthSystray.exe` 自动加锁防误杀）。
- **🔍 权威双模式扫描**
  - **极速扫描**（`-a lts`）：秒级扫描登录自启、计划任务与 Windows 服务，并补充枚举 `HKCU\...\AppModel\SystemAppData` 中的现代 Microsoft Store 应用及 `AppxManifest.xml` 显示名称与高清 PNG 图标。
  - **深度扫描**（`-a *`）：扩展至浏览器加载项、Shell 扩展、Winlogon、Image Hijacks 等全量自启点。
- **🎯 Quiet Mica 极简导航与智能决策**
  - **6 分区安静侧边栏**：聚焦 **「当前托盘」**、**「建议清理」**、**「应用程序」**、**「后台进程」**、**「防复活守护」** 与 **「撤销历史」**；列表项默认单行精简展示原因，点击展开完整路径与数字签名（渐进式披露）。
  - **自动推荐标签**：自动标识 **`残留失效`**（目标文件已丢失）、**`建议关闭`**（第三方自动更新 / 遥测上报 / 常见启动器）、**`按需`**、**`建议保留`**（安全软件 / 输入法 / 硬件伴侣），且「建议清理」自动过滤不可修改的系统保护项。
  - **高效检索**：支持搜索框实时过滤、**A–Z / 中文 / `#` 首字母索引**、5 种排序模式与 **按厂商折叠分组**。
- **🛡️ 安全防护与无损机制**
  - **关键入口保护锁**：自动锁定 `.sys` 内核驱动、`Winlogon\Shell` / `UserInit` 以及 `\Microsoft\Windows\UpdateOrchestrator\` 等受 `SYSTEM`/TrustedInstaller 权限锁定的核心系统计划任务。
  - **兼容非标准注册表键值**：支持并保留部分第三方软件写入的带尾随空格注册表键名（如 `Autodesk Genuine Service `、`NVIDIA Broadcast `），避免禁用或恢复时发生 `os error 2`。
  - **渐进式 UAC 权限与本地编码解析**：标准权限即可管理用户级自启项；遇 `ACCESS_DENIED` 时自动按 Windows `CP_OEMCP`/`CP_ACP` 解码中文提示（告别乱码）并提供 **一键以管理员身份重启**。
- **🔄 开机静默防复活（CleanerGuard）**
  - 主程序本身**从不**开机自启、**不**驻留系统托盘。
  - 开启防复活后，注册一条 `AtLogOn` + `HighestAvailable` 权限的 Windows 计划任务 `\StartupCleanerGuard`，登录时无黑框拉起 `CleanerGuard.exe`（仅 **326 KB**），毫秒级直检黑名单并压制更新复活项后立即退出。

---

## 🔧 技术架构与底层细节

### 1. Cargo Workspace 架构

```text
littleStartupManagement/
├── core-engine/                  # 共享 Rust 核心库（GUI 与守护进程共用同一套禁用引擎）
│   └── src/
│       ├── models.rs             # 强类型模型、应用/进程分类、风险锁与智能推荐规则
│       ├── storage.rs            # 原子 JSON 持久化 (undo_history / blacklist / guard_log)
│       ├── disabler.rs           # 无损禁用、恢复、撤销与防复活快速直检
│       ├── guard_task.rs         # \StartupCleanerGuard XML 计划任务管理与巡检调度
│       └── guard_cli.rs          # CleanerGuard.exe 入口 (#![windows_subsystem = "windows"])
├── src-tauri/                    # Tauri v2 桌面后端
│   ├── capabilities/             # Tauri v2 Sidecar 权限白名单
│   ├── binaries/                 # autorunsc / CleanerGuard Sidecar 目录
│   └── src/
│       ├── scanner.rs            # Sidecar 静默调用、UTF-16 解码、去重、UWP / Copilot 枚举
│       ├── tray.rs               # Win11 托盘图标与运行进程交集、4 级启动项关联与安全退出
│       ├── icon.rs               # Win32 SHGetFileInfoW + GetDIBits 图标提取与缓存
│       ├── privilege.rs          # TokenElevation 权限检测与 ShellExecuteW("runas") 提权
│       └── lib.rs                # 暴露 15 个 IPC 命令
├── src/                          # React 19 + TypeScript + Tailwind CSS v4 前端
│   ├── App.tsx                   # Quiet Mica 6 分区侧边栏主工作区
│   └── components/
│       ├── TrayView.tsx          # 实时任务栏托盘所见即所得视图
│       └── StartupCard.tsx       # 极简启动项行与渐进式详情展开
├── .github/workflows/ci.yml      # Windows CI 自动构建与单元测试
└── scripts/fetch-sidecar.ps1     # 自动下载微软官方 Autoruns.zip 并生成双架构 Sidecar
```

```mermaid
flowchart LR
    UI["src/ (React 19 + TrayView)"] <-->|"Tauri IPC (15 cmds)"| Backend["src-tauri/ (Scanner, Tray & Icon)"]
    Backend -->|"spawn + raw_out"| Autorunsc["autorunsc Sidecar"]
    Backend --> Engine["core-engine/ (Disabler & Storage)"]
    Guard["CleanerGuard.exe (326 KB)"] --> Engine
    Task["Windows 计划任务 (AtLogOn / HighestAvailable)"] -->|"--data-dir"| Guard
```

### 2. 无损禁用兼容对照

| 启动项类型 | 禁用动作（完全可逆） | 恢复 / 撤销动作 |
| :--- | :--- | :--- |
| **注册表 Run 键** | 读取原始 `RegValue` 写入同级 `AutorunsDisabled` 子键后删除原值 | 迁回原键（必要时由备份字节重建）并同步复位 `StartupApproved` 标志位 |
| **启动文件夹** | 创建带 `FILE_ATTRIBUTE_HIDDEN` 属性的 `AutorunsDisabled` 目录并移入文件 | 移回启动目录并同步恢复 `StartupApproved\StartupFolder` 状态 |
| **计划任务** | 静默执行 `schtasks.exe /Change /TN "<Name>" /DISABLE` | 静默执行 `schtasks.exe /Change /TN "<Name>" /ENABLE` |
| **Windows 服务** | 备份 `Start` 与 `DelayedAutostart` 后设为 `demand`（手动启动） | 精确还原为原先的 `auto` / `delayed-auto` / `demand` |
| **UWP 商店应用** | 备份 `SystemAppData\...\State` 后写入 `1`（Disabled） | 恢复为启用状态（`2` / 原始 `State`） |

### 3. 工程细节深潜（可展开查看）

<details>
<summary><b>📌 细节 1：解决 <code>tauri-plugin-shell</code> 破坏 <code>autorunsc</code> UTF-16 LE 字节流的问题</b></summary>

`autorunsc` 在 Windows 下默认以 **UTF-16 LE（带 `0xFF 0xFE` BOM）** 输出 CSV。在 `tauri-plugin-shell` 2.6.0 中，即使开启 `.set_raw_out(true)`，调用 `.output().await` 仍会在每段 8 KB `Stdout` 原始分块末尾追加单个 `0x0A` 字节，导致双字节对齐在跨分块处错位，引发解析失败。

[scanner.rs](src-tauri/src/scanner.rs) 改用 `.spawn()` 直接监听 `CommandEvent::Stdout` 逐块无缝拼接原始 `Vec<u8>`，再根据 UTF-16 LE/BE BOM、UTF-8 BOM 及无 BOM 奇偶空字节启发式探测安全解码，确保数千条记录完整无误。同时针对 Sysinternals `-a` 参数语法，采用无逗号拼接 `-a lts`。

</details>

<details>
<summary><b>📌 细节 2：Win32 <code>SHGetFileInfoW</code> 图标提取与旧版 24 位 Alpha 透明修复</b></summary>

[icon.rs](src-tauri/src/icon.rs) 通过 `SHGetFileInfoW` → `GetIconInfo` → `GetDIBits` 在内存中将目标 `.exe` / `.dll` 图标直接编码为 PNG Data URL，并用全局读写缓存避免对 `svchost.exe` 等宿主程序重复提取：
- 查询尺寸时显式置 `biBitCount = 0`，避免 `GetDIBits(NULL)` 误写颜色表导致失败。
- 针对旧版 24 位图标（32 位读取后 Alpha 全为 `0`），自动读取 `hbmMask` 掩码重建透明通道。
- 使用 `ComGuard`、`IconGuard`、`BitmapGuard`、`DcGuard` RAII 守卫确保零 GDI / COM 句柄泄漏。

</details>

<details>
<summary><b>📌 细节 3：<code>CleanerGuard.exe</code> 秒级直检、CP936 控制台解码与尾随空格键值兼容</b></summary>

- `CleanerGuard.exe` 编译为 `#![windows_subsystem = "windows"]`，Release 体积仅 **333,824 bytes（~326 KB）**。
- 开机巡检直接按黑名单类型直查注册表键值、启动目录文件、`sc` / `schtasks` 状态（无需启动耗时的 `autorunsc`），实机单次巡检与拦截通常在 **10–20 ms** 内完成。
- 注册 `\StartupCleanerGuard` 时在 `<Arguments>` 中显式传递 `--data-dir "<AppDataPath>"`，确保标准用户与提权管理员账户读写同一份黑名单与操作日志。
- [disabler.rs](core-engine/src/disabler.rs) 通过 `Win32_Globalization::MultiByteToWideChar`（`CP_OEMCP` / `CP_ACP`）正确解码中文 Windows 下 `schtasks.exe` 与 `sc.exe` 的报错文本，并通过 `resolve_registry_value` 在精确查找未命中时按 `trim()` 忽略大小写回退匹配真实的注册表键名，兼容诸如 `Autodesk Genuine Service `、`NVIDIA Broadcast ` 等带尾随空格键值。

</details>

<details>
<summary><b>📌 细节 4：Windows 11 实时系统托盘映射与 4 级启动项关联（<code>tray.rs</code>）</b></summary>

[tray.rs](src-tauri/src/tray.rs) 通过注册表与 Win32 进程快照交叉关联实现“所见即所得”的托盘视图：
1. 读取 `HKCU\Control Panel\NotifyIconSettings` 各子项 `ExecutablePath`、`InitialTooltip`、`IsPromoted`，并将 `{GUID}\...` KnownFolder 前缀（如 `{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}` → `ProgramFiles(x86)`）展开为真实磁盘路径。
2. 调用 `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)` + `QueryFullProcessImageNameW` 获取当前所有活跃进程的完整路径与 PID 列表，与托盘记录求交集，精准过滤出此时此刻仍在托盘区运行的应用。
3. 通过 4 级启发式策略关联全量自启项：**① 精确 `.exe` / 命令行匹配** → **② Copilot / UWP 包桥接**（如将 `copilotapp.exe` 精准关联至 UWP `Microsoft.MicrosoftOfficeHub` 自启任务） → **③ 同专有安装目录关联** → **④ 进程名/显示名模糊匹配**。
4. 点击「退出托盘」时仅针对用户确认的非受保护托盘路径全部活跃 PID 执行 `TerminateProcess`，自动跳过 `explorer.exe`、`SecurityHealthSystray.exe` 等系统关键进程。

</details>

---

## 🛠️ 本地编译与测试

### 环境要求
- Windows 10 / 11（系统内置 WebView2）
- [Rust 工具链](https://rustup.rs/)（`1.80+`）
- [Node.js](https://nodejs.org/)（`20+`）与 `pnpm`

### 从源码构建

```powershell
# 1. 克隆仓库
git clone https://github.com/Caltsic/littleStartupManagement.git
cd littleStartupManagement

# 2. 自动下载微软官方 Autoruns.zip 并生成双架构 Sidecar
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\fetch-sidecar.ps1

# 3. 安装前端依赖
pnpm install

# 4. 编译 Release 版 CleanerGuard.exe 并同步至 Sidecar 目录
cargo build --release -p core-engine --bin CleanerGuard
Copy-Item .\target\release\CleanerGuard.exe .\src-tauri\binaries\CleanerGuard-x86_64-pc-windows-msvc.exe -Force

# 5. 运行开发模式 或 打包正式版（生成 exe / NSIS / MSI）
pnpm tauri dev
pnpm tauri build
```

### 运行测试

```powershell
pnpm build
cargo test --workspace -- --nocapture
```

---

## ❓ 常见问题

<details>
<summary><b>Q1：为什么首次修改系统服务或注册守护任务时提示需要管理员权限？</b></summary>

`HKCU` 用户级启动项与商店应用在标准用户权限下即可直接修改；但 `HKLM` 全局注册表、Windows 服务（`sc.exe`）、系统计划任务（`schtasks.exe`）及注册高权限开机守护任务受 Windows UAC 保护。点击界面提示条或顶部 **「标准权限 · 点击提权」** 即可一键以管理员身份重启。

</details>

<details>
<summary><b>Q2：为什么默认隐藏了微软官方组件和内核驱动？</b></summary>

一台正常 Windows 电脑通常包含 600+ 微软签名组件和 800+ `.sys` 内核驱动。禁用内核驱动极易导致蓝屏或硬件失效，因此程序默认将驱动锁定为 `受保护` 并折叠隐藏，让普通用户专注于真正影响开机速度的第三方应用与后台进程。如有需要，可在搜索栏右侧手动关闭对应过滤开关。

</details>

<details>
<summary><b>Q3：禁用后的启动项还能用原版 Sysinternals Autoruns 或任务管理器看到吗？</b></summary>

可以。StartupCleaner 严格遵守 `AutorunsDisabled` 子键/隐藏目录规范，恢复时也会同步复位任务管理器的 `StartupApproved` 状态，两者完全兼容。

</details>

---

## 📄 开源协议与致谢

- 本项目源码基于 [MIT License](LICENSE) 开源，更新记录见 [CHANGELOG.md](CHANGELOG.md)。
- 底层扫描引擎由微软 Sysinternals [Autoruns (`autorunsc`)](https://learn.microsoft.com/sysinternals/downloads/autoruns) 提供，该组件版权归 Microsoft Corporation 所有，受 Sysinternals 软件许可条款约束。
- 欢迎通过 [GitHub Issues](https://github.com/Caltsic/littleStartupManagement/issues) 提交问题反馈或功能建议。
