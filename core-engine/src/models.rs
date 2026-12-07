use serde::{Deserialize, Serialize};

/// High-level grouping separating user-facing applications from headless background processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemGroup {
    App,
    Process,
}

/// Normalized startup item categories displayed in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupCategory {
    BootLogon,
    ScheduledTask,
    Service,
    Driver,
    StoreApp,
    Other,
}

impl StartupCategory {
    /// Returns the localized Chinese display label for the category.
    pub fn label_zh(&self) -> &'static str {
        match self {
            Self::BootLogon => "开机自启",
            Self::ScheduledTask => "计划任务",
            Self::Service => "后台服务",
            Self::Driver => "系统驱动",
            Self::StoreApp => "商店应用",
            Self::Other => "其他组件",
        }
    }

    /// Splits startup items into user-facing apps vs background processes/services.
    pub fn group(&self) -> ItemGroup {
        match self {
            Self::BootLogon | Self::StoreApp => ItemGroup::App,
            Self::ScheduledTask | Self::Service | Self::Driver | Self::Other => ItemGroup::Process,
        }
    }

    /// Maps raw Autorunsc `Category` and `Entry Location` strings into a user-friendly category.
    pub fn classify(raw_category: &str, entry_location: &str) -> Self {
        let cat = raw_category.trim().to_ascii_lowercase();
        let loc = entry_location.trim().to_ascii_lowercase();

        if cat == "drivers" {
            return Self::Driver;
        }

        if loc.contains("systemappdata") || cat.contains("appx") || cat.contains("store") {
            return Self::StoreApp;
        }

        if cat == "services" || loc.contains(r"\services") {
            return Self::Service;
        }

        if cat == "tasks"
            || cat.contains("scheduled task")
            || cat.contains("scheduled tasks")
            || loc == "task scheduler"
            || (loc.starts_with('\\') && !loc.starts_with(r"\\"))
        {
            return Self::ScheduledTask;
        }

        if cat == "logon"
            || cat == "winlogon"
            || loc.contains(r"\run")
            || loc.contains(r"\startup")
            || loc.contains("startupapproved")
        {
            return Self::BootLogon;
        }

        Self::Other
    }
}

/// Risk level & safety classification for disabling an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Caution,
    High,
    SystemProtected,
}

/// Actionable cleanup recommendation to help users decide what to disable quickly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupAdvice {
    DisableOrphaned,
    DisableRecommended,
    Optional,
    KeepRecommended,
}

