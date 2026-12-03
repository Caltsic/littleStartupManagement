<div align="center">

<img src="src-tauri/icons/128x128.png" width="88" height="88" alt="StartupCleaner Logo" />

# StartupCleaner

**高颜值、极度轻量、无损可逆的 Windows 启动项管理与防复活工具**

基于微软官方 Sysinternals `autorunsc` 引擎 · 平时零驻留 · 一键无损禁用与撤销

[![Release](https://img.shields.io/github/v/release/Caltsic/littleStartupManagement?style=flat-square&color=2563eb&label=Release)](https://github.com/Caltsic/littleStartupManagement/releases)
[![Tests](https://img.shields.io/badge/Tests-16%2F16%20passing-10b981?style=flat-square&logo=checkmarx)](CHANGELOG.md)
[![Downloads](https://img.shields.io/github/downloads/Caltsic/littleStartupManagement/total?style=flat-square&color=0ea5e9&label=Downloads)](https://github.com/Caltsic/littleStartupManagement/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-amber.svg?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0ea5e9?style=flat-square&logo=windows)](https://github.com/Caltsic/littleStartupManagement/releases)

![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?style=flat-square&logo=tauri&logoColor=black)
![Rust](https://img.shields.io/badge/Rust-Workspace-000000?style=flat-square&logo=rust)
![React 19](https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black)
![Tailwind CSS v4](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white)

[⬇️ 下载最新版](#-快速下载) · [📸 实机画面](#-实机画面预览) · [⚖️ 对比优势](#️-为什么选择-startupcleaner) · [✨ 核心功能](#-核心功能) · [🔧 技术架构](#-技术架构与底层细节) · [🛠️ 本地构建](#️-本地编译与测试) · [❓ 常见问题](#-常见问题)

<br />

<img src="docs/screenshots/hero-light-apps.png" alt="StartupCleaner 主界面 — 应用与进程分离、智能建议与首字母索引" width="100%" />

<sub>▲ 浅色模式主界面：应用与后台进程分离、智能关闭建议标签（残留失效 / 建议关闭 / 建议保留）与 A–Z 快速索引</sub>

</div>

---

## 📸 实机画面预览

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/dark-vendor-cards.png" alt="暗色模式 · 按厂商分组与卡片视图" />
      <br />
      <b>暗色 Fluent 模式 · 按厂商分组 + 卡片视图</b>
      <br />
      <sub>一键聚合同厂商的自启项与后台服务（如 Adobe、ASUS），快速批量排查</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/guard-modal.png" alt="CleanerGuard 防复活静默巡检器" />
      <br />
      <b>零驻留防复活守护（CleanerGuard）</b>
      <br />
      <sub>仅 322 KB 的独立守护程序，注册 AtLogOn 计划任务，开机 11 ms 压制复活项</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="docs/screenshots/undo-drawer.png" alt="变更备份与一键撤销历史抽屉" width="76%" />
      <br />
      <b>完整操作备份与一键撤销抽屉</b>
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
| **扫描范围（Run / 任务 / 服务 / UWP）** | ✅ 全量（基于 `autorunsc` + UWP 补齐） | ⚠️ 仅基础启动项 | ✅ 全量 | ⚠️ 覆盖不全 |
| **应用与后台进程降噪分离** | ✅ 默认分离应用/进程 + 隐藏微软与驱动 | ❌ 混合展示 | ❌ 上千条原始列表 | ⚠️ 仅简单分类 |
| **清理决策辅助（残留/更新/遥测/安全）** | ✅ 自动识别并标注建议 | ❌ 无建议 | ❌ 需专业知识 | ⚠️ 常伴随推广捆绑 |
| **无损禁用 + 随时一键撤销** | ✅ `AutorunsDisabled` + `StartupApproved` + JSON 事务日志 | ⚠️ 仅开关 | ✅ 原生无损（无可视化撤销历史） | ❌ 部分会直接删键 |
| **防止软件更新后复活** | ✅ **322 KB** 开机秒巡检，平时零驻留 | ❌ 无 | ❌ 无 | ⚠️ 需常驻后台服务吃内存 |
| **体积与纯净度** | ✅ ~4.3 MB · 开源零广告 | 系统自带 | ~1.5 MB（无现代 UI） | 数百 MB · 广告弹窗多 |

---

## ✨ 核心功能

- **🔍 权威双模式扫描**
  - **极速扫描**（`-a lts`）：秒级扫描登录自启、计划任务与 Windows 服务，并补充枚举 `HKCU\...\AppModel\SystemAppData` 中的现代 Microsoft Store 应用。
  - **深度扫描**（`-a *`）：扩展至浏览器加载项、Shell 扩展、Winlogon、Image Hijacks 等全量自启点。
- **🎯 智能降噪与快速决策**
  - **应用 / 进程分离**：顶部主视图直接切换 **「应用程序」**、**「后台进程与服务」**、**「全部」**，默认聚焦直观应用。
  - **自动推荐标签**：自动标识 **`残留失效 · 建议关闭`**（文件已丢失）、**`建议关闭`**（第三方自动更新 / 遥测上报 / 游戏启动器）、**`按需自选`**、**`建议保留`**（安全软件 / 输入法 / 显卡声卡驱动伴侣）。
  - **高效检索**：支持 **A–Z / 中文 / `#` 首字母索引**、5 种排序模式、**按厂商分组折叠** 与 **列表 / 卡片双视图**。
- **🛡️ 安全防护与无损机制**
  - **关键入口保护锁**：自动锁定 `.sys` 内核驱动与 `Winlogon\Shell`、`UserInit`、`SafeBoot\AlternateShell` 等系统登录核心项，防止误操作导致蓝屏或无法进桌面。
  - **渐进式 UAC 权限**：默认以标准权限启动即可管理用户级自启项与商店应用；修改 `HKLM`、系统服务、计划任务或注册守护任务遇 `ACCESS_DENIED` 时提供 **一键以管理员身份重启**。
- **🔄 开机静默防复活（CleanerGuard）**
  - 主程序本身**从不**开机自启、**不**驻留系统托盘。
  - 开启防复活后，注册一条 `AtLogOn` + `HighestAvailable` 权限的 Windows 计划任务 `\StartupCleanerGuard`，登录时无黑框拉起 `CleanerGuard.exe`（仅 **322.5 KB**），毫秒级直检黑名单并压制更新复活项后立即退出。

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
│       ├── scanner.rs            # Sidecar 静默调用、UTF-16 解码、CSV 反序列化、UWP 枚举
│       ├── icon.rs               # Win32 SHGetFileInfoW + GetDIBits 图标提取与缓存
│       ├── privilege.rs          # TokenElevation 权限检测与 ShellExecuteW("runas") 提权
│       └── lib.rs                # 暴露 13 个 IPC 命令
├── src/                          # React 19 + TypeScript + Tailwind CSS v4 前端
├── .github/workflows/ci.yml      # Windows CI 自动构建与单元测试
└── scripts/fetch-sidecar.ps1     # 自动下载微软官方 Autoruns.zip 并生成双架构 Sidecar
```

```mermaid
flowchart LR
    UI["src/ (React 19 + Tailwind v4)"] <-->|"Tauri IPC"| Backend["src-tauri/ (Scanner & Icon)"]
    Backend -->|"spawn + raw_out"| Autorunsc["autorunsc Sidecar"]
    Backend --> Engine["core-engine/ (Disabler & Storage)"]
    Guard["CleanerGuard.exe (322 KB)"] --> Engine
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
<summary><b>📌 细节 3：<code>CleanerGuard.exe</code> 秒级直检与 UAC 提权路径防分裂</b></summary>

- `CleanerGuard.exe` 编译为 `#![windows_subsystem = "windows"]`，仅引入最小化 Win32 特性，Release 体积 **330,240 bytes（~322.5 KB）**。
- 开机巡检直接按黑名单类型直查注册表键值、启动目录文件、`sc` / `schtasks` 状态（无需启动耗时的 `autorunsc`），实机单次巡检与拦截耗时仅 **~11 ms**。
- 注册 `\StartupCleanerGuard` 时在 `<Arguments>` 中显式传递 `--data-dir "<AppDataPath>"`，确保标准用户与提权管理员账户读写同一份黑名单与操作日志。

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
