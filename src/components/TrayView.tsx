import { useMemo, useState } from "react";
import {
  AppWindow,
  FolderOpen,
  Loader2,
  PowerOff,
  RefreshCw,
  ShieldAlert,
} from "lucide-react";
import type { StartupItem, TrayAppItem } from "../types/startup";

interface TrayViewProps {
  trayApps: TrayAppItem[];
  startupItems: StartupItem[];
  refreshing: boolean;
  busyItemIds: Record<string, boolean>;
  busyTrayPaths: Record<string, boolean>;
  onRefreshTray: () => void;
  onToggleEnabled: (item: StartupItem) => void;
  onToggleBlacklist: (item: StartupItem) => void;
  onTerminateTray: (tray: TrayAppItem) => void;
  onRevealPath: (path: string) => void;
}

export function TrayView({
  trayApps,
  startupItems,
  refreshing,
  busyItemIds,
  busyTrayPaths,
  onRefreshTray,
  onToggleEnabled,
  onToggleBlacklist,
  onTerminateTray,
  onRevealPath,
}: TrayViewProps) {
  const [selectedTrayId, setSelectedTrayId] = useState<string | null>(null);

  const startupMap = useMemo(() => {
    const map = new Map<string, StartupItem>();
    for (const item of startupItems) {
      map.set(item.id, item);
    }
    return map;
  }, [startupItems]);

  return (
    <div className="space-y-5">
      {/* Visual Taskbar Tray Dock */}
      <div className="rounded-2xl border border-slate-200/80 bg-white p-4 shadow-2xs dark:border-zinc-800/80 dark:bg-zinc-900/75">
        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-xs font-semibold text-slate-800 dark:text-zinc-200">
              实时任务栏托盘映射（点击图标快速定位）
            </h3>
            <p className="text-[11px] text-slate-500 dark:text-zinc-400">
              绿点表示已关联开机自启项，可直接在下方一键关闭自启或退出当前托盘进程
            </p>
          </div>
          <button
            type="button"
            disabled={refreshing}
            onClick={onRefreshTray}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100 disabled:opacity-60 dark:border-zinc-800 dark:bg-zinc-950 dark:text-zinc-300 dark:hover:bg-zinc-800"
          >
            {refreshing ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <RefreshCw className="h-3.5 w-3.5" />
            )}
            <span>刷新当前托盘</span>
          </button>
        </div>

        {trayApps.length === 0 ? (
          <div className="rounded-xl bg-slate-50 px-4 py-6 text-center text-xs text-slate-500 dark:bg-zinc-950/60 dark:text-zinc-400">
            未检测到运行中的托盘应用，请点击「刷新当前托盘」或「重新扫描」。
          </div>
        ) : (
          <div className="flex flex-wrap items-center gap-2 rounded-xl border border-slate-200/70 bg-slate-100/70 p-2.5 dark:border-zinc-800 dark:bg-zinc-950/80">
            {trayApps.map((tray) => {
              const linked = tray.matchedStartupIds
                .map((id) => startupMap.get(id))
                .filter((x): x is StartupItem => Boolean(x));
              const hasActiveStartup = linked.some((s) => s.enabled);
              const selected = selectedTrayId === tray.id;

              return (
                <button
                  key={tray.id}
                  type="button"
                  onClick={() =>
                    setSelectedTrayId((prev) => (prev === tray.id ? null : tray.id))
                  }
                  title={`${tray.displayName} (${tray.processName})`}
                  className={`relative flex items-center gap-2 rounded-xl border px-2.5 py-1.5 text-xs transition ${
                    selected
                      ? "border-blue-500 bg-white text-slate-950 shadow-xs dark:border-blue-400 dark:bg-zinc-800 dark:text-white"
                      : "border-transparent bg-white/75 text-slate-700 hover:bg-white dark:bg-zinc-900/80 dark:text-zinc-300 dark:hover:bg-zinc-800"
                  }`}
                >
                  <span className="relative flex h-6 w-6 shrink-0 items-center justify-center">
                    {tray.iconBase64 ? (
                      <img
                        src={tray.iconBase64}
                        alt={tray.displayName}
                        className="h-5 w-5 object-contain"
                      />
                    ) : (
                      <AppWindow className="h-4 w-4 text-slate-400" />
                    )}
                    {linked.length > 0 && (
                      <span
                        className={`absolute -right-0.5 -bottom-0.5 h-2 w-2 rounded-full ring-2 ring-white dark:ring-zinc-900 ${
                          hasActiveStartup
                            ? "bg-emerald-500"
                            : "bg-slate-400 dark:bg-zinc-600"
                        }`}
                      />
                    )}
                  </span>
                  <span className="max-w-[110px] truncate font-medium">
                    {tray.displayName}
                  </span>
                </button>
              );
            })}
          </div>
        )}
      </div>

      {/* Live Tray Cards */}
      <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
        {trayApps
          .filter((t) => !selectedTrayId || t.id === selectedTrayId)
          .map((tray) => {
            const linked = tray.matchedStartupIds
              .map((id) => startupMap.get(id))
              .filter((x): x is StartupItem => Boolean(x));
            const terminating = Boolean(busyTrayPaths[tray.exePath]);

            return (
              <div
                key={tray.id}
                className="flex flex-col justify-between rounded-2xl border border-slate-200/80 bg-white p-4 shadow-2xs transition hover:border-slate-300 dark:border-zinc-800/80 dark:bg-zinc-900/75 dark:hover:border-zinc-700"
              >
                <div>
                  {/* Card Top */}
                  <div className="flex items-start justify-between gap-3">
                    <div className="flex min-w-0 items-center gap-3">
                      <div className="flex h-11 w-11 shrink-0 items-center justify-center overflow-hidden rounded-xl border border-slate-200/80 bg-slate-50 dark:border-zinc-800 dark:bg-zinc-950">
                        {tray.iconBase64 ? (
                          <img
                            src={tray.iconBase64}
                            alt={tray.displayName}
                            className="h-7 w-7 object-contain"
                          />
                        ) : (
                          <AppWindow className="h-5 w-5 text-slate-400" />
                        )}
                      </div>
                      <div className="min-w-0">
                        <div className="flex items-center gap-2">
                          <h4 className="truncate text-sm font-semibold text-slate-900 dark:text-zinc-100">
                            {tray.displayName}
                          </h4>
                          <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] text-slate-500 dark:bg-zinc-800 dark:text-zinc-400">
                            {tray.pids.length} 进程
                          </span>
                        </div>
                        <p
                          className="mt-0.5 truncate font-mono text-[11px] text-slate-400 dark:text-zinc-500"
                          title={tray.exePath}
                        >
                          {tray.processName}
                        </p>
                      </div>
                    </div>

                    <div className="flex shrink-0 items-center gap-1.5">
                      <button
                        type="button"
                        onClick={() => onRevealPath(tray.exePath)}
                        title="定位程序文件"
                        className="flex h-7.5 w-7.5 items-center justify-center rounded-lg border border-slate-200/80 text-slate-500 transition hover:bg-slate-100 dark:border-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800"
                      >
                        <FolderOpen className="h-3.5 w-3.5" />
                      </button>

                      {tray.canTerminate && (
                        <button
                          type="button"
                          disabled={terminating}
                          onClick={() => onTerminateTray(tray)}
                          title="立即退出该托盘运行进程"
                          className="inline-flex h-7.5 items-center gap-1 rounded-lg border border-rose-200 bg-rose-50 px-2 text-[11px] font-medium text-rose-700 transition hover:bg-rose-100 disabled:opacity-50 dark:border-rose-900/60 dark:bg-rose-950/40 dark:text-rose-300 dark:hover:bg-rose-900/50"
                        >
                          {terminating ? (
                            <Loader2 className="h-3 w-3 animate-spin" />
                          ) : (
                            <PowerOff className="h-3 w-3" />
                          )}
                          <span>退出托盘</span>
                        </button>
                      )}
                    </div>
                  </div>

                  {/* Correlated Startup Entries */}
                  <div className="mt-3.5 space-y-2 border-t border-slate-100 pt-3 dark:border-zinc-800/80">
                    {linked.length === 0 ? (
                      <div className="rounded-lg bg-slate-50 px-3 py-2 text-xs text-slate-500 dark:bg-zinc-950/60 dark:text-zinc-400">
                        未检测到关联的开机自启项（当前为手动启动或临时运行）
                      </div>
                    ) : (
                      linked.map((st) => {
                        const busy = Boolean(busyItemIds[st.id]);
                        return (
                          <div
                            key={st.id}
                            className="flex items-center justify-between gap-2 rounded-xl border border-slate-200/70 bg-slate-50/70 px-3 py-2 dark:border-zinc-800 dark:bg-zinc-950/60"
                          >
                            <div className="min-w-0">
                              <div className="flex items-center gap-1.5">
                                <span className="truncate text-xs font-medium text-slate-800 dark:text-zinc-200">
                                  {st.name}
                                </span>
                                <span className="rounded bg-white px-1.5 py-0.5 text-[10px] text-slate-500 ring-1 ring-slate-200/80 dark:bg-zinc-900 dark:text-zinc-400 dark:ring-zinc-800">
                                  {st.categoryLabel}
                                </span>
                              </div>
                              <p
                                className="mt-0.5 truncate font-mono text-[10px] text-slate-400 dark:text-zinc-500"
                                title={st.entryLocation}
                              >
                                {st.entryLocation}
                              </p>
                            </div>

                            <div className="flex shrink-0 items-center gap-1.5">
                              {st.canDisable && (
                                <button
                                  type="button"
                                  disabled={busy}
                                  onClick={() => onToggleBlacklist(st)}
                                  title={
                                    st.inBlacklist
                                      ? "已在防复活黑名单"
                                      : "加入防复活黑名单"
                                  }
                                  className={`rounded-md p-1.5 transition ${
                                    st.inBlacklist
                                      ? "bg-indigo-500/15 text-indigo-600 dark:text-indigo-300"
                                      : "text-slate-400 hover:bg-slate-200/70 dark:hover:bg-zinc-800"
                                  }`}
                                >
                                  <ShieldAlert className="h-3.5 w-3.5" />
                                </button>
                              )}

                              {st.canDisable && (
                                <button
                                  type="button"
                                  disabled={busy}
                                  onClick={() => onToggleEnabled(st)}
                                  className={`inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium transition disabled:opacity-50 ${
                                    st.enabled
                                      ? "bg-slate-900 text-white hover:bg-rose-600 dark:bg-zinc-100 dark:text-zinc-900 dark:hover:bg-rose-500 dark:hover:text-white"
                                      : "bg-emerald-500/12 text-emerald-700 hover:bg-emerald-500/20 dark:bg-emerald-400/15 dark:text-emerald-300"
                                  }`}
                                >
                                  {busy && <Loader2 className="h-3 w-3 animate-spin" />}
                                  <span>{st.enabled ? "禁止自启" : "恢复自启"}</span>
                                </button>
                              )}
                            </div>
                          </div>
                        );
                      })
                    )}
                  </div>
                </div>
              </div>
            );
          })}
      </div>
    </div>
  );
}