/// Returns `true` when a Scheduled Task path belongs to Windows built-in OS folders.
pub fn is_windows_system_task_path(task_name: &str) -> bool {
    let lower = task_name.trim().to_ascii_lowercase();
    lower.starts_with(r"\microsoft\windows\")
        || lower.starts_with(r"\microsoft\windows defender\")
        || lower.starts_with(r"\microsoft\xblgamesave\")
}

/// Returns `true` when a Scheduled Task path lives under Windows `SYSTEM` / TrustedInstaller
/// locked namespaces that even Administrators cannot toggle via `schtasks`.
pub fn is_system_locked_task_path(task_name: &str) -> bool {
    let lower = task_name.trim().to_ascii_lowercase();
    const LOCKED_PREFIXES: &[&str] = &[
        r"\microsoft\windows\updateorchestrator\",
        r"\microsoft\windows\windowsupdate\",
        r"\microsoft\windows\waasmedic\",
        r"\microsoft\windows\servicing\",
        r"\microsoft\windows\windows defender\",
        r"\microsoft\windows\exploitguard\",
        r"\microsoft\windows\bitlocker\",
        r"\microsoft\windows\tpm\",
        r"\microsoft\windows\systemrestore\",
        r"\microsoft\windows\flighting\",
    ];
    LOCKED_PREFIXES.iter().any(|p| lower.starts_with(p))
}

/// Evaluates whether a startup entry can be safely disabled and why.
pub fn assess_risk(
    category: StartupCategory,
    entry_location: &str,
    name: &str,
    is_verified_microsoft: bool,
) -> (RiskLevel, Option<String>, bool) {
    let loc = entry_location.trim().to_ascii_lowercase();

    if category == StartupCategory::Driver {
        return (
            RiskLevel::SystemProtected,
            Some("内核驱动禁用可能导致蓝屏或硬件失效".to_string()),
            false,
        );
    }

    if loc.contains(r"\winlogon\shell")
        || loc.contains(r"\winlogon\userinit")
        || loc.contains(r"\winlogon\vmapplet")
        || loc.contains(r"\safeboot\alternateshell")
        || loc.contains(r"\rdpwd\startupprograms")
        || loc.contains(r"\windows\iconservicelib")
    {
        return (
            RiskLevel::SystemProtected,
            Some("Windows 登录核心组件，已锁定保护".to_string()),
            false,
        );
    }

    if loc.contains(r"\active setup\installed components") {
        return (
            RiskLevel::High,
            Some("系统初始化组件，暂不支持一键修改".to_string()),
            false,
        );
    }

    if category == StartupCategory::Other {
        return (
            RiskLevel::Caution,
            Some("深度扩展项，建议仅观察".to_string()),
            false,
        );
    }

    if category == StartupCategory::ScheduledTask && is_system_locked_task_path(name) {
        return (
            RiskLevel::SystemProtected,
            Some("Windows 核心系统计划任务，受 SYSTEM 权限锁定保护".to_string()),
            false,
        );
    }

    if category == StartupCategory::Service {
        if is_verified_microsoft {
            return (
                RiskLevel::Caution,
                Some("微软系统服务，禁用将改为手动启动".to_string()),
                true,
            );
        }
        return (
            RiskLevel::Safe,
            Some("后台服务将无损改为“手动”启动".to_string()),
            true,
        );
    }

    if is_verified_microsoft {
        (
            RiskLevel::Caution,
            Some("微软官方签名组件".to_string()),
            true,
        )
    } else {
        (RiskLevel::Safe, None, true)
    }
}

/// Identifies consumer-facing Microsoft apps (Copilot, OneDrive, Teams, Edge, PowerToys, etc.)
/// so they are NOT hidden by the "Hide system Microsoft components" noise filter.
pub fn is_consumer_microsoft_app(name: &str, entry_location: &str, image_path: &str) -> bool {
    let hay = format!(
        "{} {} {}",
        name.to_ascii_lowercase(),
        entry_location.to_ascii_lowercase(),
        image_path.to_ascii_lowercase()
    );
    const CONSUMER_KEYWORDS: &[&str] = &[
        "copilot",
        "microsoftofficehub",
        "onedrive",
        "teams",
        "powertoys",
        "yourphone",
        "phonelink",
        "xbox",
        "skype",
        "msedge",
        "edgeautolaunch",
        "widgets",
        "clipchamp",
        "todo",
        "whiteboard",
        "onenote",
    ];
    CONSUMER_KEYWORDS.iter().any(|k| hay.contains(k))
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

/// Generates deterministic cleanup advice, signal tags, and plain-language rationale.
#[allow(clippy::too_many_arguments)]
pub fn assess_triage(
    category: StartupCategory,
    _entry_location: &str,
    name: &str,
    description: &str,
    publisher: &str,
    image_path: &str,
    launch_string: &str,
    is_verified_microsoft: bool,
    file_missing: bool,
    risk_level: RiskLevel,
) -> (CleanupAdvice, Vec<String>, Option<String>) {
    if risk_level == RiskLevel::SystemProtected {
        return (
            CleanupAdvice::KeepRecommended,
            vec!["系统核心".to_string()],
            Some("系统核心保护项，不可关闭".to_string()),
        );
    }

    if file_missing {
        return (
            CleanupAdvice::DisableOrphaned,
            vec!["残留失效".to_string()],
            Some("目标程序已不存在，属于软件卸载残留，强烈建议关闭".to_string()),
        );
    }

    let haystack = format!(
        "{} {} {} {} {}",
        name.to_ascii_lowercase(),
        description.to_ascii_lowercase(),
        publisher.to_ascii_lowercase(),
        image_path.to_ascii_lowercase(),
        launch_string.to_ascii_lowercase()
    );

    const SECURITY_IME: &[&str] = &[
        "huorong",
        "sysdiag",
        "defender",
        "securityhealth",
        "kaspersky",
        "eset",
        "bitdefender",
        "malwarebytes",
        "ctfmon",
        "ime",
        "inputmethod",
        "火绒",
        "安全中心",
    ];
    if contains_any(&haystack, SECURITY_IME) {
        return (
            CleanupAdvice::KeepRecommended,
            vec!["安全/输入法".to_string()],
            Some("安全防护或输入法组件，建议保留".to_string()),
        );
    }

    const UPDATERS: &[&str] = &[
        "update",
        "updater",
        "autoupdate",
        "gupdate",
        "edgeupdate",
        "adobeupdate",
        "genuine service",
        "ccxprocess",
        "checkupdate",
        "upgrade",
        "更新",
    ];
    const TELEMETRY: &[&str] = &[
        "telemetry",
        "crash",
        "feedback",
        "ceip",
        "metrics",
        "analytics",
        "reporter",
        "customer experience",
        "诊断",
        "遥测",
    ];

    if !is_verified_microsoft {
        let mut tags = Vec::new();
        if contains_any(&haystack, UPDATERS) {
            tags.push("自动更新".to_string());
        }
        if contains_any(&haystack, TELEMETRY) {
            tags.push("遥测/上报".to_string());
        }
        if !tags.is_empty() {
            return (
                CleanupAdvice::DisableRecommended,
                tags,
                Some("后台自动更新或数据上报组件，关闭不影响主程序手动运行".to_string()),
            );
        }
    }

    const LAUNCHERS_BLOAT: &[&str] = &[
        "steam",
        "epicgames",
        "wegame",
        "battle.net",
        "riot",
        "ea desktop",
        "ubisoft",
        "launcher",
        "discord",
        "wechat",
        "qq",
        "dingtalk",
        "feishu",
        "baidu",
        "wps",
        "spotify",
        "thunder",
        "xunlei",
        "启动器",
    ];
    if !is_verified_microsoft
        && matches!(
            category,
            StartupCategory::BootLogon | StartupCategory::StoreApp | StartupCategory::ScheduledTask
        )
        && contains_any(&haystack, LAUNCHERS_BLOAT)
    {
        return (
            CleanupAdvice::DisableRecommended,
            vec!["常见应用/启动器".to_string()],
            Some("非系统必需的第三方启动项，可按需手动打开以加快开机".to_string()),
        );
    }

    const CORE_HARDWARE: &[&str] = &[
        "realtek",
        "nvidia",
        "nvcontainer",
        "amd",
        "radeon",
        "intel",
        "igfx",
        "synaptics",
        "bluetooth",
    ];
    if contains_any(&haystack, CORE_HARDWARE) {
        return (
            CleanupAdvice::KeepRecommended,
            vec!["硬件/驱动伴侣".to_string()],
            Some("显卡/声卡或硬件驱动伴侣，一般建议保留".to_string()),
        );
    }

    const PERIPHERALS: &[&str] = &[
        "asus",
        "armoury",
        "logi",
        "razer",
        "steelseries",
        "corsair",
        "audio",
        "sound",
        "wlan",
    ];
    if contains_any(&haystack, PERIPHERALS) {
        return (
            CleanupAdvice::Optional,
            vec!["外设控制中心".to_string()],
            Some("外设/主板控制软件，不常调节灯光或宏可关闭".to_string()),
        );
    }

    if is_verified_microsoft {
        return (
            CleanupAdvice::KeepRecommended,
            vec!["微软官方".to_string()],
            Some("已验证的微软官方组件，建议保留".to_string()),
        );
    }

    match category {
        StartupCategory::Service | StartupCategory::ScheduledTask => (
            CleanupAdvice::Optional,
            vec!["第三方后台".to_string()],
            Some("第三方后台任务或服务，可按使用频率决定是否关闭".to_string()),
        ),
        _ => (
            CleanupAdvice::Optional,
            vec!["第三方应用".to_string()],
            Some("普通第三方自启应用，可按日常使用频率决定".to_string()),
        ),
    }
}

/// Scan scope passed to the `autorunsc` sidecar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanMode {
    #[default]
    Fast,
    Deep,
}

/// Strongly typed startup entry shared across scanner, disabler, guard CLI, and frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub category: StartupCategory,
    pub item_group: ItemGroup,
    pub category_label: String,
    pub raw_category: String,
    pub entry_location: String,
    pub description: String,
    pub publisher: String,
    pub signer: String,
    pub is_verified_microsoft: bool,
    pub is_system_microsoft: bool,
    pub file_missing: bool,
    pub image_path: String,
    pub launch_string: String,
    pub icon_base64: Option<String>,
    pub risk_level: RiskLevel,
    pub risk_reason: Option<String>,
    pub can_disable: bool,
    pub in_blacklist: bool,
    pub advice: CleanupAdvice,
    pub advice_reason: Option<String>,
    pub tags: Vec<String>,
}

impl StartupItem {
    /// Generates a deterministic 64-bit FNV-1a hex identifier from entry location and name.
    pub fn compute_id(entry_location: &str, name: &str) -> String {
        let key = format!(
            "{}::{}",
            entry_location.trim().to_ascii_lowercase(),
            name.trim().to_ascii_lowercase()
        );
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in key.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{hash:016x}")
    }
}

/// Live Windows taskbar notification tray application correlated with startup entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayAppItem {
    pub id: String,
    pub display_name: String,
    pub tooltip: String,
    pub process_name: String,
    pub exe_path: String,
    pub pids: Vec<u32>,
    pub is_pinned: bool,
    pub icon_base64: Option<String>,
    pub matched_startup_ids: Vec<String>,
    pub can_terminate: bool,
}

/// Response payload returned by `scan_startup_items`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub items: Vec<StartupItem>,
    pub tray_apps: Vec<TrayAppItem>,
    pub elapsed_ms: u64,
    pub scan_mode: ScanMode,
    pub total_count: usize,
    pub microsoft_count: usize,
    pub driver_count: usize,
    pub blacklist_count: usize,
    pub app_count: usize,
    pub process_count: usize,
    pub orphaned_count: usize,
    pub recommended_disable_count: usize,
}

