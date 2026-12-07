import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  AlertTriangle,
  AppWindow,
  ArrowUpDown,
  Building2,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Cpu,
  History,
  LayoutPanelLeft,
  Loader2,
  Moon,
  Play,
  Power,
  RefreshCw,
  RotateCcw,
  Search,
  Shield,
  ShieldAlert,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Sun,
  Trash2,
} from "lucide-react";
import {
  getDisplayTitle,
  getInitialBucket,
  StartupRow,
} from "./components/StartupCard";
import { TrayView } from "./components/TrayView";
import type {
  BackupRecord,
  BlacklistEntry,
  CleanupAdvice,
  GuardRunReport,
  GuardStatus,
  ScanMode,
  ScanSummary,
  StartupItem,
  TrayAppItem,
} from "./types/startup";

type NavSection = "tray" | "triage" | "apps" | "processes" | "guard" | "undo";
type SortMode =
  | "advice"
  | "name_asc"
  | "name_desc"
  | "publisher_asc"
  | "enabled_first";

const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("");
const INITIAL_BUCKETS = ["all", ...ALPHABET, "中文", "#"];

const ADVICE_RANK: Record<CleanupAdvice, number> = {
  disable_orphaned: 0,
  disable_recommended: 1,
  optional: 2,
  keep_recommended: 3,
};

