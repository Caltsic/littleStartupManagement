# StartupCleaner (littleStartupManagement)

> 基于微软 Sysinternals `autorunsc` 打造的高颜值、极度轻量、无损可逆的 Windows 启动项管理与防复活工具。  
> 技术栈：**Tauri v2 + Rust (Cargo Workspace) + React 19 + TypeScript + Tailwind CSS v4**

---

## 核心理念与特点

传统的启动项管理要么界面简陋晦涩、要么在后台常驻托盘吃内存、要么直接暴力删除注册表项导致难以恢复。**StartupCleaner** 遵循以下设计原则：

1. **权威底层，不重复造轮子**：底层通过 Tauri Sidecar 静默调用微软官方 Sysinternals `autorunsc`（支持 `x86_64` 与 `aarch64`），结合注册表补充扫描现代 Windows 商店应用（UWP `StartupTask`），保证全量无遗漏。
2. **极度降噪，辅助快速决策**：
   - 默认分离 **「应用程序」**（开机自启 Run/启动目录 + 商店应用）与 **「后台进程与服务」**（计划任务 + 后台服务 + 系统驱动）。
   - 默认隐藏已验证的微软官方组件与内核 `.sys` 驱动，并提供 **残留失效 / 建议关闭 / 更新遥测 / 建议保留** 智能分析标签。
   - 支持 **首字母 A–Z / 中文索引**、5 种排序模式、**按厂商分组折叠** 与 **列表 / 卡片双视图**。
3. **无损禁用 + 全量撤销安全网**：兼容原版 Autoruns 与 Windows 任务管理器机制，不破坏原有注册表/文件数据；每次修改前均将原始状态原子落盘至 `%LOCALAPPDATA%\StartupCleaner\undo_history.json`，支持随时一键回滚。
4. **平时零驻留，开机毫秒级防复活**：主程序从不开机自启；仅在开启「防复活守护」时注册一条 `AtLogOn + HighestAvailable` 的 Windows 计划任务，在登录时静默拉起 **322 KB** 的独立 Rust 巡检器 `CleanerGuard.exe`，直检黑名单压制更新后复活的启动项，数十毫秒内自动退出。

---

## 主要功能

| 模块 | 功能说明 |
| :--- | :--- |
| **双模式扫描** | 支持 **极速扫描**（`-a lts`：Logon / Tasks / Services）与 **深度扫描**（`-a *`：全量自启扩展点），自动补充 UWP `SystemAppData` 启动项 |
| **应用与进程分离** | 顶部主视图切换 **应用程序 / 后台进程与服务 / 全部**，默认直达常用自启应用 |
| **智能清理建议** | 自动标注 `残留失效 · 建议关闭`（目标文件丢失）、`建议关闭`（第三方自动更新/遥测/启动器）、`按需自选`、`建议保留`（安全/输入法/核心硬件伴侣） |
| **检索与分组** | 实时全文检索、**A–Z / 中文 / `#` 首字母索引栏**、5 种排序方式、**按厂商分组折叠**、已启用/已禁用/黑名单状态筛选 |
| **无损开关与保护锁** | 锁定保护内核驱动及 `Winlogon\Shell`、`UserInit`、`SafeBoot` 等关键入口；标准权限可先修改用户级项，遇系统级项支持一键 UAC 提权重启 |
| **撤销历史抽屉** | 记录每次手动禁用/恢复及 `CleanerGuard` 自动拦截记录，支持单条一键回滚还原 |
| **防复活守护面板** | 一键注册/注销 `\StartupCleanerGuard` 计划任务，管理防复活黑名单，支持立即执行一次巡检并查看耗时与拦截报告 |
| **现代 Fluent 界面** | 支持浅色 / 深色模式切换、Win32 原生高清 `.exe` 图标提取、一键在资源管理器定位文件 |

---

## 架构与技术细节

### 1. Cargo Workspace 结构

```text
├── core-engine/                 # 共享核心引擎（GUI 与守护进程共用）
│   └── src/
│       ├── models.rs            # 强类型模型、分类映射、风险保护与智能推荐规则
│       ├── storage.rs           # 原子 JSON 持久化 (undo_history / blacklist / guard_log)
│       ├── disabler.rs          # 兼容 Autoruns 的无损禁用、恢复、撤销与快速复活直检
│       ├── guard_task.rs        # \StartupCleanerGuard XML 计划任务管理与巡检逻辑
│       └── guard_cli.rs         # CleanerGuard.exe 入口 (#![windows_subsystem = "windows"])
├── src-tauri/                   # Tauri v2 后端
│   ├── capabilities/            # Tauri v2 Sidecar 权限白名单
│   ├── binaries/                # Sidecar 二进制 (由 scripts/fetch-sidecar.ps1 拉取)
│   └── src/
│       ├── scanner.rs           # Sidecar 静默调用、UTF-16 流解码、CSV 解析与 UWP 枚举
│       ├── icon.rs              # Win32 SHGetFileInfoW + GetDIBits 图标提取与缓存
│       ├── privilege.rs         # TokenElevation 权限检测、ShellExecuteW("runas") 提权
│       └── lib.rs               # 暴露 13 个异步/同步 IPC 命令
├── src/                         # React 19 + TypeScript + Tailwind CSS v4 前端
└── scripts/
    └── fetch-sidecar.ps1        # 自动下载微软官方 Autoruns.zip 并配置双架构 Sidecar
```