/// Exact payload required to losslessly restore or re-apply an operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RestorePayload {
    RegistryRun {
        hive: String,
        subkey: String,
        value_name: String,
        reg_type: u32,
        raw_bytes_b64: String,
    },
    StartupFolder {
        folder_path: String,
        file_name: String,
    },
    ScheduledTask {
        task_name: String,
    },
    WindowsService {
        service_name: String,
        original_start: u32,
        original_delayed: u32,
    },
    StoreApp {
        subkey: String,
        original_state: u32,
    },
}

/// Operation direction recorded in undo history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisableAction {
    Disable,
    Restore,
}

/// Persistent transaction record written before/during each state transition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRecord {
    pub record_id: String,
    pub item_id: String,
    pub name: String,
    pub category: StartupCategory,
    pub category_label: String,
    pub entry_location: String,
    pub action: DisableAction,
    pub original_state_label: String,
    pub restore_payload: RestorePayload,
    pub timestamp_unix: u64,
    pub source: String,
    pub reverted: bool,
}

/// Entry persisted in `blacklist.json` for `CleanerGuard.exe` anti-resurrection checks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlacklistEntry {
    pub item_id: String,
    pub name: String,
    pub category: StartupCategory,
    pub entry_location: String,
    pub image_path: String,
    pub publisher: String,
    pub added_at_unix: u64,
}

