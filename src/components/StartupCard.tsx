import { useState } from "react";
import {
  AppWindow,
  ChevronDown,
  ChevronRight,
  Clock,
  Cpu,
  FolderOpen,
  HardDrive,
  Loader2,
  Lock,
  Power,
  ShieldAlert,
  Terminal,
} from "lucide-react";
import type { CleanupAdvice, StartupCategory, StartupItem } from "../types/startup";

export const ADVICE_META: Record<
  CleanupAdvice,
  {
    label: string;
    pillClass: string;
    dotClass: string;
  }
> = {
  disable_orphaned: {
    label: "残留失效",
    pillClass:
      "bg-rose-500/10 text-rose-700 dark:bg-rose-500/15 dark:text-rose-300",
    dotClass: "bg-rose-500",
  },
  disable_recommended: {
    label: "建议关闭",
    pillClass:
      "bg-amber-500/12 text-amber-700 dark:bg-amber-400/15 dark:text-amber-300",
    dotClass: "bg-amber-500",
  },
  optional: {
    label: "按需",
    pillClass:
      "bg-slate-500/10 text-slate-600 dark:bg-zinc-800 dark:text-zinc-400",
    dotClass: "bg-slate-400",
  },
  keep_recommended: {
    label: "建议保留",
    pillClass:
      "bg-emerald-500/10 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300",
    dotClass: "bg-emerald-500",
  },
};

export function getDisplayTitle(item: StartupItem): string {
  if (item.category === "scheduled_task" && item.name.includes("\\")) {
    const parts = item.name.split("\\").filter(Boolean);
    return parts[parts.length - 1] ?? item.name;
  }
  return item.name;
}

export function getInitialBucket(item: StartupItem): string {
  const title = getDisplayTitle(item)
    .trim()
    .replace(/^[^A-Za-z0-9\u4e00-\u9fff]+/, "");
  if (!title) return "#";
  const first = title.charAt(0);
  if (/[A-Za-z]/.test(first)) return first.toUpperCase();
  if (/[\u4e00-\u9fff]/.test(first)) return "中文";
  return "#";
}

function FallbackCategoryIcon({ category }: { category: StartupCategory }) {
  const cls = "h-4.5 w-4.5 text-slate-400 dark:text-zinc-500";
  switch (category) {
    case "boot_logon":
      return <Power className={cls} />;
    case "scheduled_task":
      return <Clock className={cls} />;
    case "service":
      return <Cpu className={cls} />;
    case "driver":
      return <HardDrive className={cls} />;
    case "store_app":
      return <AppWindow className={cls} />;
    default:
      return <Terminal className={cls} />;
  }
}

interface StartupRowProps {
  item: StartupItem;
  busy: boolean;
  onToggleEnabled: (item: StartupItem) => void;
  onToggleBlacklist: (item: StartupItem) => void;
  onRevealPath: (path: string) => void;
}

