import {
  CheckCircle2,
  Loader2,
  Play,
  ShieldAlert,
  ShieldCheck,
  Trash2,
  X,
} from "lucide-react";
import type { BlacklistEntry, GuardRunReport, GuardStatus } from "../types/startup";

interface GuardModalProps {
  open: boolean;
  status: GuardStatus | null;
  blacklist: BlacklistEntry[];
  busyTask: boolean;
  runningSweep: boolean;
  lastSweepReport: GuardRunReport | null;
  onClose: () => void;
  onToggleGuardTask: (enable: boolean) => void;
  onRunSweepNow: () => void;
  onRemoveBlacklist: (entry: BlacklistEntry) => void;
}

function formatTime(unixSecs: number): string {
  if (!unixSecs) return "-";
  return new Date(unixSecs * 1000).toLocaleString("zh-CN", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export function GuardModal({
  open,
  status,
  blacklist,
  busyTask,
  runningSweep,
  lastSweepReport,
  onClose,
  onToggleGuardTask,
  onRunSweepNow,
  onRemoveBlacklist,
}: GuardModalProps) {
  if (!open) return null;

  const report = lastSweepReport ?? status?.lastRun ?? null;
  const registered = status?.taskRegistered ?? false;

  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-slate-950/40 p-4 backdrop-blur-xs">
      <div className="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-2xl dark:border-zinc-800 dark:bg-zinc-900">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-slate-200 px-6 py-4 dark:border-zinc-800">
          <div className="flex items-center gap-3">
            <div
              className={`flex h-9 w-9 items-center justify-center rounded-xl ${
                registered
                  ? "bg-emerald-500/12 text-emerald-600 dark:bg-emerald-400/15 dark:text-emerald-300"
                  : "bg-indigo-500/12 text-indigo-600 dark:bg-indigo-400/15 dark:text-indigo-300"
              }`}
            >
              {registered ? (
                <ShieldCheck className="h-5 w-5" />
              ) : (
                <ShieldAlert className="h-5 w-5" />
              )}
            </div>
            <div>
              <h2 className="text-base font-semibold">防复活静默巡检器 (CleanerGuard)</h2>
              <p className="text-xs text-slate-500 dark:text-zinc-400">
                主程序平时零驻留 · 仅在登录时免 UAC 静默巡检并秒级退出
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-400 transition hover:bg-slate-100 hover:text-slate-700 dark:hover:bg-zinc-800 dark:hover:text-zinc-200"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex-1 space-y-5 overflow-y-auto p-6">
          {/* Task Registration Toggle */}
          <div className="flex items-center justify-between gap-4 rounded-xl border border-slate-200 bg-slate-50/80 p-4 dark:border-zinc-800 dark:bg-zinc-950/60">
            <div>
              <div className="flex items-center gap-2">
                <span className="text-sm font-semibold">启用开机防复活守护</span>
                <span
                  className={`rounded-md px-2 py-0.5 text-[11px] font-medium ${
                    registered
                      ? "bg-emerald-500/10 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300"
                      : "bg-slate-200 text-slate-600 dark:bg-zinc-800 dark:text-zinc-400"
                  }`}
                >
                  {registered ? "计划任务已注册" : "未启用"}
                </span>
              </div>
              <p className="mt-1 text-xs text-slate-500 dark:text-zinc-400">
                注册 <code className="rounded bg-slate-200/70 px-1 dark:bg-zinc-800">\StartupCleanerGuard</code>{" "}
                任务（触发器: <code className="rounded bg-slate-200/70 px-1 dark:bg-zinc-800">AtLogOn</code>，权限:{" "}
                <code className="rounded bg-slate-200/70 px-1 dark:bg-zinc-800">HighestAvailable</code>）。
              </p>
            </div>

            <button
              type="button"
              role="switch"
              aria-checked={registered}
              disabled={busyTask}
              onClick={() => onToggleGuardTask(!registered)}
              className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors disabled:opacity-60 ${
                registered ? "bg-emerald-600" : "bg-slate-300 dark:bg-zinc-700"
              }`}
            >
              {busyTask ? (
                <Loader2 className="mx-auto h-3.5 w-3.5 animate-spin text-white" />
              ) : (
                <span
                  className={`inline-block h-4 w-4 transform rounded-full bg-white shadow-xs transition-transform ${
                    registered ? "translate-x-6" : "translate-x-1"
                  }`}
                />
              )}
            </button>
          </div>

          {/* Last Run Telemetry & Manual Sweep */}
          <div className="rounded-xl border border-slate-200 p-4 dark:border-zinc-800">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <h3 className="text-xs font-semibold tracking-wide text-slate-700 uppercase dark:text-zinc-300">
                  巡检运行状态
                </h3>
                {report ? (
                  <p className="mt-1 text-xs text-slate-600 dark:text-zinc-300">
                    最近运行: {formatTime(report.timestampUnix)} · 耗时{" "}
                    <span className="font-semibold text-emerald-600 dark:text-emerald-400">
                      {report.elapsedMs} ms
                    </span>{" "}
                    · 检查 {report.checkedCount} 项 · 拦截复活{" "}
                    <span className="font-semibold text-indigo-600 dark:text-indigo-400">
                      {report.blockedItems.length}
                    </span>{" "}
                    项
                  </p>
                ) : (
                  <p className="mt-1 text-xs text-slate-500 dark:text-zinc-400">
                    尚未执行过巡检，可点击右侧按钮立即实测耗时与拦截效果
                  </p>
                )}
              </div>

              <button
                type="button"
                disabled={runningSweep}
                onClick={onRunSweepNow}
                className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-medium text-white transition hover:bg-indigo-700 disabled:opacity-60"
              >
                {runningSweep ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Play className="h-3.5 w-3.5" />
                )}
                {runningSweep ? "巡检中..." : "立即执行一次巡检"}
              </button>
            </div>

            {report && report.blockedItems.length > 0 && (
              <div className="mt-3 flex flex-wrap gap-1.5 rounded-lg bg-emerald-500/8 p-2.5 text-xs text-emerald-700 dark:text-emerald-300">
                <CheckCircle2 className="h-4 w-4 shrink-0" />
                <span>已自动压制复活项：{report.blockedItems.join("、")}</span>
              </div>
            )}

            {report && report.errors.length > 0 && (
              <div className="mt-2 rounded-lg bg-rose-500/10 p-2.5 text-xs text-rose-700 dark:text-rose-300">
                部分项需要更高权限：{report.errors.join("；")}
              </div>
            )}
          </div>

          {/* Blacklist Items */}
          <div>
            <div className="mb-2 flex items-center justify-between">
              <h3 className="text-xs font-semibold tracking-wide text-slate-700 uppercase dark:text-zinc-300">
                防复活黑名单 ({blacklist.length})
              </h3>
              {status?.guardExePath && (
                <span
                  className="max-w-xs truncate font-mono text-[10px] text-slate-400 dark:text-zinc-500"
                  title={status.guardExePath}
                >
                  {status.guardExePath}
                </span>
              )}
            </div>

            {blacklist.length === 0 ? (
              <div className="rounded-xl border border-dashed border-slate-200 px-4 py-8 text-center text-xs text-slate-500 dark:border-zinc-800 dark:text-zinc-400">
                黑名单为空。在启动项列表中点击「防复活」按钮，即可将顽固自启项加入开机静默拦截名单。
              </div>
            ) : (
              <div className="space-y-2">
                {blacklist.map((entry) => (
                  <div
                    key={entry.itemId}
                    className="flex items-center justify-between gap-3 rounded-xl border border-slate-200/80 bg-slate-50/60 px-3.5 py-2.5 dark:border-zinc-800 dark:bg-zinc-950/60"
                  >
                    <div className="min-w-0">
                      <div className="truncate text-xs font-semibold text-slate-900 dark:text-zinc-100">
                        {entry.name}
                      </div>
                      <div className="truncate font-mono text-[11px] text-slate-500 dark:text-zinc-400">
                        {entry.entryLocation}
                      </div>
                    </div>
                    <button
                      type="button"
                      onClick={() => onRemoveBlacklist(entry)}
                      title="移出黑名单"
                      className="rounded-lg p-1.5 text-slate-400 transition hover:bg-rose-50 hover:text-rose-600 dark:hover:bg-rose-950/40 dark:hover:text-rose-400"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
