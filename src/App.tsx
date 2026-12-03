import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  AlertTriangle,
  AppWindow,
  ArrowUpDown,
  Building2,
  ChevronDown,
  ChevronRight,
  Cpu,
  Filter,
  HardDrive,
  History,
  Layers,
  LayoutGrid,
  List,
  Loader2,
  Moon,
  Power,
  RefreshCw,
  Search,
  Shield,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  Sun,
} from "lucide-react";
import { GuardModal } from "./components/GuardModal";
import {
  getDisplayTitle,
  getInitialBucket,
  StartupItemView,
} from "./components/StartupCard";
import { UndoDrawer } from "./components/UndoDrawer";
import type {
  BackupRecord,
  BlacklistEntry,
  CleanupAdvice,
  GuardRunReport,
  GuardStatus,
  ScanMode,
  ScanSummary,
  StartupCategory,
  StartupItem,
} from "./types/startup";

type ViewScope = "apps" | "processes" | "all";
type CategoryFilter = "all" | StartupCategory;
type StatusFilter = "all" | "enabled" | "disabled" | "blacklisted";
type TriageFilter =
  | "all"
  | "recommend_disable"
  | "orphaned"
  | "updater_telemetry"
  | "keep";
type SortMode =
  | "advice"
  | "name_asc"
  | "name_desc"
  | "publisher_asc"
  | "enabled_first";
type ViewMode = "list" | "card";

const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("");
const INITIAL_BUCKETS = ["all", ...ALPHABET, "中文", "#"];

const ADVICE_RANK: Record<CleanupAdvice, number> = {
  disable_orphaned: 0,
  disable_recommended: 1,
  optional: 2,
  keep_recommended: 3,
};