function formatTime(unixSecs: number): string {
  if (!unixSecs) return "刚刚";
  return new Date(unixSecs * 1000).toLocaleString("zh-CN", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export default function App() {
  const [darkMode, setDarkMode] = useState<boolean>(() =>
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches,
  );
  const [nav, setNav] = useState<NavSection>("tray");
  const [scanMode, setScanMode] = useState<ScanMode>("fast");

  const [hideSystemMicrosoft, setHideSystemMicrosoft] = useState<boolean>(true);
  const [hideDrivers, setHideDrivers] = useState<boolean>(true);
  const [groupByVendor, setGroupByVendor] = useState<boolean>(false);
  const [showAlphaBar, setShowAlphaBar] = useState<boolean>(false);
  const [collapsedVendors, setCollapsedVendors] = useState<Record<string, boolean>>({});
  const [letterFilter, setLetterFilter] = useState<string>("all");
  const [sortBy, setSortBy] = useState<SortMode>("advice");
  const [searchQuery, setSearchQuery] = useState<string>("");
  const [filterOpen, setFilterOpen] = useState<boolean>(false);

  const [scanning, setScanning] = useState<boolean>(false);
  const [refreshingTray, setRefreshingTray] = useState<boolean>(false);
  const [summary, setSummary] = useState<ScanSummary | null>(null);
  const [trayApps, setTrayApps] = useState<TrayAppItem[]>([]);
  const [busyItemIds, setBusyItemIds] = useState<Record<string, boolean>>({});
  const [busyTrayPaths, setBusyTrayPaths] = useState<Record<string, boolean>>({});
  const [isElevated, setIsElevated] = useState<boolean>(false);

  const [undoHistory, setUndoHistory] = useState<BackupRecord[]>([]);
  const [busyUndoId, setBusyUndoId] = useState<string | null>(null);

  const [guardStatus, setGuardStatus] = useState<GuardStatus | null>(null);
  const [blacklist, setBlacklist] = useState<BlacklistEntry[]>([]);
  const [busyGuardTask, setBusyGuardTask] = useState<boolean>(false);
  const [runningSweep, setRunningSweep] = useState<boolean>(false);
  const [lastSweepReport, setLastSweepReport] = useState<GuardRunReport | null>(null);

  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [needsElevationPrompt, setNeedsElevationPrompt] = useState<boolean>(false);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const autoScannedRef = useRef(false);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", darkMode);
  }, [darkMode]);

  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
  }, []);

  useEffect(() => {
    if (!toastMsg) return;
    const timer = window.setTimeout(() => setToastMsg(null), 3200);
    return () => window.clearTimeout(timer);
  }, [toastMsg]);

  const refreshMetadata = useCallback(async () => {
    try {
      const [elevated, history, bl, guard] = await Promise.all([
        invoke<boolean>("get_privilege_status"),
        invoke<BackupRecord[]>("get_undo_history"),
        invoke<BlacklistEntry[]>("get_blacklist"),
        invoke<GuardStatus>("get_guard_status"),
      ]);
      setIsElevated(elevated);
      setUndoHistory(history);
      setBlacklist(bl);
      setGuardStatus(guard);
    } catch {
      // Ignore outside Tauri runtime
    }
  }, []);

  const handleBackendError = useCallback((err: unknown) => {
    const raw = typeof err === "string" ? err : String(err);
    if (raw.includes("ACCESS_DENIED")) {
      setNeedsElevationPrompt(true);
      setErrorMsg(raw.replace("ACCESS_DENIED:", "").trim());
    } else {
      setNeedsElevationPrompt(false);
      setErrorMsg(raw);
    }
  }, []);

  const handleScan = useCallback(
    async (modeOverride?: ScanMode) => {
      const activeMode = modeOverride ?? scanMode;
      setScanning(true);
      setErrorMsg(null);
      setNeedsElevationPrompt(false);
      try {
        const result = await invoke<ScanSummary>("scan_startup_items", {
          mode: activeMode,
        });
        setSummary(result);
        setTrayApps(result.trayApps ?? []);
        await refreshMetadata();
      } catch (err) {
        handleBackendError(err);
      } finally {
        setScanning(false);
      }
    },
    [scanMode, refreshMetadata, handleBackendError],
  );

  useEffect(() => {
    refreshMetadata();
    if (!autoScannedRef.current) {
      autoScannedRef.current = true;
      handleScan("fast");
    }
  }, [refreshMetadata, handleScan]);

  async function handleRefreshTray() {
    setRefreshingTray(true);
    try {
      const next = await invoke<TrayAppItem[]>("get_live_tray_apps", {
        startupItems: summary?.items ?? null,
      });
      setTrayApps(next);
      showToast(`已刷新当前托盘，检测到 ${next.length} 个运行中托盘应用`);
    } catch (err) {
      handleBackendError(err);
    } finally {
      setRefreshingTray(false);
    }
  }

  async function handleTerminateTray(tray: TrayAppItem) {
    setBusyTrayPaths((prev) => ({ ...prev, [tray.exePath]: true }));
    setErrorMsg(null);
    setNeedsElevationPrompt(false);
    try {
      const count = await invoke<number>("terminate_tray_process", {
        exePath: tray.exePath,
      });
      setTrayApps((prev) => prev.filter((t) => t.id !== tray.id));
      showToast(`已退出托盘应用「${tray.displayName}」（结束 ${count} 个进程）`);
    } catch (err) {
      handleBackendError(err);
    } finally {
      setBusyTrayPaths((prev) => ({ ...prev, [tray.exePath]: false }));
    }
  }

  async function handleToggleEnabled(item: StartupItem) {
    const targetEnable = !item.enabled;
    setBusyItemIds((prev) => ({ ...prev, [item.id]: true }));
    setErrorMsg(null);
    setNeedsElevationPrompt(false);

    try {
      await invoke<BackupRecord>("toggle_startup_item", {
        item,
        enable: targetEnable,
      });

      setSummary((prev) => {
        if (!prev) return prev;
        return {
          ...prev,
          items: prev.items.map((it) =>
            it.id === item.id ? { ...it, enabled: targetEnable } : it,
          ),
        };
      });

      const history = await invoke<BackupRecord[]>("get_undo_history");
      setUndoHistory(history);
      showToast(
        targetEnable
          ? `已恢复开机自启「${getDisplayTitle(item)}」`
          : `已无损禁用「${getDisplayTitle(item)}」（状态已备份）`,
      );
    } catch (err) {
      handleBackendError(err);
    } finally {
      setBusyItemIds((prev) => ({ ...prev, [item.id]: false }));
    }
  }

  async function handleToggleBlacklist(item: StartupItem) {
    const nextPinned = !item.inBlacklist;
    setBusyItemIds((prev) => ({ ...prev, [item.id]: true }));
    setErrorMsg(null);
    setNeedsElevationPrompt(false);

    try {
      let nowEnabled = item.enabled;
      if (nextPinned && item.enabled) {
        await invoke<BackupRecord>("toggle_startup_item", {
          item,
          enable: false,
        });
        nowEnabled = false;
      }

      const updatedBlacklist = await invoke<BlacklistEntry[]>(
        "toggle_blacklist_item",
        {
          item,
          pinned: nextPinned,
        },
      );
      setBlacklist(updatedBlacklist);

      setSummary((prev) => {
        if (!prev) return prev;
        return {
          ...prev,
          blacklistCount: updatedBlacklist.length,
          items: prev.items.map((it) =>
            it.id === item.id
              ? { ...it, inBlacklist: nextPinned, enabled: nowEnabled }
              : it,
          ),
        };
      });

      await refreshMetadata();
      showToast(
        nextPinned
          ? `已将「${getDisplayTitle(item)}」加入防复活黑名单`
          : `已将「${getDisplayTitle(item)}」移出防复活黑名单`,
      );
    } catch (err) {
      handleBackendError(err);
    } finally {
      setBusyItemIds((prev) => ({ ...prev, [item.id]: false }));
    }
  }

  async function handleRemoveBlacklistEntry(entry: BlacklistEntry) {
    try {
      const updated = await invoke<BlacklistEntry[]>("toggle_blacklist_item", {
        item: {
          id: entry.itemId,
          name: entry.name,
          enabled: false,
          category: entry.category,
          itemGroup:
            entry.category === "boot_logon" || entry.category === "store_app"
              ? "app"
              : "process",
          categoryLabel: "",
          rawCategory: "",
          entryLocation: entry.entryLocation,
          description: "",
          publisher: entry.publisher,
          signer: "",
          isVerifiedMicrosoft: false,
          isSystemMicrosoft: false,
          fileMissing: false,
          imagePath: entry.imagePath,
          launchString: "",
          iconBase64: null,
          riskLevel: "safe",
          riskReason: null,
          canDisable: true,
          inBlacklist: true,
          advice: "optional",
          adviceReason: null,
          tags: [],
        } satisfies StartupItem,
        pinned: false,
      });
      setBlacklist(updated);
      setSummary((prev) => {
        if (!prev) return prev;
        return {
          ...prev,
          blacklistCount: updated.length,
          items: prev.items.map((it) =>
            it.id === entry.itemId ? { ...it, inBlacklist: false } : it,
          ),
        };
      });
      const guard = await invoke<GuardStatus>("get_guard_status");
      setGuardStatus(guard);
      showToast(`已移除「${entry.name}」`);
    } catch (err) {
      handleBackendError(err);
    }
  }

  async function handleUndo(recordId: string) {
    setBusyUndoId(recordId);
    setErrorMsg(null);
    setNeedsElevationPrompt(false);
    try {
      const target = undoHistory.find((r) => r.recordId === recordId);
      const updated = await invoke<BackupRecord[]>("undo_backup_record", {
        recordId,
      });
      setUndoHistory(updated);

      if (target) {
        const revertedEnabled = target.action === "disable";
        setSummary((prev) => {
          if (!prev) return prev;
          return {
            ...prev,
            items: prev.items.map((it) =>
              it.id === target.itemId ? { ...it, enabled: revertedEnabled } : it,
            ),
          };
        });
        showToast(`已撤销对「${target.name}」的更改`);
      }
    } catch (err) {
      handleBackendError(err);
    } finally {
      setBusyUndoId(null);
    }
  }

  async function handleClearUndo() {
    try {
      await invoke("clear_undo_history");
      setUndoHistory([]);
      showToast("已清空操作备份日志");
    } catch (err) {
      handleBackendError(err);
    }
  }

  async function handleToggleGuardTask(enable: boolean) {
    setBusyGuardTask(true);
    setErrorMsg(null);
    setNeedsElevationPrompt(false);
    try {
      const next = await invoke<GuardStatus>("set_guard_enabled", { enable });
      setGuardStatus(next);
      showToast(
        enable
          ? "已注册 \\StartupCleanerGuard 开机免 UAC 守护任务"
          : "已注销开机防复活守护任务",
      );
    } catch (err) {
      handleBackendError(err);
    } finally {
      setBusyGuardTask(false);
    }
  }

  async function handleRunSweepNow() {
    setRunningSweep(true);
    setErrorMsg(null);
    try {
      const report = await invoke<GuardRunReport>("run_guard_now");
      setLastSweepReport(report);
      await refreshMetadata();
      showToast(
        `巡检完成（耗时 ${report.elapsedMs} ms）：检查 ${report.checkedCount} 项，拦截 ${report.blockedItems.length} 项`,
      );
    } catch (err) {
      handleBackendError(err);
    } finally {
      setRunningSweep(false);
    }
  }

  async function handleRelaunchAsAdmin() {
    try {
      await invoke("relaunch_as_admin");
    } catch (err) {
      setErrorMsg(typeof err === "string" ? err : String(err));
    }
  }

  async function handleRevealPath(path: string) {
    try {
      await invoke("reveal_in_explorer", { path });
    } catch (err) {
      showToast(typeof err === "string" ? err : String(err));
    }
  }

  // Noise-filtered pool (Microsoft OS system components + kernel drivers)
  const cleanItems = useMemo<StartupItem[]>(() => {
    if (!summary) return [];
    return summary.items.filter((item) => {
      if (hideDrivers && item.category === "driver") return false;
      if (hideSystemMicrosoft && item.isSystemMicrosoft) return false;
      return true;
    });
  }, [summary, hideSystemMicrosoft, hideDrivers]);

  // Section counts
  const navCounts = useMemo(() => {
    const triage = cleanItems.filter(
      (i) =>
        i.enabled &&
        i.canDisable &&
        (i.advice === "disable_orphaned" || i.advice === "disable_recommended"),
    ).length;
    const apps = cleanItems.filter((i) => i.itemGroup === "app").length;
    const processes = cleanItems.filter((i) => i.itemGroup === "process").length;
    return {
      tray: trayApps.length,
      triage,
      apps,
      processes,
      guard: blacklist.length,
      undo: undoHistory.filter((r) => !r.reverted).length,
    };
  }, [cleanItems, trayApps.length, blacklist.length, undoHistory]);

  // Scoped items for list sections
  const preLetterItems = useMemo(() => {
    if (nav !== "triage" && nav !== "apps" && nav !== "processes") return [];
    const q = searchQuery.trim().toLowerCase();

    return cleanItems.filter((item) => {
      if (nav === "triage") {
        if (
          !item.canDisable ||
          (item.advice !== "disable_orphaned" &&
            item.advice !== "disable_recommended")
        ) {
          return false;
        }
      } else if (nav === "apps" && item.itemGroup !== "app") {
        return false;
      } else if (nav === "processes" && item.itemGroup !== "process") {
        return false;
      }

      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.publisher.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        item.imagePath.toLowerCase().includes(q) ||
        item.entryLocation.toLowerCase().includes(q) ||
        item.launchString.toLowerCase().includes(q) ||
        item.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [cleanItems, nav, searchQuery]);

  const filteredTrayApps = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return trayApps;
    return trayApps.filter(
      (t) =>
        t.displayName.toLowerCase().includes(q) ||
        t.processName.toLowerCase().includes(q) ||
        t.exePath.toLowerCase().includes(q),
    );
  }, [trayApps, searchQuery]);

  const letterCounts = useMemo(() => {
    const map: Record<string, number> = { all: preLetterItems.length };
    for (const item of preLetterItems) {
      const bucket = getInitialBucket(item);
      map[bucket] = (map[bucket] ?? 0) + 1;
    }
    return map;
  }, [preLetterItems]);

  const displayedItems = useMemo(() => {
    const list =
      letterFilter === "all"
        ? [...preLetterItems]
        : preLetterItems.filter((it) => getInitialBucket(it) === letterFilter);

    list.sort((a, b) => {
      const nameA = getDisplayTitle(a);
      const nameB = getDisplayTitle(b);

      switch (sortBy) {
        case "name_asc":
          return nameA.localeCompare(nameB, "zh-Hans-CN", {
            sensitivity: "base",
          });
        case "name_desc":
          return nameB.localeCompare(nameA, "zh-Hans-CN", {
            sensitivity: "base",
          });
        case "publisher_asc": {
          const pubA = a.publisher || "zzz";
          const pubB = b.publisher || "zzz";
          const cmp = pubA.localeCompare(pubB, "zh-Hans-CN", {
            sensitivity: "base",
          });
          return cmp !== 0
            ? cmp
            : nameA.localeCompare(nameB, "zh-Hans-CN", { sensitivity: "base" });
        }
        case "enabled_first": {
          if (a.enabled !== b.enabled) return a.enabled ? -1 : 1;
          return nameA.localeCompare(nameB, "zh-Hans-CN", {
            sensitivity: "base",
          });
        }
        case "advice":
        default: {
          if (a.enabled !== b.enabled) return a.enabled ? -1 : 1;
          const rankDiff = ADVICE_RANK[a.advice] - ADVICE_RANK[b.advice];
          return rankDiff !== 0
            ? rankDiff
            : nameA.localeCompare(nameB, "zh-Hans-CN", { sensitivity: "base" });
        }
      }
    });

    return list;
  }, [preLetterItems, letterFilter, sortBy]);

  const vendorGroups = useMemo(() => {
    if (!groupByVendor) return [];
    const groups = new Map<string, StartupItem[]>();
    for (const item of displayedItems) {
      const vendor = item.publisher.trim() || "未知发布者";
      const existing = groups.get(vendor);
      if (existing) existing.push(item);
      else groups.set(vendor, [item]);
    }
    return Array.from(groups.entries()).sort((a, b) => {
      if (a[0].startsWith("未知") !== b[0].startsWith("未知")) {
        return a[0].startsWith("未知") ? 1 : -1;
      }
      return (
        b[1].length - a[1].length || a[0].localeCompare(b[0], "zh-Hans-CN")
      );
    });
  }, [displayedItems, groupByVendor]);

  const navMeta: {
    key: NavSection;
    label: string;
    subtitle: string;
    count: number;
    icon: typeof Power;
    highlight?: boolean;
  }[] = [
    {
      key: "tray",
      label: "当前托盘",
      subtitle: "任务栏右下角运行中图标，所见即所得一键禁自启",
      count: navCounts.tray,
      icon: LayoutPanelLeft,
    },
    {
      key: "triage",
      label: "建议清理",
      subtitle: "自动识别残留失效项、后台更新器与非必要启动器",
      count: navCounts.triage,
      icon: Sparkles,
      highlight: navCounts.triage > 0,
    },
    {
      key: "apps",
      label: "应用程序",
      subtitle: "开机自启软件与 Microsoft Store 应用（含 Copilot 等）",
      count: navCounts.apps,
      icon: AppWindow,
    },
    {
      key: "processes",
      label: "后台进程",
      subtitle: "计划任务与 Windows 服务（已默认过滤系统组件）",
      count: navCounts.processes,
      icon: Cpu,
    },
    {
      key: "guard",
      label: "防复活守护",
      subtitle: "主程序平时零驻留，仅开机拉起 CleanerGuard 秒级巡检",
      count: navCounts.guard,
      icon: ShieldAlert,
    },
    {
      key: "undo",
      label: "撤销历史",
      subtitle: "所有禁用与恢复均有本地 JSON 备份，随时一键回滚",
      count: navCounts.undo,
      icon: History,
    },
  ];

  const activeSection = navMeta.find((n) => n.key === nav)!;
  const isListSection = nav === "triage" || nav === "apps" || nav === "processes";
  const latestReport = lastSweepReport ?? guardStatus?.lastRun ?? null;
  const guardRegistered = guardStatus?.taskRegistered ?? false;

  return (
    <div className="flex h-screen overflow-hidden bg-[#F4F5F7] text-slate-900 dark:bg-zinc-950 dark:text-zinc-100">
      {/* Quiet Mica Left Sidebar */}
      <aside className="flex w-56 shrink-0 flex-col justify-between border-r border-slate-200/80 bg-[#ECEEF2]/80 p-3.5 dark:border-zinc-800/80 dark:bg-zinc-900/75">
        <div>
          {/* Brand + Privilege */}
          <div className="mb-5 px-2 pt-1">
            <div className="flex items-center gap-2.5">
              <div className="flex h-8 w-8 items-center justify-center rounded-xl bg-gradient-to-br from-sky-500 to-blue-600 text-white shadow-xs">
                <Power className="h-4 w-4" />
              </div>
              <div className="min-w-0">
                <h1 className="truncate text-sm font-semibold tracking-tight">
                  StartupCleaner
                </h1>
                {isElevated ? (
                  <span className="inline-flex items-center gap-1 text-[11px] font-medium text-emerald-700 dark:text-emerald-400">
                    <ShieldCheck className="h-3 w-3" />
                    管理员权限
                  </span>
                ) : (
                  <button
                    type="button"
                    onClick={handleRelaunchAsAdmin}
                    className="inline-flex items-center gap-1 text-[11px] font-medium text-amber-700 hover:underline dark:text-amber-400"
                  >
                    <Shield className="h-3 w-3" />
                    标准权限 · 提权
                  </button>
                )}
              </div>
            </div>
          </div>

          {/* Primary Navigation */}
          <nav className="space-y-1">
            {navMeta.map((item) => {
              const Icon = item.icon;
              const active = nav === item.key;
              return (
                <button
                  key={item.key}
                  type="button"
                  onClick={() => {
                    setNav(item.key);
                    setLetterFilter("all");
                    setFilterOpen(false);
                  }}
                  className={`flex w-full items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition ${
                    active
                      ? "bg-white text-slate-950 shadow-2xs dark:bg-zinc-800 dark:text-white"
                      : "text-slate-600 hover:bg-white/55 hover:text-slate-900 dark:text-zinc-400 dark:hover:bg-zinc-800/50 dark:hover:text-zinc-200"
                  }`}
                >
                  <span className="flex items-center gap-2.5">
                    <Icon
                      className={`h-4 w-4 ${
                        active
                          ? "text-blue-600 dark:text-blue-400"
                          : "text-slate-400 dark:text-zinc-500"
                      }`}
                    />
                    <span>{item.label}</span>
                  </span>
                  {item.count > 0 && (
                    <span
                      className={`rounded-md px-1.5 py-0.5 text-[10px] tabular-nums ${
                        item.highlight
                          ? "bg-rose-500/12 font-semibold text-rose-600 dark:bg-rose-500/20 dark:text-rose-300"
                          : "text-slate-400 dark:text-zinc-500"
                      }`}
                    >
                      {item.count}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </div>

        {/* Bottom Quiet Controls */}
        <div className="space-y-2.5 border-t border-slate-200/70 pt-3 dark:border-zinc-800">
          <div className="flex rounded-lg bg-slate-200/70 p-0.5 text-[11px] dark:bg-zinc-800">
            <button
              type="button"
              disabled={scanning}
              onClick={() => {
                setScanMode("fast");
                handleScan("fast");
              }}
              className={`flex-1 rounded-md py-1 font-medium transition ${
                scanMode === "fast"
                  ? "bg-white text-slate-900 shadow-2xs dark:bg-zinc-700 dark:text-white"
                  : "text-slate-500 dark:text-zinc-400"
              }`}
            >
              极速扫描
            </button>
            <button
              type="button"
              disabled={scanning}
              onClick={() => {
                setScanMode("deep");
                handleScan("deep");
              }}
              className={`flex-1 rounded-md py-1 font-medium transition ${
                scanMode === "deep"
                  ? "bg-white text-slate-900 shadow-2xs dark:bg-zinc-700 dark:text-white"
                  : "text-slate-500 dark:text-zinc-400"
              }`}
            >
              深度扫描
            </button>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              disabled={scanning}
              onClick={() => handleScan()}
              className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-xl bg-blue-600 px-3 py-2 text-xs font-medium text-white shadow-xs transition hover:bg-blue-700 disabled:opacity-60"
            >
              {scanning ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <RefreshCw className="h-3.5 w-3.5" />
              )}
              <span>{scanning ? "扫描中..." : "重新扫描"}</span>
            </button>

            <button
              type="button"
              onClick={() => setDarkMode((prev) => !prev)}
              aria-label="切换明暗主题"
              className="flex h-8.5 w-8.5 shrink-0 items-center justify-center rounded-xl border border-slate-200 bg-white text-slate-600 transition hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-300 dark:hover:bg-zinc-800"
            >
              {darkMode ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
            </button>
          </div>

          {summary && (
            <div className="px-1 text-[11px] text-slate-400 dark:text-zinc-500">
              上次扫描 {summary.elapsedMs} ms · 共 {summary.totalCount} 项
            </div>
          )}
        </div>
      </aside>

      {/* Main Content Workspace */}
      <main className="flex min-w-0 flex-1 flex-col overflow-y-auto px-7 py-6">
        {/* Single Calm Header Row */}
        <div className="mb-5 flex flex-wrap items-center justify-between gap-4">
          <div className="min-w-0">
            <h2 className="text-lg font-semibold tracking-tight">
              {activeSection.label}
            </h2>
            <p className="mt-0.5 text-xs text-slate-500 dark:text-zinc-400">
              {activeSection.subtitle}
            </p>
          </div>

          {(nav === "tray" || isListSection) && (
            <div className="relative flex flex-wrap items-center gap-2">
              <div className="relative">
                <Search className="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-slate-400" />
                <input
                  type="text"
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                  placeholder="搜索 Copilot、Steam、厂商..."
                  className="w-56 rounded-xl border border-slate-200 bg-white py-1.5 pr-3 pl-8 text-xs outline-none transition focus:border-blue-500 dark:border-zinc-800 dark:bg-zinc-900 dark:focus:border-blue-500"
                />
              </div>

              {isListSection && (
                <>
                  <div className="inline-flex items-center gap-1 rounded-xl border border-slate-200 bg-white px-2.5 py-1.5 text-xs dark:border-zinc-800 dark:bg-zinc-900">
                    <ArrowUpDown className="h-3.5 w-3.5 text-slate-400" />
                    <select
                      value={sortBy}
                      onChange={(e) => setSortBy(e.target.value as SortMode)}
                      className="bg-transparent font-medium text-slate-700 outline-none dark:text-zinc-200"
                    >
                      <option value="advice" className="dark:bg-zinc-900">
                        智能建议优先
                      </option>
                      <option value="name_asc" className="dark:bg-zinc-900">
                        首字母 A → Z
                      </option>
                      <option value="name_desc" className="dark:bg-zinc-900">
                        首字母 Z → A
                      </option>
                      <option value="publisher_asc" className="dark:bg-zinc-900">
                        按厂商排序
                      </option>
                      <option value="enabled_first" className="dark:bg-zinc-900">
                        已启用优先
                      </option>
                    </select>
                  </div>

                  <button
                    type="button"
                    onClick={() => setFilterOpen((prev) => !prev)}
                    className={`inline-flex items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-medium transition ${
                      filterOpen
                        ? "border-blue-500/40 bg-blue-500/10 text-blue-700 dark:text-blue-300"
                        : "border-slate-200 bg-white text-slate-700 hover:bg-slate-50 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-300"
                    }`}
                  >
                    <SlidersHorizontal className="h-3.5 w-3.5" />
                    <span>过滤</span>
                  </button>

                  {filterOpen && (
                    <div className="absolute top-11 right-0 z-30 w-64 space-y-2.5 rounded-2xl border border-slate-200 bg-white p-4 text-xs shadow-xl dark:border-zinc-800 dark:bg-zinc-900">
                      <label className="flex cursor-pointer items-center justify-between">
                        <span>隐藏微软系统组件 ({summary?.microsoftCount ?? 0})</span>
                        <input
                          type="checkbox"
                          checked={hideSystemMicrosoft}
                          onChange={(e) => setHideSystemMicrosoft(e.target.checked)}
                          className="accent-blue-600"
                        />
                      </label>
                      <label className="flex cursor-pointer items-center justify-between">
                        <span>隐藏系统内核驱动 ({summary?.driverCount ?? 0})</span>
                        <input
                          type="checkbox"
                          checked={hideDrivers}
                          onChange={(e) => setHideDrivers(e.target.checked)}
                          className="accent-blue-600"
                        />
                      </label>
                      <label className="flex cursor-pointer items-center justify-between">
                        <span>按厂商折叠分组</span>
                        <input
                          type="checkbox"
                          checked={groupByVendor}
                          onChange={(e) => setGroupByVendor(e.target.checked)}
                          className="accent-blue-600"
                        />
                      </label>
                      <label className="flex cursor-pointer items-center justify-between">
                        <span>显示 A–Z 首字母索引</span>
                        <input
                          type="checkbox"
                          checked={showAlphaBar}
                          onChange={(e) => {
                            setShowAlphaBar(e.target.checked);
                            if (!e.target.checked) setLetterFilter("all");
                          }}
                          className="accent-blue-600"
                        />
                      </label>
                    </div>
                  )}
                </>
              )}
            </div>
          )}
        </div>

        {/* Error / UAC Elevation Prompt */}
        {errorMsg && (
          <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-800 dark:border-rose-900/60 dark:bg-rose-950/40 dark:text-rose-200">
            <div className="flex items-center gap-2">
              <AlertTriangle className="h-4 w-4 shrink-0" />
              <div>
                <span>{errorMsg}</span>
                {needsElevationPrompt && isElevated && (
                  <p className="mt-0.5 text-[11px] text-rose-700/80 dark:text-rose-300/80">
                    当前已是管理员权限，该项可能受 Windows SYSTEM / TrustedInstaller 权限锁定，系统不允许修改。
                  </p>
                )}
              </div>
            </div>
            {needsElevationPrompt && !isElevated && (
              <button
                type="button"
                onClick={handleRelaunchAsAdmin}
                className="inline-flex items-center gap-1.5 rounded-lg bg-rose-600 px-3 py-1.5 font-medium text-white hover:bg-rose-700"
              >
                <Shield className="h-3.5 w-3.5" />
                以管理员身份重启
              </button>
            )}
          </div>
        )}

        {/* Loading State on Initial Scan */}
        {scanning && !summary && (
          <div className="flex flex-1 flex-col items-center justify-center rounded-2xl border border-slate-200/80 bg-white py-20 dark:border-zinc-800/80 dark:bg-zinc-900/60">
            <Loader2 className="mb-3 h-7 w-7 animate-spin text-blue-600" />
            <p className="text-sm font-medium">正在扫描托盘应用与全量启动项...</p>
            <p className="mt-1 text-xs text-slate-400">
              正在识别 UWP 商店应用显示名称并提取高清图标
            </p>
          </div>
        )}

        {/* 1. WYSIWYG Live System Tray View */}
        {nav === "tray" && (!scanning || summary) && (
          <TrayView
            trayApps={filteredTrayApps}
            startupItems={summary?.items ?? []}
            refreshing={refreshingTray}
            busyItemIds={busyItemIds}
            busyTrayPaths={busyTrayPaths}
            onRefreshTray={handleRefreshTray}
            onToggleEnabled={handleToggleEnabled}
            onToggleBlacklist={handleToggleBlacklist}
            onTerminateTray={handleTerminateTray}
            onRevealPath={handleRevealPath}
          />
        )}

        {/* 2. List Views: Triage / Apps / Processes */}
        {isListSection && summary && (
          <div className="space-y-3">
            {showAlphaBar && preLetterItems.length > 0 && (
              <div className="flex flex-wrap items-center gap-1 rounded-xl border border-slate-200/80 bg-white px-3 py-2 dark:border-zinc-800/80 dark:bg-zinc-900/75">
                {INITIAL_BUCKETS.map((bucket) => {
                  const count = letterCounts[bucket] ?? 0;
                  const active = letterFilter === bucket;
                  const disabled = bucket !== "all" && count === 0;
                  return (
                    <button
                      key={bucket}
                      type="button"
                      disabled={disabled}
                      onClick={() =>
                        setLetterFilter((prev) =>
                          prev === bucket && bucket !== "all" ? "all" : bucket,
                        )
                      }
                      className={`min-w-[24px] rounded px-1.5 py-0.5 text-[11px] font-medium transition ${
                        active
                          ? "bg-blue-600 text-white"
                          : disabled
                            ? "text-slate-300 dark:text-zinc-700"
                            : "text-slate-600 hover:bg-slate-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
                      }`}
                    >
                      {bucket === "all" ? "全部" : bucket}
                    </button>
                  );
                })}
              </div>
            )}

            {displayedItems.length === 0 ? (
              <div className="rounded-2xl border border-slate-200/80 bg-white px-6 py-14 text-center text-xs text-slate-500 dark:border-zinc-800/80 dark:bg-zinc-900/60 dark:text-zinc-400">
                当前分类或搜索条件下没有匹配项
              </div>
            ) : groupByVendor ? (
              <div className="space-y-3">
                {vendorGroups.map(([vendor, groupItems]) => {
                  const collapsed = Boolean(collapsedVendors[vendor]);
                  const enabledInGroup = groupItems.filter((i) => i.enabled).length;
                  return (
                    <div
                      key={vendor}
                      className="overflow-hidden rounded-2xl border border-slate-200/80 bg-white dark:border-zinc-800/80 dark:bg-zinc-900/75"
                    >
                      <button
                        type="button"
                        onClick={() =>
                          setCollapsedVendors((prev) => ({
                            ...prev,
                            [vendor]: !prev[vendor],
                          }))
                        }
                        className="flex w-full items-center justify-between bg-slate-50/90 px-4 py-2.5 text-left transition hover:bg-slate-100/80 dark:bg-zinc-800/40 dark:hover:bg-zinc-800/70"
                      >
                        <span className="flex items-center gap-2 text-xs font-semibold">
                          {collapsed ? (
                            <ChevronRight className="h-4 w-4 text-slate-400" />
                          ) : (
                            <ChevronDown className="h-4 w-4 text-slate-400" />
                          )}
                          <Building2 className="h-3.5 w-3.5 text-blue-600 dark:text-blue-400" />
                          <span>{vendor}</span>
                        </span>
                        <span className="text-[11px] text-slate-400">
                          开启 {enabledInGroup} / 共 {groupItems.length}
                        </span>
                      </button>
                      {!collapsed && (
                        <div className="divide-y divide-slate-100 dark:divide-zinc-800/80">
                          {groupItems.map((item) => (
                            <StartupRow
                              key={item.id}
                              item={item}
                              busy={Boolean(busyItemIds[item.id])}
                              onToggleEnabled={handleToggleEnabled}
                              onToggleBlacklist={handleToggleBlacklist}
                              onRevealPath={handleRevealPath}
                            />
                          ))}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            ) : (
              <div className="divide-y divide-slate-100 overflow-hidden rounded-2xl border border-slate-200/80 bg-white dark:divide-zinc-800/80 dark:border-zinc-800/80 dark:bg-zinc-900/75">
                {displayedItems.map((item) => (
                  <StartupRow
                    key={item.id}
                    item={item}
                    busy={Boolean(busyItemIds[item.id])}
                    onToggleEnabled={handleToggleEnabled}
                    onToggleBlacklist={handleToggleBlacklist}
                    onRevealPath={handleRevealPath}
                  />
                ))}
              </div>
            )}
          </div>
        )}

        {/* 3. Inline Guard Panel */}
        {nav === "guard" && (
          <div className="space-y-4">
            <div className="flex items-center justify-between gap-4 rounded-2xl border border-slate-200/80 bg-white p-5 dark:border-zinc-800/80 dark:bg-zinc-900/75">
              <div>
                <div className="flex items-center gap-2">
                  <span className="text-sm font-semibold">启用开机防复活守护</span>
                  <span
                    className={`rounded-md px-2 py-0.5 text-[11px] font-medium ${
                      guardRegistered
                        ? "bg-emerald-500/10 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300"
                        : "bg-slate-100 text-slate-600 dark:bg-zinc-800 dark:text-zinc-400"
                    }`}
                  >
                    {guardRegistered ? "已注册计划任务" : "未启用"}
                  </span>
                </div>
                <p className="mt-1 text-xs text-slate-500 dark:text-zinc-400">
                  注册 AtLogOn + HighestAvailable 任务拉起 CleanerGuard.exe，开机免 UAC 巡检后秒退。
                </p>
              </div>

              <button
                type="button"
                role="switch"
                aria-checked={guardRegistered}
                disabled={busyGuardTask}
                onClick={() => handleToggleGuardTask(!guardRegistered)}
                className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors disabled:opacity-60 ${
                  guardRegistered ? "bg-emerald-600" : "bg-slate-300 dark:bg-zinc-700"
                }`}
              >
                {busyGuardTask ? (
                  <Loader2 className="mx-auto h-3.5 w-3.5 animate-spin text-white" />
                ) : (
                  <span
                    className={`inline-block h-4 w-4 transform rounded-full bg-white shadow-xs transition-transform ${
                      guardRegistered ? "translate-x-6" : "translate-x-1"
                    }`}
                  />
                )}
              </button>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200/80 bg-white p-5 dark:border-zinc-800/80 dark:bg-zinc-900/75">
              <div className="text-xs text-slate-600 dark:text-zinc-300">
                {latestReport ? (
                  <>
                    最近巡检：{formatTime(latestReport.timestampUnix)} · 耗时{" "}
                    <span className="font-semibold text-emerald-600">
                      {latestReport.elapsedMs} ms
                    </span>{" "}
                    · 检查 {latestReport.checkedCount} 项 · 拦截{" "}
                    {latestReport.blockedItems.length} 项
                  </>
                ) : (
                  "尚未执行巡检，可点击右侧按钮实测耗时"
                )}
              </div>
              <button
                type="button"
                disabled={runningSweep}
                onClick={handleRunSweepNow}
                className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-medium text-white transition hover:bg-indigo-700 disabled:opacity-60"
              >
                {runningSweep ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Play className="h-3.5 w-3.5" />
                )}
                <span>立即执行巡检</span>
              </button>
            </div>

            <div className="divide-y divide-slate-100 overflow-hidden rounded-2xl border border-slate-200/80 bg-white dark:divide-zinc-800/80 dark:border-zinc-800/80 dark:bg-zinc-900/75">
              {blacklist.length === 0 ? (
                <div className="px-6 py-12 text-center text-xs text-slate-500 dark:text-zinc-400">
                  防复活黑名单为空。可在「当前托盘」或「应用程序」中点击「防复活」添加。
                </div>
              ) : (
                blacklist.map((entry) => (
                  <div
                    key={entry.itemId}
                    className="flex items-center justify-between gap-4 px-4 py-3"
                  >
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-indigo-500" />
                        <span className="truncate text-sm font-medium">
                          {entry.name}
                        </span>
                      </div>
                      <p className="mt-0.5 truncate pl-5.5 font-mono text-[11px] text-slate-400">
                        {entry.entryLocation}
                      </p>
                    </div>
                    <button
                      type="button"
                      onClick={() => handleRemoveBlacklistEntry(entry)}
                      className="rounded-lg p-1.5 text-slate-400 hover:bg-rose-50 hover:text-rose-600 dark:hover:bg-rose-950/40"
                    >
                      <Trash2 className="h-4 w-4" />
                    </button>
                  </div>
                ))
              )}
            </div>
          </div>
        )}

        {/* 4. Inline Undo History */}
        {nav === "undo" && (
          <div className="space-y-3">
            {undoHistory.length > 0 && (
              <div className="flex justify-end">
                <button
                  type="button"
                  onClick={handleClearUndo}
                  className="inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs font-medium text-rose-600 hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-950/40"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                  <span>清空历史</span>
                </button>
              </div>
            )}
            <div className="divide-y divide-slate-100 overflow-hidden rounded-2xl border border-slate-200/80 bg-white dark:divide-zinc-800/80 dark:border-zinc-800/80 dark:bg-zinc-900/75">
              {undoHistory.length === 0 ? (
                <div className="px-6 py-14 text-center text-xs text-slate-500 dark:text-zinc-400">
                  暂无变更记录
                </div>
              ) : (
                undoHistory.map((rec) => {
                  const isBusy = busyUndoId === rec.recordId;
                  return (
                    <div
                      key={rec.recordId}
                      className={`flex items-center justify-between gap-4 px-4 py-3 ${
                        rec.reverted ? "opacity-55" : ""
                      }`}
                    >
                      <div className="min-w-0">
                        <div className="flex items-center gap-2">
                          <span className="truncate text-sm font-medium">
                            {rec.name}
                          </span>
                          <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] text-slate-600 dark:bg-zinc-800 dark:text-zinc-300">
                            {rec.action === "disable" ? "无损禁用" : "恢复启用"}
                          </span>
                          <span className="text-[11px] text-slate-400">
                            {rec.source} · {formatTime(rec.timestampUnix)}
                          </span>
                        </div>
                        <p className="mt-0.5 truncate font-mono text-[11px] text-slate-400">
                          原状态: {rec.originalStateLabel} · {rec.entryLocation}
                        </p>
                      </div>

                      {rec.reverted ? (
                        <span className="shrink-0 text-xs text-slate-400">已撤销</span>
                      ) : (
                        <button
                          type="button"
                          disabled={isBusy}
                          onClick={() => handleUndo(rec.recordId)}
                          className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-blue-500/30 bg-blue-500/10 px-3 py-1 text-xs font-medium text-blue-700 hover:bg-blue-500/20 disabled:opacity-50 dark:text-blue-300"
                        >
                          {isBusy ? (
                            <Loader2 className="h-3 w-3 animate-spin" />
                          ) : (
                            <RotateCcw className="h-3 w-3" />
                          )}
                          <span>撤销</span>
                        </button>
                      )}
                    </div>
                  );
                })
              )}
            </div>
          </div>
        )}
      </main>

      {toastMsg && (
        <div className="fixed right-5 bottom-5 z-50 rounded-xl bg-slate-900 px-4 py-2.5 text-xs font-medium text-white shadow-lg dark:bg-zinc-100 dark:text-zinc-900">
          {toastMsg}
        </div>
      )}
    </div>
  );
}
