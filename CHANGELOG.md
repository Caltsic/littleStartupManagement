# 更新日志 (Changelog)

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 规范与语义化版本控制。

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