export default function App() {
  const [darkMode, setDarkMode] = useState<boolean>(() =>
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches,
  );
  const [scanMode, setScanMode] = useState<ScanMode>("fast");
  const [viewScope, setViewScope] = useState<ViewScope>("apps");
  const [triageFilter, setTriageFilter] = useState<TriageFilter>("all");
  const [sortBy, setSortBy] = useState<SortMode>("advice");
  const [groupByVendor, setGroupByVendor] = useState<boolean>(false);
  const [collapsedVendors, setCollapsedVendors] = useState<Record<string, boolean>>({});
  const [letterFilter, setLetterFilter] = useState<string>("all");

  const [hideMicrosoft, setHideMicrosoft] = useState<boolean>(true);
  const [hideDrivers, setHideDrivers] = useState<boolean>(true);
  const [categoryFilter, setCategoryFilter] = useState<CategoryFilter>("all");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [viewMode, setViewMode] = useState<ViewMode>("list");
  const [searchQuery, setSearchQuery] = useState<string>("");

  const [scanning, setScanning] = useState<boolean>(false);
  const [summary, setSummary] = useState<ScanSummary | null>(null);
  const [busyItemIds, setBusyItemIds] = useState<Record<string, boolean>>({});
  const [isElevated, setIsElevated] = useState<boolean>(false);

  const [undoOpen, setUndoOpen] = useState<boolean>(false);
  const [undoHistory, setUndoHistory] = useState<BackupRecord[]>([]);
  const [busyUndoId, setBusyUndoId] = useState<string | null>(null);

  const [guardOpen, setGuardOpen] = useState<boolean>(false);
  const [guardStatus, setGuardStatus] = useState<GuardStatus | null>(null);
  const [blacklist, setBlacklist] = useState<BlacklistEntry[]>([]);
  const [busyGuardTask, setBusyGuardTask] = useState<boolean>(false);
  const [runningSweep, setRunningSweep] = useState<boolean>(false);
  const [lastSweepReport, setLastSweepReport] = useState<GuardRunReport | null>(null);

  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [needsElevationPrompt, setNeedsElevationPrompt] = useState<boolean>(false);
  const [toastMsg, setToastMsg] = useState<string | null>(null);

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
      // Ignore initial load error if running pure browser preview
    }
  }, []);

  useEffect(() => {
    refreshMetadata();
  }, [refreshMetadata]);

  function handleBackendError(err: unknown) {
    const raw = typeof err === "string" ? err : String(err);
    if (raw.includes("ACCESS_DENIED")) {
      setNeedsElevationPrompt(true);
      setErrorMsg(raw.replace("ACCESS_DENIED:", "").trim());
    } else {
      setNeedsElevationPrompt(false);
      setErrorMsg(raw);
    }
  }

  async function handleScan(modeOverride?: ScanMode) {
    const activeMode = modeOverride ?? scanMode;
    setScanning(true);
    setErrorMsg(null);
    setNeedsElevationPrompt(false);
    try {
      const result = await invoke<ScanSummary>("scan_startup_items", {
        mode: activeMode,
      });
      setSummary(result);
      await refreshMetadata();
    } catch (err) {
      handleBackendError(err);
    } finally {
      setScanning(false);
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
          ? `已恢复启用「${getDisplayTitle(item)}」`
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

  // 1. Global noise filters (Microsoft + Kernel Drivers)
  const cleanItems = useMemo<StartupItem[]>(() => {
    if (!summary) return [];
    return summary.items.filter((item) => {
      if (hideDrivers && item.category === "driver") return false;
      if (hideMicrosoft && item.isVerifiedMicrosoft) return false;
      return true;
    });
  }, [summary, hideMicrosoft, hideDrivers]);

  // Scope counts (Apps vs Background Processes vs All)
  const scopeCounts = useMemo(() => {
    let apps = 0;
    let processes = 0;
    for (const item of cleanItems) {
      if (item.itemGroup === "app") apps += 1;
      else processes += 1;
    }
    return {
      apps,
      processes,
      all: cleanItems.length,
    };
  }, [cleanItems]);

  // 2. Scope-filtered items (Apps / Processes / All)
  const scopedItems = useMemo(() => {
    if (viewScope === "apps") {
      return cleanItems.filter((i) => i.itemGroup === "app");
    }
    if (viewScope === "processes") {
      return cleanItems.filter((i) => i.itemGroup === "process");
    }
    return cleanItems;
  }, [cleanItems, viewScope]);

  // Triage counts inside current scope
  const triageCounts = useMemo(() => {
    let recommendDisable = 0;
    let orphaned = 0;
    let updaterTelemetry = 0;
    let keep = 0;
    for (const item of scopedItems) {
      if (item.fileMissing) orphaned += 1;
      if (
        item.advice === "disable_orphaned" ||
        item.advice === "disable_recommended"
      ) {
        recommendDisable += 1;
      }
      if (
        item.tags.includes("自动更新") ||
        item.tags.includes("遥测/上报")
      ) {
        updaterTelemetry += 1;
      }
      if (item.advice === "keep_recommended") keep += 1;
    }
    return {
      all: scopedItems.length,
      recommendDisable,
      orphaned,
      updaterTelemetry,
      keep,
    };
  }, [scopedItems]);

  const categoryCounts = useMemo(() => {
    const counts: Record<CategoryFilter, number> = {
      all: scopedItems.length,
      boot_logon: 0,
      scheduled_task: 0,
      service: 0,
      driver: 0,
      store_app: 0,
      other: 0,
    };
    for (const item of scopedItems) {
      counts[item.category] += 1;
    }
    return counts;
  }, [scopedItems]);

  // 3. Apply category, triage, status, and search filters (before letter filter so A-Z strip shows available letters)
  const preLetterItems = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return scopedItems.filter((item) => {
      if (categoryFilter !== "all" && item.category !== categoryFilter) {
        return false;
      }
      if (statusFilter === "enabled" && !item.enabled) return false;
      if (statusFilter === "disabled" && item.enabled) return false;
      if (statusFilter === "blacklisted" && !item.inBlacklist) return false;

      if (triageFilter === "recommend_disable") {
        if (
          item.advice !== "disable_orphaned" &&
          item.advice !== "disable_recommended"
        ) {
          return false;
        }
      } else if (triageFilter === "orphaned" && !item.fileMissing) {
        return false;
      } else if (
        triageFilter === "updater_telemetry" &&
        !item.tags.includes("自动更新") &&
        !item.tags.includes("遥测/上报")
      ) {
        return false;
      } else if (
        triageFilter === "keep" &&
        item.advice !== "keep_recommended"
      ) {
        return false;
      }

      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.publisher.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        item.imagePath.toLowerCase().includes(q) ||
        item.entryLocation.toLowerCase().includes(q) ||
        item.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [scopedItems, categoryFilter, statusFilter, triageFilter, searchQuery]);

  // Available A-Z buckets in current view
  const letterCounts = useMemo(() => {
    const map: Record<string, number> = { all: preLetterItems.length };
    for (const item of preLetterItems) {
      const bucket = getInitialBucket(item);
      map[bucket] = (map[bucket] ?? 0) + 1;
    }
    return map;
  }, [preLetterItems]);

  // 4. Apply letter filter + user-selected sorting
  const filteredItems = useMemo(() => {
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
          if (cmp !== 0) return cmp;
          return nameA.localeCompare(nameB, "zh-Hans-CN", {
            sensitivity: "base",
          });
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
          if (rankDiff !== 0) return rankDiff;
          return nameA.localeCompare(nameB, "zh-Hans-CN", {
            sensitivity: "base",
          });
        }
      }
    });

    return list;
  }, [preLetterItems, letterFilter, sortBy]);

  // 5. Optional Vendor Grouping
  const vendorGroups = useMemo(() => {
    if (!groupByVendor) return [];
    const groups = new Map<string, StartupItem[]>();
    for (const item of filteredItems) {
      const vendor = item.publisher.trim() || "未知发布者 / 未签名";
      const existing = groups.get(vendor);
      if (existing) {
        existing.push(item);
      } else {
        groups.set(vendor, [item]);
      }
    }
    return Array.from(groups.entries()).sort((a, b) => {
      if (a[0].startsWith("未知") !== b[0].startsWith("未知")) {
        return a[0].startsWith("未知") ? 1 : -1;
      }
      return b[1].length - a[1].length || a[0].localeCompare(b[0], "zh-Hans-CN");
    });
  }, [filteredItems, groupByVendor]);

  const filterTabs: { key: CategoryFilter; label: string }[] = useMemo(() => {
    if (viewScope === "apps") {
      return [
        { key: "all", label: "全部应用" },
        { key: "boot_logon", label: "开机自启" },
        { key: "store_app", label: "商店应用" },
      ];
    }
    if (viewScope === "processes") {
      return [
        { key: "all", label: "全部进程" },
        { key: "scheduled_task", label: "计划任务" },
        { key: "service", label: "后台服务" },
        ...(!hideDrivers ? [{ key: "driver" as const, label: "系统驱动" }] : []),
        ...(categoryCounts.other > 0
          ? [{ key: "other" as const, label: "其他组件" }]
          : []),
      ];
    }
    return [
      { key: "all", label: "全部" },
      { key: "boot_logon", label: "开机自启" },
      { key: "store_app", label: "商店应用" },
      { key: "scheduled_task", label: "计划任务" },
      { key: "service", label: "后台服务" },
      ...(!hideDrivers ? [{ key: "driver" as const, label: "系统驱动" }] : []),
      ...(categoryCounts.other > 0
        ? [{ key: "other" as const, label: "其他组件" }]
        : []),
    ];
  }, [viewScope, hideDrivers, categoryCounts.other]);

  function handleScopeChange(nextScope: ViewScope) {
    setViewScope(nextScope);
    setCategoryFilter("all");
    setLetterFilter("all");
  }

  const activeUndoCount = undoHistory.filter((r) => !r.reverted).length;

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900 transition-colors dark:bg-zinc-950 dark:text-zinc-100">
      {/* Top Fluent Header */}
      <header className="sticky top-0 z-20 border-b border-slate-200/80 bg-white/85 backdrop-blur-xl dark:border-zinc-800/80 dark:bg-zinc-900/85">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-5 py-3.5">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br from-sky-500 to-blue-600 text-white shadow-sm shadow-blue-500/25">
              <Power className="h-5 w-5" />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h1 className="text-base font-semibold tracking-tight">StartupCleaner</h1>
                {isElevated ? (
                  <span className="inline-flex items-center gap-1 rounded-md bg-emerald-500/10 px-1.5 py-0.5 text-[11px] font-medium text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300">
                    <ShieldCheck className="h-3 w-3" />
                    管理员权限
                  </span>
                ) : (
                  <button
                    type="button"
                    onClick={handleRelaunchAsAdmin}
                    title="当前为标准用户权限，修改 HKLM/服务/计划任务时可点击提权"
                    className="inline-flex items-center gap-1 rounded-md bg-amber-500/10 px-1.5 py-0.5 text-[11px] font-medium text-amber-700 transition hover:bg-amber-500/20 dark:bg-amber-400/15 dark:text-amber-300"
                  >
                    <Shield className="h-3 w-3" />
                    标准权限 · 点击提权
                  </button>
                )}
              </div>
              <p className="text-xs text-slate-500 dark:text-zinc-400">
                应用与进程分离 · 智能关闭建议 · 开机静默防复活
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {/* Scan Mode Segmented Control */}
            <div className="flex rounded-lg border border-slate-200 bg-slate-100/80 p-0.5 text-xs dark:border-zinc-800 dark:bg-zinc-800/80">
              <button
                type="button"
                onClick={() => setScanMode("fast")}
                disabled={scanning}
                className={`rounded-md px-2.5 py-1.5 font-medium transition ${
                  scanMode === "fast"
                    ? "bg-white text-slate-900 shadow-xs dark:bg-zinc-700 dark:text-white"
                    : "text-slate-600 hover:text-slate-900 dark:text-zinc-400 dark:hover:text-zinc-200"
                }`}
              >
                极速扫描
              </button>
              <button
                type="button"
                onClick={() => setScanMode("deep")}
                disabled={scanning}
                className={`rounded-md px-2.5 py-1.5 font-medium transition ${
                  scanMode === "deep"
                    ? "bg-white text-slate-900 shadow-xs dark:bg-zinc-700 dark:text-white"
                    : "text-slate-600 hover:text-slate-900 dark:text-zinc-400 dark:hover:text-zinc-200"
                }`}
              >
                深度扫描
              </button>
            </div>

            <button
              type="button"
              onClick={() => handleScan()}
              disabled={scanning}
              className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-medium text-white shadow-sm shadow-blue-600/20 transition hover:bg-blue-700 active:scale-[0.99] disabled:cursor-not-allowed disabled:opacity-60"
            >
              {scanning ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <RefreshCw className="h-3.5 w-3.5" />
              )}
              {scanning ? "扫描中..." : "扫描"}
            </button>

            <button
              type="button"
              onClick={() => setGuardOpen(true)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs font-medium text-slate-700 transition hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-200 dark:hover:bg-zinc-800"
            >
              <span
                className={`h-2 w-2 rounded-full ${
                  guardStatus?.taskRegistered
                    ? "bg-emerald-500"
                    : "bg-slate-300 dark:bg-zinc-600"
                }`}
              />
              <ShieldAlert className="h-3.5 w-3.5 text-indigo-600 dark:text-indigo-400" />
              <span>防复活守护</span>
              {blacklist.length > 0 && (
                <span className="rounded bg-indigo-500/12 px-1.5 py-0.5 text-[10px] text-indigo-700 dark:bg-indigo-400/15 dark:text-indigo-300">
                  {blacklist.length}
                </span>
              )}
            </button>

            <button
              type="button"
              onClick={() => setUndoOpen(true)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs font-medium text-slate-700 transition hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-200 dark:hover:bg-zinc-800"
            >
              <History className="h-3.5 w-3.5 text-amber-600 dark:text-amber-400" />
              <span>撤销历史</span>
              {activeUndoCount > 0 && (
                <span className="rounded bg-amber-500/12 px-1.5 py-0.5 text-[10px] text-amber-700 dark:bg-amber-400/15 dark:text-amber-300">
                  {activeUndoCount}
                </span>
              )}
            </button>

            <button
              type="button"
              onClick={() => setDarkMode((prev) => !prev)}
              aria-label="切换明暗主题"
              className="flex h-8.5 w-8.5 items-center justify-center rounded-lg border border-slate-200 bg-white text-slate-600 transition hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-300 dark:hover:bg-zinc-800"
            >
              {darkMode ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
            </button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-5 py-5">
        {/* Primary Scope Switcher: Apps vs Background Processes vs All */}
        <div className="mb-3.5 flex flex-wrap items-center justify-between gap-3">
          <div className="inline-flex rounded-xl border border-slate-200/90 bg-white p-1 shadow-2xs dark:border-zinc-800 dark:bg-zinc-900">
            <button
              type="button"
              onClick={() => handleScopeChange("apps")}
              className={`inline-flex items-center gap-2 rounded-lg px-3.5 py-2 text-xs font-semibold transition ${
                viewScope === "apps"
                  ? "bg-blue-600 text-white shadow-xs"
                  : "text-slate-600 hover:bg-slate-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
              }`}
            >
              <AppWindow className="h-4 w-4" />
              <span>应用程序</span>
              <span
                className={`rounded-md px-1.5 py-0.5 text-[11px] ${
                  viewScope === "apps"
                    ? "bg-white/20 text-white"
                    : "bg-slate-100 text-slate-500 dark:bg-zinc-800 dark:text-zinc-400"
                }`}
              >
                {scopeCounts.apps}
              </span>
            </button>

            <button
              type="button"
              onClick={() => handleScopeChange("processes")}
              className={`inline-flex items-center gap-2 rounded-lg px-3.5 py-2 text-xs font-semibold transition ${
                viewScope === "processes"
                  ? "bg-blue-600 text-white shadow-xs"
                  : "text-slate-600 hover:bg-slate-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
              }`}
            >
              <Cpu className="h-4 w-4" />
              <span>后台进程与服务</span>
              <span
                className={`rounded-md px-1.5 py-0.5 text-[11px] ${
                  viewScope === "processes"
                    ? "bg-white/20 text-white"
                    : "bg-slate-100 text-slate-500 dark:bg-zinc-800 dark:text-zinc-400"
                }`}
              >
                {scopeCounts.processes}
              </span>
            </button>

            <button
              type="button"
              onClick={() => handleScopeChange("all")}
              className={`inline-flex items-center gap-2 rounded-lg px-3.5 py-2 text-xs font-semibold transition ${
                viewScope === "all"
                  ? "bg-blue-600 text-white shadow-xs"
                  : "text-slate-600 hover:bg-slate-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
              }`}
            >
              <Layers className="h-4 w-4" />
              <span>全部</span>
              <span
                className={`rounded-md px-1.5 py-0.5 text-[11px] ${
                  viewScope === "all"
                    ? "bg-white/20 text-white"
                    : "bg-slate-100 text-slate-500 dark:bg-zinc-800 dark:text-zinc-400"
                }`}
              >
                {scopeCounts.all}
              </span>
            </button>
          </div>

          {/* Sort + Group by Vendor + View Mode */}
          <div className="flex flex-wrap items-center gap-2">
            <div className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs dark:border-zinc-800 dark:bg-zinc-900">
              <ArrowUpDown className="h-3.5 w-3.5 text-slate-400" />
              <select
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as SortMode)}
                className="bg-transparent font-medium text-slate-700 outline-none dark:text-zinc-200"
              >
                <option value="advice" className="dark:bg-zinc-900">智能建议优先</option>
                <option value="name_asc" className="dark:bg-zinc-900">首字母 A → Z</option>
                <option value="name_desc" className="dark:bg-zinc-900">首字母 Z → A</option>
                <option value="publisher_asc" className="dark:bg-zinc-900">按厂商/发布者</option>
                <option value="enabled_first" className="dark:bg-zinc-900">已启用优先</option>
              </select>
            </div>

            <button
              type="button"
              onClick={() => setGroupByVendor((prev) => !prev)}
              className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition ${
                groupByVendor
                  ? "border-blue-500/40 bg-blue-500/10 text-blue-700 dark:border-blue-400/40 dark:bg-blue-400/15 dark:text-blue-300"
                  : "border-slate-200 bg-white text-slate-600 hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-300 dark:hover:bg-zinc-800"
              }`}
            >
              <Building2 className="h-3.5 w-3.5" />
              <span>按厂商分组</span>
            </button>

            <div className="flex rounded-lg border border-slate-200 bg-slate-100/80 p-0.5 dark:border-zinc-800 dark:bg-zinc-800/80">
              <button
                type="button"
                onClick={() => setViewMode("list")}
                title="列表视图"
                className={`rounded-md p-1.5 transition ${
                  viewMode === "list"
                    ? "bg-white text-slate-900 shadow-xs dark:bg-zinc-700 dark:text-white"
                    : "text-slate-500 hover:text-slate-800 dark:text-zinc-400"
                }`}
              >
                <List className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                onClick={() => setViewMode("card")}
                title="卡片视图"
                className={`rounded-md p-1.5 transition ${
                  viewMode === "card"
                    ? "bg-white text-slate-900 shadow-xs dark:bg-zinc-700 dark:text-white"
                    : "text-slate-500 hover:text-slate-800 dark:text-zinc-400"
                }`}
              >
                <LayoutGrid className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
        </div>

        {/* Search, Noise Reduction, Triage Chips & A-Z Index */}
        <div className="mb-4 flex flex-col gap-3 rounded-xl border border-slate-200/80 bg-white p-3.5 shadow-2xs dark:border-zinc-800/80 dark:bg-zinc-900/70">
          <div className="flex flex-wrap items-center justify-between gap-2.5">
            <div className="relative min-w-[220px] flex-1">
              <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400" />
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="搜索名称、厂商、路径、标签（如：自动更新、残留）..."
                className="w-full rounded-lg border border-slate-200 bg-slate-50/70 py-1.5 pr-3 pl-9 text-sm outline-none transition focus:border-blue-500 focus:bg-white dark:border-zinc-800 dark:bg-zinc-950/60 dark:focus:border-blue-500 dark:focus:bg-zinc-950"
              />
            </div>

            <label className="inline-flex cursor-pointer items-center gap-2 rounded-lg border border-slate-200/80 bg-slate-50/80 px-2.5 py-1.5 text-xs font-medium select-none dark:border-zinc-800 dark:bg-zinc-950/60">
              <Filter className="h-3.5 w-3.5 text-slate-500 dark:text-zinc-400" />
              <span>隐藏微软组件</span>
              {summary && summary.microsoftCount > 0 && (
                <span className="rounded bg-slate-200/80 px-1.5 py-0.5 text-[10px] text-slate-600 dark:bg-zinc-800 dark:text-zinc-400">
                  {summary.microsoftCount}
                </span>
              )}
              <button
                type="button"
                role="switch"
                aria-checked={hideMicrosoft}
                onClick={() => setHideMicrosoft((prev) => !prev)}
                className={`relative inline-flex h-4.5 w-8 shrink-0 items-center rounded-full transition-colors ${
                  hideMicrosoft ? "bg-blue-600" : "bg-slate-300 dark:bg-zinc-700"
                }`}
              >
                <span
                  className={`inline-block h-3 w-3 transform rounded-full bg-white shadow-xs transition-transform ${
                    hideMicrosoft ? "translate-x-4" : "translate-x-0.5"
                  }`}
                />
              </button>
            </label>

            <label className="inline-flex cursor-pointer items-center gap-2 rounded-lg border border-slate-200/80 bg-slate-50/80 px-2.5 py-1.5 text-xs font-medium select-none dark:border-zinc-800 dark:bg-zinc-950/60">
              <HardDrive className="h-3.5 w-3.5 text-slate-500 dark:text-zinc-400" />
              <span>隐藏系统驱动</span>
              {summary && summary.driverCount > 0 && (
                <span className="rounded bg-slate-200/80 px-1.5 py-0.5 text-[10px] text-slate-600 dark:bg-zinc-800 dark:text-zinc-400">
                  {summary.driverCount}
                </span>
              )}
              <button
                type="button"
                role="switch"
                aria-checked={hideDrivers}
                onClick={() => {
                  setHideDrivers((prev) => {
                    const next = !prev;
                    if (next && categoryFilter === "driver") {
                      setCategoryFilter("all");
                    }
                    return next;
                  });
                }}
                className={`relative inline-flex h-4.5 w-8 shrink-0 items-center rounded-full transition-colors ${
                  hideDrivers ? "bg-blue-600" : "bg-slate-300 dark:bg-zinc-700"
                }`}
              >
                <span
                  className={`inline-block h-3 w-3 transform rounded-full bg-white shadow-xs transition-transform ${
                    hideDrivers ? "translate-x-4" : "translate-x-0.5"
                  }`}
                />
              </button>
            </label>
          </div>

          {/* Smart Triage Quick Filters */}
          {summary && (
            <div className="flex flex-wrap items-center gap-1.5 border-t border-slate-100 pt-2.5 dark:border-zinc-800/70">
              <span className="mr-1 text-[11px] font-medium text-slate-400 dark:text-zinc-500">
                快速决策:
              </span>
              {[
                { key: "all" as const, label: "全部", count: triageCounts.all, accent: "" },
                {
                  key: "recommend_disable" as const,
                  label: "🎯 建议关闭",
                  count: triageCounts.recommendDisable,
                  accent: "text-orange-700 dark:text-orange-300",
                },
                {
                  key: "orphaned" as const,
                  label: "💀 残留失效",
                  count: triageCounts.orphaned,
                  accent: "text-rose-700 dark:text-rose-300",
                },
                {
                  key: "updater_telemetry" as const,
                  label: "🔄 更新/遥测",
                  count: triageCounts.updaterTelemetry,
                  accent: "text-amber-700 dark:text-amber-300",
                },
                {
                  key: "keep" as const,
                  label: "🛡️ 建议保留",
                  count: triageCounts.keep,
                  accent: "text-teal-700 dark:text-teal-300",
                },
              ].map((chip) => {
                const active = triageFilter === chip.key;
                return (
                  <button
                    key={chip.key}
                    type="button"
                    onClick={() => setTriageFilter(chip.key)}
                    className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs font-medium transition ${
                      active
                        ? "bg-blue-600 text-white shadow-2xs"
                        : `bg-slate-100 hover:bg-slate-200/70 dark:bg-zinc-800/80 dark:hover:bg-zinc-800 ${chip.accent || "text-slate-700 dark:text-zinc-300"}`
                    }`}
                  >
                    <span>{chip.label}</span>
                    <span
                      className={`rounded px-1 text-[10px] ${
                        active
                          ? "bg-white/20 text-white"
                          : "bg-white/80 text-slate-500 dark:bg-zinc-900/70 dark:text-zinc-400"
                      }`}
                    >
                      {chip.count}
                    </span>
                  </button>
                );
              })}
            </div>
          )}

          {/* Category Sub-tabs & Status Filter */}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-1.5">
              {filterTabs.map((tab) => {
                const active = categoryFilter === tab.key;
                return (
                  <button
                    key={tab.key}
                    type="button"
                    onClick={() => setCategoryFilter(tab.key)}
                    className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs font-medium transition ${
                      active
                        ? "bg-slate-900 text-white dark:bg-zinc-100 dark:text-zinc-900"
                        : "bg-slate-100 text-slate-600 hover:bg-slate-200/70 dark:bg-zinc-800/80 dark:text-zinc-400 dark:hover:bg-zinc-800"
                    }`}
                  >
                    <span>{tab.label}</span>
                    <span
                      className={`rounded px-1 text-[11px] ${
                        active
                          ? "bg-white/20 text-white dark:bg-zinc-900/15 dark:text-zinc-900"
                          : "bg-slate-200/80 text-slate-500 dark:bg-zinc-700 dark:text-zinc-300"
                      }`}
                    >
                      {categoryCounts[tab.key]}
                    </span>
                  </button>
                );
              })}
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <select
                value={statusFilter}
                onChange={(e) => setStatusFilter(e.target.value as StatusFilter)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 outline-none dark:border-zinc-800 dark:bg-zinc-950 dark:text-zinc-300"
              >
                <option value="all">全部状态</option>
                <option value="enabled">仅已启用</option>
                <option value="disabled">仅已禁用</option>
                <option value="blacklisted">仅防复活黑名单</option>
              </select>

              {summary && (
                <div className="text-xs text-slate-500 dark:text-zinc-400">
                  耗时{" "}
                  <span className="font-medium text-slate-700 dark:text-zinc-200">
                    {summary.elapsedMs} ms
                  </span>
                  {" · "}当前显示{" "}
                  <span className="font-medium text-blue-600 dark:text-blue-400">
                    {filteredItems.length}
                  </span>{" "}
                  项
                </div>
              )}
            </div>
          </div>

          {/* A-Z Quick Jump Index Bar */}
          {summary && preLetterItems.length > 0 && (
            <div className="flex flex-wrap items-center gap-1 border-t border-slate-100 pt-2.5 dark:border-zinc-800/70">
              <span className="mr-1 text-[11px] font-medium text-slate-400 dark:text-zinc-500">
                首字母索引:
              </span>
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
                    title={bucket === "all" ? "显示全部" : `${bucket} (${count} 项)`}
                    className={`min-w-[24px] rounded px-1.5 py-0.5 text-[11px] font-medium transition ${
                      active
                        ? "bg-blue-600 text-white"
                        : disabled
                          ? "cursor-default text-slate-300 dark:text-zinc-700"
                          : "bg-slate-100 text-slate-700 hover:bg-slate-200 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700"
                    }`}
                  >
                    {bucket === "all" ? "全部" : bucket}
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* Error / UAC Elevation Prompt Banner */}
        {errorMsg && (
          <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-800 dark:border-rose-900/60 dark:bg-rose-950/40 dark:text-rose-200">
            <div className="flex items-center gap-2">
              <AlertTriangle className="h-4 w-4 shrink-0" />
              <span>{errorMsg}</span>
            </div>
            {needsElevationPrompt && !isElevated && (
              <button
                type="button"
                onClick={handleRelaunchAsAdmin}
                className="inline-flex items-center gap-1.5 rounded-lg bg-rose-600 px-3 py-1.5 font-medium text-white transition hover:bg-rose-700"
              >
                <Shield className="h-3.5 w-3.5" />
                以管理员身份重启
              </button>
            )}
          </div>
        )}

        {/* Initial Empty State */}
        {!summary && !scanning && (
          <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-slate-300 bg-white/70 px-6 py-20 text-center dark:border-zinc-800 dark:bg-zinc-900/40">
            <div className="mb-4 flex h-14 w-14 items-center justify-center rounded-2xl bg-blue-500/10 text-blue-600 dark:bg-blue-400/15 dark:text-blue-400">
              <Sparkles className="h-7 w-7" />
            </div>
            <h2 className="mb-1.5 text-base font-semibold">StartupCleaner 准备就绪</h2>
            <p className="mb-6 max-w-md text-xs leading-relaxed text-slate-500 dark:text-zinc-400">
              扫描后将自动区分「应用程序」与「后台进程」，按目标是否残留、自动更新/遥测特征标注「建议关闭 / 建议保留」，并支持首字母检索与按厂商分组。
            </p>
            <button
              type="button"
              onClick={() => handleScan()}
              className="inline-flex items-center gap-2 rounded-xl bg-blue-600 px-5 py-2.5 text-sm font-medium text-white shadow-sm shadow-blue-600/20 transition hover:bg-blue-700"
            >
              <RefreshCw className="h-4 w-4" />
              立即扫描启动项
            </button>
          </div>
        )}

        {/* Loading Skeleton */}
        {scanning && !summary && (
          <div className="flex flex-col items-center justify-center rounded-2xl border border-slate-200 bg-white py-20 dark:border-zinc-800 dark:bg-zinc-900/60">
            <Loader2 className="mb-3 h-8 w-8 animate-spin text-blue-600" />
            <p className="text-sm font-medium">正在静默扫描并智能分析启动项...</p>
            <p className="mt-1 text-xs text-slate-500 dark:text-zinc-400">
              正在提取图标、识别残留与自动更新组件
            </p>
          </div>
        )}

        {/* Results: Flat or Vendor-Grouped */}
        {summary && (
          <>
            {filteredItems.length === 0 ? (
              <div className="rounded-xl border border-slate-200 bg-white px-6 py-12 text-center text-sm text-slate-500 dark:border-zinc-800 dark:bg-zinc-900/60 dark:text-zinc-400">
                当前分组或筛选条件下没有匹配项，可切换「应用程序 / 后台进程与服务 / 全部」或清空过滤条件。
              </div>
            ) : groupByVendor ? (
              <div className="space-y-3">
                {vendorGroups.map(([vendor, groupItems]) => {
                  const collapsed = Boolean(collapsedVendors[vendor]);
                  const enabledInGroup = groupItems.filter((i) => i.enabled).length;
                  return (
                    <div
                      key={vendor}
                      className="overflow-hidden rounded-xl border border-slate-200/90 bg-white/60 dark:border-zinc-800/90 dark:bg-zinc-900/50"
                    >
                      <button
                        type="button"
                        onClick={() =>
                          setCollapsedVendors((prev) => ({
                            ...prev,
                            [vendor]: !prev[vendor],
                          }))
                        }
                        className="flex w-full items-center justify-between bg-slate-100/70 px-4 py-2.5 text-left transition hover:bg-slate-100 dark:bg-zinc-800/50 dark:hover:bg-zinc-800"
                      >
                        <div className="flex items-center gap-2">
                          {collapsed ? (
                            <ChevronRight className="h-4 w-4 text-slate-400" />
                          ) : (
                            <ChevronDown className="h-4 w-4 text-slate-400" />
                          )}
                          <Building2 className="h-4 w-4 text-blue-600 dark:text-blue-400" />
                          <span className="text-xs font-semibold text-slate-800 dark:text-zinc-100">
                            {vendor}
                          </span>
                        </div>
                        <div className="flex items-center gap-2 text-[11px] text-slate-500 dark:text-zinc-400">
                          <span>已启用 {enabledInGroup}</span>
                          <span>·</span>
                          <span>共 {groupItems.length} 项</span>
                        </div>
                      </button>

                      {!collapsed && (
                        <div
                          className={
                            viewMode === "card"
                              ? "grid grid-cols-1 gap-3 p-3 md:grid-cols-2 lg:grid-cols-3"
                              : "space-y-2 p-3"
                          }
                        >
                          {groupItems.map((item) => (
                            <StartupItemView
                              key={item.id}
                              item={item}
                              viewMode={viewMode}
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
              <div
                className={
                  viewMode === "card"
                    ? "grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3"
                    : "space-y-2"
                }
              >
                {filteredItems.map((item) => (
                  <StartupItemView
                    key={item.id}
                    item={item}
                    viewMode={viewMode}
                    busy={Boolean(busyItemIds[item.id])}
                    onToggleEnabled={handleToggleEnabled}
                    onToggleBlacklist={handleToggleBlacklist}
                    onRevealPath={handleRevealPath}
                  />
                ))}
              </div>
            )}
          </>
        )}
      </main>

      <UndoDrawer
        open={undoOpen}
        records={undoHistory}
        busyRecordId={busyUndoId}
        onClose={() => setUndoOpen(false)}
        onUndo={handleUndo}
        onClear={handleClearUndo}
      />

      <GuardModal
        open={guardOpen}
        status={guardStatus}
        blacklist={blacklist}
        busyTask={busyGuardTask}
        runningSweep={runningSweep}
        lastSweepReport={lastSweepReport}
        onClose={() => setGuardOpen(false)}
        onToggleGuardTask={handleToggleGuardTask}
        onRunSweepNow={handleRunSweepNow}
        onRemoveBlacklist={handleRemoveBlacklistEntry}
      />

      {toastMsg && (
        <div className="fixed right-5 bottom-5 z-50 rounded-xl border border-slate-200 bg-slate-900 px-4 py-2.5 text-xs font-medium text-white shadow-lg dark:border-zinc-700 dark:bg-zinc-100 dark:text-zinc-900">
          {toastMsg}
        </div>
      )}
    </div>
  );
}
