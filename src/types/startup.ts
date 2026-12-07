export type ItemGroup = "app" | "process";

export type StartupCategory =
  | "boot_logon"
  | "scheduled_task"
  | "service"
  | "driver"
  | "store_app"
  | "other";

export type RiskLevel = "safe" | "caution" | "high" | "system_protected";

export type CleanupAdvice =
  | "disable_orphaned"
  | "disable_recommended"
  | "optional"
  | "keep_recommended";

export type ScanMode = "fast" | "deep";

export type DisableAction = "disable" | "restore";

export interface StartupItem {
  id: string;
  name: string;
  enabled: boolean;
  category: StartupCategory;
  itemGroup: ItemGroup;
  categoryLabel: string;
  rawCategory: string;
  entryLocation: string;
  description: string;
  publisher: string;
  signer: string;
  isVerifiedMicrosoft: boolean;
  isSystemMicrosoft: boolean;
  fileMissing: boolean;
  imagePath: string;
  launchString: string;
  iconBase64: string | null;
  riskLevel: RiskLevel;
  riskReason: string | null;
  canDisable: boolean;
  inBlacklist: boolean;
  advice: CleanupAdvice;
  adviceReason: string | null;
  tags: string[];
}

export interface TrayAppItem {
  id: string;
  displayName: string;
  tooltip: string;
  processName: string;
  exePath: string;
  pids: number[];
  isPinned: boolean;
  iconBase64: string | null;
  matchedStartupIds: string[];
  canTerminate: boolean;
}

export interface ScanSummary {
  items: StartupItem[];
  trayApps: TrayAppItem[];
  elapsedMs: number;
  scanMode: ScanMode;
  totalCount: number;
  microsoftCount: number;
  driverCount: number;
  blacklistCount: number;
  appCount: number;
  processCount: number;
  orphanedCount: number;
  recommendedDisableCount: number;
}

export interface BackupRecord {
  recordId: string;
  itemId: string;
  name: string;
  category: StartupCategory;
  categoryLabel: string;
  entryLocation: string;
  action: DisableAction;
  originalStateLabel: string;
  timestampUnix: number;
  source: string;
  reverted: boolean;
}

export interface BlacklistEntry {
  itemId: string;
  name: string;
  category: StartupCategory;
  entryLocation: string;
  imagePath: string;
  publisher: string;
  addedAtUnix: number;
}

export interface GuardRunReport {
  timestampUnix: number;
  elapsedMs: number;
  checkedCount: number;
  blockedItems: string[];
  errors: string[];
}

export interface GuardStatus {
  taskRegistered: boolean;
  blacklistCount: number;
  lastRun: GuardRunReport | null;
  guardExePath: string | null;
  dataDir: string;
}