export function StartupRow({
  item,
  busy,
  onToggleEnabled,
  onToggleBlacklist,
  onRevealPath,
}: StartupRowProps) {
  const [expanded, setExpanded] = useState(false);
  const adviceMeta = ADVICE_META[item.advice];
  const displayName = getDisplayTitle(item);
  const isProtected = !item.canDisable;

  const subtitle =
    item.adviceReason ||
    item.description ||
    item.publisher ||
    item.categoryLabel;

  return (
    <div
      className={`transition-colors ${
        expanded
          ? "bg-slate-50/70 dark:bg-zinc-900/90"
          : "hover:bg-slate-50/60 dark:hover:bg-zinc-800/35"
      }`}
    >
      <div
        onClick={() => setExpanded((prev) => !prev)}
        className="flex cursor-pointer items-center justify-between gap-4 px-4 py-3"
      >
        {/* Left: Icon + Title + Calm 1-Line Reason */}
        <div className="flex min-w-0 flex-1 items-center gap-3">
          <div className="relative flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-xl border border-slate-200/70 bg-slate-50 dark:border-zinc-800 dark:bg-zinc-950">
            {item.iconBase64 ? (
              <img
                src={item.iconBase64}
                alt={displayName}
                className={`h-6 w-6 object-contain transition ${
                  item.enabled ? "" : "opacity-50 grayscale"
                }`}
                loading="lazy"
              />
            ) : (
              <FallbackCategoryIcon category={item.category} />
            )}
          </div>

          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <span
                className={`truncate text-sm font-medium ${
                  item.enabled
                    ? "text-slate-900 dark:text-zinc-100"
                    : "text-slate-400 line-through dark:text-zinc-500"
                }`}
                title={item.name}
              >
                {displayName}
              </span>

              {item.advice !== "optional" && (
                <span
                  className={`shrink-0 rounded-md px-1.5 py-0.5 text-[10px] font-medium ${adviceMeta.pillClass}`}
                >
                  {adviceMeta.label}
                </span>
              )}

              <span className="hidden shrink-0 text-[11px] text-slate-400 sm:inline dark:text-zinc-500">
                {item.categoryLabel}
              </span>
            </div>

            <p className="mt-0.5 truncate text-xs text-slate-500 dark:text-zinc-400">
              {item.publisher ? `${item.publisher} · ` : ""}
              {subtitle}
            </p>
          </div>
        </div>

        {/* Right: Minimal Controls */}
        <div
          className="flex shrink-0 items-center gap-2.5"
          onClick={(e) => e.stopPropagation()}
        >
          {item.canDisable && (
            <button
              type="button"
              disabled={busy}
              onClick={() => onToggleBlacklist(item)}
              title={
                item.inBlacklist
                  ? "已在防复活黑名单（点击移除）"
                  : "加入防复活黑名单"
              }
              className={`rounded-lg px-2 py-1 text-xs font-medium transition disabled:opacity-50 ${
                item.inBlacklist
                  ? "bg-indigo-500/12 text-indigo-700 dark:bg-indigo-400/15 dark:text-indigo-300"
                  : "text-slate-400 hover:bg-slate-200/60 hover:text-slate-700 dark:text-zinc-500 dark:hover:bg-zinc-800 dark:hover:text-zinc-300"
              }`}
            >
              <span className="inline-flex items-center gap-1">
                <ShieldAlert className="h-3.5 w-3.5" />
                <span className="hidden md:inline">
                  {item.inBlacklist ? "守护中" : "防复活"}
                </span>
              </span>
            </button>
          )}

          {isProtected ? (
            <span
              title={item.riskReason ?? "系统核心保护项，禁止修改"}
              className="inline-flex items-center gap-1 rounded-lg bg-slate-100 px-2 py-1 text-[11px] font-medium text-slate-500 dark:bg-zinc-800 dark:text-zinc-400"
            >
              <Lock className="h-3 w-3" />
              <span className="hidden sm:inline">受保护</span>
            </span>
          ) : (
            <button
              type="button"
              role="switch"
              aria-checked={item.enabled}
              disabled={busy}
              onClick={() => onToggleEnabled(item)}
              title={item.enabled ? "点击无损禁用" : "点击恢复启用"}
              className={`relative inline-flex h-5.5 w-10 shrink-0 cursor-pointer items-center rounded-full transition-colors disabled:cursor-wait disabled:opacity-60 ${
                item.enabled
                  ? "bg-blue-600 hover:bg-blue-700"
                  : "bg-slate-300 hover:bg-slate-400 dark:bg-zinc-700 dark:hover:bg-zinc-600"
              }`}
            >
              {busy ? (
                <Loader2 className="mx-auto h-3 w-3 animate-spin text-white" />
              ) : (
                <span
                  className={`inline-block h-4 w-4 transform rounded-full bg-white shadow-xs transition-transform ${
                    item.enabled ? "translate-x-5" : "translate-x-0.5"
                  }`}
                />
              )}
            </button>
          )}

          <button
            type="button"
            onClick={() => setExpanded((prev) => !prev)}
            className="text-slate-400 hover:text-slate-600 dark:text-zinc-500 dark:hover:text-zinc-300"
            aria-label="展开详情"
          >
            {expanded ? (
              <ChevronDown className="h-4 w-4" />
            ) : (
              <ChevronRight className="h-4 w-4" />
            )}
          </button>
        </div>
      </div>

      {/* Progressive Disclosure Details */}
      {expanded && (
        <div className="border-t border-slate-100 bg-slate-50/90 px-4 py-3 pl-16 text-xs dark:border-zinc-800/70 dark:bg-zinc-950/60">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="min-w-0 flex-1 space-y-1">
              {item.imagePath && (
                <div className="truncate font-mono text-[11px] text-slate-600 dark:text-zinc-300">
                  <span className="text-slate-400 dark:text-zinc-500">路径: </span>
                  {item.fileMissing ? `[目标已丢失] ${item.imagePath}` : item.imagePath}
                </div>
              )}
              <div className="truncate font-mono text-[11px] text-slate-500 dark:text-zinc-400">
                <span className="text-slate-400 dark:text-zinc-500">位置: </span>
                {item.category === "scheduled_task"
                  ? `${item.entryLocation} → ${item.name}`
                  : item.entryLocation}
              </div>
              {item.signer && (
                <div className="text-[11px] text-slate-500 dark:text-zinc-400">
                  <span className="text-slate-400 dark:text-zinc-500">签名: </span>
                  {item.signer}
                </div>
              )}
            </div>

            {item.imagePath && !item.fileMissing && (
              <button
                type="button"
                onClick={() => onRevealPath(item.imagePath)}
                className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-300 dark:hover:bg-zinc-800"
              >
                <FolderOpen className="h-3.5 w-3.5" />
                <span>定位文件</span>
              </button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
