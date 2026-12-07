# 更新日志 (Changelog)

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 规范与语义化版本控制。

## [0.2.0] - 2026-12-07

### 新增 (Added)
- **系统托盘所见即所得（WYSIWYG Live Tray View）**：新增默认首页「当前托盘」视图（`src-tauri/src/tray.rs` + `src/components/TrayView.tsx`），枚举 Windows 11 `HKCU\Control Panel\NotifyIconSettings` 并解析 KnownFolder GUID，与 Win32 实时运行进程快照交集匹配，直观还原任务栏托盘图标与运行状态；绿点标示已关联自启项，支持在托盘卡片内直接 **一键禁用/恢复自启**、**加入防复活黑名单** 或 **安全退出托盘进程**。
- **Quiet Mica 极简侧边栏界面重构**：采用双钻收敛后的 6 分区安静侧边栏布局（`当前托盘` / `建议清理` / `应用程序` / `后台进程` / `防复活守护` / `撤销历史`），列表行默认 1 行克制信息展示 + 渐进式点击展开详情，并支持默认过滤开关折叠与「建议清理」独立视图。
- **UWP / Copilot 商店应用增强**：解析 `AppxManifest.xml` `<DisplayName>` 与本地 PNG 图标，支持 Win11 Copilot（`Microsoft.MicrosoftOfficeHub` / `copilotapp.exe`）精确识别、图标展示及消费级微软应用过滤豁免（不再被「隐藏微软系统组件」误隐藏）。

### 修复与优化 (Fixed)
- **解决同 ID 重复项导致的列表重复渲染问题**：在 `scanner.rs` 新增 `deduplicate_items`，按归一化 `item.id` 对扫描结果及 UWP 合并结果去重（优先保留启用、非缺失路径与带签名项），消除更新复活或同位置同名称项带来的列表重复。
- **修复中文系统 `schtasks.exe` / `sc.exe` 报错乱码与提权失效**：为 `core-engine` 引入 `Win32_Globalization` (`MultiByteToWideChar`)，优先 UTF-16 LE / UTF-8 解析并在回退时以 `CP_OEMCP` / `CP_ACP` 解码控制台字节流，彻底消除 `: ,?` 乱码并恢复 `AccessDenied` 提权引导。
- **保护受 Windows `SYSTEM` / TrustedInstaller 锁定的系统计划任务**：在 `models.rs` 新增 `is_windows_system_task_path` 与 `is_system_locked_task_path`，将 `\Microsoft\Windows\UpdateOrchestrator\`（如 `USO_UxBroker`）等核心任务标记为 `SystemProtected`（`受保护`）并在「建议清理」中排除不可禁用项，同时当管理员身份仍遇权限锁定时给出清晰说明。
- **兼容末尾带空格的注册表 Run 键名**：在 `disabler.rs` 新增 `resolve_registry_value`，当精确查询失败时通过枚举键名 `trim().eq_ignore_ascii_case(...)` 匹配并保留原始键名，修复 `Autodesk Genuine Service `、`NVIDIA Broadcast ` 等带尾随空格键值禁用报 `os error 2` 的问题。

## [0.1.0] - 2026-12-03

### 新增 (Added)
- **底层扫描引擎**：通过 Tauri v2 Sidecar 静默集成微软 Sysinternals `autorunsc`（`x86_64` / `aarch64`），支持极速扫描（`-a lts`）与深度扫描（`-a *`），并补充枚举 `AppModel\SystemAppData` 中的现代 UWP 商店应用启动任务。
- **降噪与智能决策**：
  - 将自启项拆分为 **应用程序**（开机自启 / 商店应用）与 **后台进程与服务**（计划任务 / 后台服务 / 系统驱动），默认直达应用视图。
  - 默认隐藏已验证的微软官方组件与内核 `.sys` 驱动，防止误操作导致蓝屏。
  - 内置智能分析引擎，自动标注 `残留失效 · 建议关闭`、`建议关闭`（自动更新 / 遥测上报 / 常见启动器）、`按需自选`、`建议保留`（安全 / 输入法 / 硬件伴侣）。
  - 支持 **A–Z / 中文 / `#` 首字母索引**、5 种排序模式、**按厂商分组折叠** 与 **列表 / 卡片双视图**。
- **无损禁用与一键撤销**：兼容原版 Autoruns `AutorunsDisabled` 子键/隐藏目录及任务管理器 `StartupApproved` 状态字节；Windows 服务改为 `Manual` 并保留原始延迟启动配置；全量操作写入 `%LOCALAPPDATA%\StartupCleaner\undo_history.json` 支持随时回滚。
- **零驻留防复活守护 (`CleanerGuard.exe`)**：独立编译无控制台窗口巡检程序（Release 体积 **322.5 KB**），支持注册 `AtLogOn + HighestAvailable` 计划任务 `\StartupCleanerGuard`，开机毫秒级压制更新后复活的黑名单项并退出。
- **原生 Win32 体验**：基于 `SHGetFileInfoW` + `GetDIBits` 提取高清应用图标、支持浅色/深色主题切换、自动检测 UAC 权限并提供一键管理员提权重启。

### 修复与优化 (Fixed)
- 修复 `tauri-plugin-shell` `.output()` 在每 8 KB 原始分块后追加 `0x0A` 字节导致 `autorunsc` UTF-16 LE 字节流错位乱码的问题，改用 `.spawn()` 无缝收集原始字节流。
- 修复 `GetDIBits` 查询位图尺寸前 `biBitCount` 未置 `0` 及旧版 24 位图标 `hbmMask` 透明通道丢失问题。
- 为 `CleanerGuard.exe` 计划任务显式注入 `--data-dir` 参数，避免 UAC 提权前后配置文件目录不一致。