```mermaid
flowchart LR
    UI["src/ (React + Tailwind v4)"] <-->|"Tauri IPC"| Backend["src-tauri/ (Scanner & Icon)"]
    Backend -->|"spawn + raw_out"| Autorunsc["autorunsc Sidecar"]
    Backend --> Engine["core-engine/ (Disabler & Storage)"]
    Guard["CleanerGuard.exe (322 KB)"] --> Engine
    Task["Windows 计划任务 (AtLogOn / HighestAvailable)"] -->|"--data-dir"| Guard
```

### 2. 关键底层实现细节

- **修复 `tauri-plugin-shell` 对 UTF-16 LE 字节流的破坏**：
  - `autorunsc` 在 Windows 下以 UTF-16 LE（带 `0xFF 0xFE` BOM）输出 CSV。实测 `tauri_plugin_shell::Command::output()` 即使设置了 `.set_raw_out(true)`，仍会在每 8 KB `Stdout` 分块末尾追加单个 `0x0A` 字节，导致后续 UTF-16 双字节对齐错位乱码。
  - [scanner.rs](src-tauri/src/scanner.rs) 改用 `.spawn()` 监听 `CommandEvent::Stdout` 逐块无缝拼接原始 `Vec<u8>`，再根据 BOM（UTF-16 LE/BE、UTF-8）与无 BOM 启发式探测安全转码，确保数千条记录零错位解析。
- **`autorunsc -a` 多分类语法与 UWP 补充**：
  - 极速扫描采用 `-accepteula -nobanner -c -s -a lts`（Sysinternals `-a` 要求字母无逗号连续拼接）。
  - 同时补充读取 `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData` 与 `Repository\Packages`，补齐传统 `autorunsc` 对 UWP 商店应用的扫描盲区。
- **Win32 原生图标提取与 GDI 兼容修复**（[icon.rs](src-tauri/src/icon.rs)）：
  - 使用 `SHGetFileInfoW` + `GetIconInfo` + `GetDIBits` 在内存中将目标程序图标转为 PNG Data URL，配合全局缓存避免对 `svchost.exe` 等宿主重复提取。
  - 查询位图尺寸时显式将 `biBitCount` 置 `0`，并针对旧版 24 位无 Alpha 通道图标读取 `hbmMask` 重建透明像素，同时通过 RAII 守卫释放 `HICON`、`HBITMAP`、`HDC` 与线程 COM 状态。
- **全类型无损禁用与恢复对照**（[disabler.rs](core-engine/src/disabler.rs)）：

| 类型 | 禁用方式（无损） | 恢复 / 撤销方式 |
| :--- | :--- | :--- |
| **注册表 Run 键** | 读取原始 `RegValue` 并移入同级 `AutorunsDisabled` 子键 | 移回原键（必要时由备份原始字节重建）并同步重置 `StartupApproved` 标志位 |
| **启动文件夹** | 创建带 `FILE_ATTRIBUTE_HIDDEN` 属性的同级 `AutorunsDisabled` 目录并移入文件 | 移回启动目录并同步恢复 `StartupApproved\StartupFolder` 状态 |
| **计划任务** | 静默执行 `schtasks.exe /Change /TN "<Name>" /DISABLE` | 静默执行 `schtasks.exe /Change /TN "<Name>" /ENABLE` |
| **Windows 服务** | 备份 `Start` 与 `DelayedAutostart`，通过 `sc.exe` 设为 `demand`（手动） | 精确还原为原先的 `auto` / `delayed-auto` / `demand` |
| **UWP 商店应用** | 备份 `SystemAppData` 下 `State` 原值，置为 `1`（Disabled） | 还原为启用状态（`2` / 原 `State`） |

- **极速免驻留防复活守护**（[guard_task.rs](core-engine/src/guard_task.rs) & [guard_cli.rs](core-engine/src/guard_cli.rs)）：
  - `CleanerGuard.exe` Release 编译体积仅 **330,240 bytes（~322.5 KB）**，启用 `windows_subsystem = "windows"` 零弹窗。
  - 开机巡检直接按黑名单类型直查注册表键值、启动目录文件、`sc`/`schtasks` 状态（无需重启 `autorunsc`），实机耗时 **10~20 ms** 级完成拦截并写回 `guard_log.json`。
  - 计划任务命令行显式传入 `--data-dir "<AppDataPath>"`，彻底规避标准用户与管理员账户在 UAC 提权场景下的目录分裂问题。

---

## 本地编译与运行

### 环境要求
- Windows 10 / Windows 11（依赖系统内置 WebView2）
- Rust Toolchain（`1.80+`）
- Node.js（`20+`）与 `pnpm`

### 构建步骤

```powershell
# 1. 克隆仓库
git clone https://github.com/Caltsic/littleStartupManagement.git
cd littleStartupManagement

# 2. 下载官方 Sysinternals autorunsc 双架构 Sidecar
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\fetch-sidecar.ps1

# 3. 安装前端依赖
pnpm install

# 4. 编译 Release 版 CleanerGuard.exe 并同步至 Sidecar 目录
cargo build --release -p core-engine --bin CleanerGuard
Copy-Item .\target\release\CleanerGuard.exe .\src-tauri\binaries\CleanerGuard-x86_64-pc-windows-msvc.exe -Force

# 5. 运行开发模式 或 打包 Release 安装包
pnpm tauri dev
# 或打包正式版（生成 exe / nsis / msi）
pnpm tauri build
```

### 运行测试

```powershell
pnpm build
cargo test --workspace -- --nocapture
```

---

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。  
第三方组件 `autorunsc` 归属 Microsoft Corporation，由用户或构建脚本从微软 Sysinternals 官方通道按 [Sysinternals 软件许可条款](https://learn.microsoft.com/sysinternals/license-terms) 获取与使用。
