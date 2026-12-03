import { History, Loader2, RotateCcw, Trash2, X } from "lucide-react";
import type { BackupRecord } from "../types/startup";

interface UndoDrawerProps {
  open: boolean;
  records: BackupRecord[];
  busyRecordId: string | null;
  onClose: () => void;
  onUndo: (recordId: string) => void;
  onClear: () => void;
}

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

export function UndoDrawer({
  open,
  records,
  busyRecordId,
  onClose,
  onUndo,
  onClear,
}: UndoDrawerProps) {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-40 flex justify-end bg-slate-950/35 backdrop-blur-xs">
      <div className="flex h-full w-full max-w-md flex-col border-l border-slate-200 bg-white shadow-2xl dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-center justify-between border-b border-slate-200 px-5 py-4 dark:border-zinc-800">
          <div className="flex items-center gap-2.5">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-amber-500/10 text-amber-600 dark:bg-amber-400/15 dark:text-amber-300">
              <History className="h-4 w-4" />
            </div>
            <div>
              <h2 className="text-sm font-semibold">变更备份与撤销历史</h2>
              <p className="text-[11px] text-slate-500 dark:text-zinc-400">
                每次修改均会先备份原始状态至本地 JSON，支持一键无损回滚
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

        <div className="flex-1 space-y-2.5 overflow-y-auto p-4">
          {records.length === 0 ? (
            <div className="flex h-full flex-col items-center justify-center text-center text-xs text-slate-500 dark:text-zinc-400">
              <History className="mb-2 h-8 w-8 opacity-40" />
              <p>暂无操作记录</p>
              <p className="mt-1 opacity-75">禁用或恢复启动项后，可在此随时撤销</p>
            </div>
          ) : (
            records.map((rec) => {
              const isBusy = busyRecordId === rec.recordId;
              return (
                <div
                  key={rec.recordId}
                  className={`rounded-xl border p-3.5 transition ${
                    rec.reverted
                      ? "border-slate-200/60 bg-slate-50/70 opacity-65 dark:border-zinc-800/60 dark:bg-zinc-950/40"
                      : "border-slate-200 bg-white dark:border-zinc-800 dark:bg-zinc-950/70"
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span className="truncate text-xs font-semibold text-slate-900 dark:text-zinc-100">
                          {rec.name}
                        </span>
                        <span
                          className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                            rec.action === "disable"
                              ? "bg-rose-500/10 text-rose-700 dark:bg-rose-400/15 dark:text-rose-300"
                              : "bg-emerald-500/10 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300"
                          }`}
                        >
                          {rec.action === "disable" ? "无损禁用" : "恢复启用"}
                        </span>
                        <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] text-slate-600 dark:bg-zinc-800 dark:text-zinc-300">
                          {rec.source}
                        </span>
                      </div>
                      <p className="mt-1 text-[11px] text-slate-500 dark:text-zinc-400">
                        {rec.categoryLabel} · 原状态: {rec.originalStateLabel}
                      </p>
                      <p className="mt-0.5 truncate font-mono text-[10px] text-slate-400 dark:text-zinc-500">
                        {rec.entryLocation}
                      </p>
                    </div>

                    {rec.reverted ? (
                      <span className="shrink-0 rounded-md bg-slate-200/70 px-2 py-1 text-[11px] text-slate-500 dark:bg-zinc-800 dark:text-zinc-400">
                        已撤销
                      </span>
                    ) : (
                      <button
                        type="button"
                        disabled={isBusy}
                        onClick={() => onUndo(rec.recordId)}
                        className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-blue-500/30 bg-blue-500/10 px-2.5 py-1 text-xs font-medium text-blue-700 transition hover:bg-blue-500/20 disabled:opacity-50 dark:border-blue-400/30 dark:bg-blue-400/15 dark:text-blue-300"
                      >
                        {isBusy ? (
                          <Loader2 className="h-3 w-3 animate-spin" />
                        ) : (
                          <RotateCcw className="h-3 w-3" />
                        )}
                        撤销
                      </button>
                    )}
                  </div>

                  <div className="mt-2 text-[10px] text-slate-400 dark:text-zinc-500">
                    {formatTime(rec.timestampUnix)}
                  </div>
                </div>
              );
            })
          )}
        </div>

        {records.length > 0 && (
          <div className="flex items-center justify-between border-t border-slate-200 px-5 py-3 dark:border-zinc-800">
            <span className="text-xs text-slate-500 dark:text-zinc-400">
              共 {records.length} 条记录
            </span>
            <button
              type="button"
              onClick={onClear}
              className="inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium text-rose-600 transition hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-950/40"
            >
              <Trash2 className="h-3.5 w-3.5" />
              清空日志
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