/// Report saved by `CleanerGuard.exe` after each inspection run.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardRunReport {
    pub timestamp_unix: u64,
    pub elapsed_ms: u64,
    pub checked_count: usize,
    pub blocked_items: Vec<String>,
    pub errors: Vec<String>,
}

/// Current status of the anti-resurrection scheduled task & blacklist.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardStatus {
    pub task_registered: bool,
    pub blacklist_count: usize,
    pub last_run: Option<GuardRunReport>,
    pub guard_exe_path: Option<String>,
    pub data_dir: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_maps_categories_and_groups_accurately() {
        assert_eq!(
            StartupCategory::classify(
                "Logon",
                r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
            ),
            StartupCategory::BootLogon
        );
        assert_eq!(StartupCategory::BootLogon.group(), ItemGroup::App);
        assert_eq!(StartupCategory::StoreApp.group(), ItemGroup::App);
        assert_eq!(StartupCategory::ScheduledTask.group(), ItemGroup::Process);
        assert_eq!(StartupCategory::Service.group(), ItemGroup::Process);
        assert_eq!(StartupCategory::Driver.group(), ItemGroup::Process);
    }

    #[test]
    fn assess_risk_protects_drivers_and_winlogon_core() {
        let (risk, _, can_disable) = assess_risk(
            StartupCategory::Driver,
            r"HKLM\System\CurrentControlSet\Services\1394ohci",
            "1394ohci",
            true,
        );
        assert_eq!(risk, RiskLevel::SystemProtected);
        assert!(!can_disable);

        let (risk, _, can_disable) = assess_risk(
            StartupCategory::BootLogon,
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\Shell",
            "explorer.exe",
            true,
        );
        assert_eq!(risk, RiskLevel::SystemProtected);
        assert!(!can_disable);
    }

    #[test]
    fn assess_triage_identifies_orphaned_updaters_and_security() {
        let (adv, tags, _) = assess_triage(
            StartupCategory::BootLogon,
            r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            "DeadApp",
            "",
            "",
            r"C:\Missing\dead.exe",
            "",
            false,
            true,
            RiskLevel::Safe,
        );
        assert_eq!(adv, CleanupAdvice::DisableOrphaned);
        assert!(tags.iter().any(|t| t == "残留失效"));

        let (adv, tags, _) = assess_triage(
            StartupCategory::Service,
            r"HKLM\System\CurrentControlSet\Services",
            "AdobeUpdateService",
            "Adobe Update",
            "Adobe Inc.",
            r"C:\Program Files\Adobe\updater.exe",
            "",
            false,
            false,
            RiskLevel::Safe,
        );
        assert_eq!(adv, CleanupAdvice::DisableRecommended);
        assert!(tags.iter().any(|t| t == "自动更新"));

        let (adv, tags, _) = assess_triage(
            StartupCategory::BootLogon,
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            "Sysdiag",
            "Huorong Internet Security",
            "Huorong",
            r"C:\Program Files\Huorong\Sysdiag\bin\HipsTray.exe",
            "",
            false,
            false,
            RiskLevel::Safe,
        );
        assert_eq!(adv, CleanupAdvice::KeepRecommended);
        assert!(tags.iter().any(|t| t == "安全/输入法"));
    }

    #[test]
    fn label_zh_returns_expected_labels() {
        assert_eq!(StartupCategory::BootLogon.label_zh(), "开机自启");
        assert_eq!(StartupCategory::ScheduledTask.label_zh(), "计划任务");
        assert_eq!(StartupCategory::Service.label_zh(), "后台服务");
        assert_eq!(StartupCategory::Driver.label_zh(), "系统驱动");
        assert_eq!(StartupCategory::StoreApp.label_zh(), "商店应用");
        assert_eq!(StartupCategory::Other.label_zh(), "其他组件");
    }

    #[test]
    fn compute_id_is_deterministic_and_case_insensitive() {
        let a = StartupItem::compute_id(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "OneDrive",
        );
        let b = StartupItem::compute_id(
            r"hkcu\software\microsoft\windows\currentversion\run",
            "onedrive",
        );
        let c = StartupItem::compute_id(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "Discord",
        );
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 16);
    }

    #[test]
    fn assess_risk_protects_windows_update_orchestrator_tasks() {
        let (risk, reason, can_disable) = assess_risk(
            StartupCategory::ScheduledTask,
            "Task Scheduler",
            r"\Microsoft\Windows\UpdateOrchestrator\USO_UxBroker",
            false,
        );
        assert_eq!(risk, RiskLevel::SystemProtected);
        assert!(!can_disable);
        assert!(reason.is_some());
    }
}
