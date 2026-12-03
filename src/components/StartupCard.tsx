import {
  AppWindow,
  CheckCircle2,
  Clock,
  Cpu,
  FolderOpen,
  HardDrive,
  Loader2,
  Lock,
  Power,
  ShieldAlert,
  ShieldCheck,
  Terminal,
} from "lucide-react";
import type { CleanupAdvice, StartupCategory, StartupItem } from "../types/startup";

export const CATEGORY_META: Record<
  StartupCategory,
  {
    label: string;
    badgeClass: string;
  }
> = {
  boot_logon: {
    label: "开机自启",
    badgeClass:
      "bg-sky-500/10 text-sky-700 ring-sky-500/20 dark:bg-sky-400/15 dark:text-sky-300 dark:ring-sky-400/25",
  },
  scheduled_task: {
    label: "计划任务",
    badgeClass:
      "bg-amber-500/10 text-amber-700 ring-amber-500/20 dark:bg-amber-400/15 dark:text-amber-300 dark:ring-amber-400/25",
  },
  service: {
    label: "后台服务",
    badgeClass:
      "bg-violet-500/10 text-violet-700 ring-violet-500/20 dark:bg-violet-400/15 dark:text-violet-300 dark:ring-violet-400/25",
  },
  driver: {
    label: "系统驱动",
    badgeClass:
      "bg-rose-500/10 text-rose-700 ring-rose-500/20 dark:bg-rose-400/15 dark:text-rose-300 dark:ring-rose-400/25",
  },
  store_app: {
    label: "商店应用",
    badgeClass:
      "bg-emerald-500/10 text-emerald-700 ring-emerald-500/20 dark:bg-emerald-400/15 dark:text-emerald-300 dark:ring-emerald-400/25",
  },
  other: {
    label: "其他组件",
    badgeClass:
      "bg-slate-500/10 text-slate-700 ring-slate-500/20 dark:bg-zinc-400/15 dark:text-zinc-300 dark:ring-zinc-400/25",
  },
};

export const ADVICE_META: Record<
  CleanupAdvice,
  {
    label: string;
    badgeClass: string;
  }
> = {
  disable_orphaned: {
    label: "残留失效 · 建议关闭",
    badgeClass:
      "bg-rose-500/12 text-rose-700 ring-rose-500/25 dark:bg-rose-500/20 dark:text-rose-300 dark:ring-rose-400/30",
  },
  disable_recommended: {
    label: "建议关闭",
    badgeClass:
      "bg-orange-500/12 text-orange-700 ring-orange-500/25 dark:bg-orange-400/15 dark:text-orange-300 dark:ring-orange-400/30",
  },
  optional: {
    label: "按需自选",
    badgeClass:
      "bg-slate-500/10 text-slate-600 ring-slate-400/20 dark:bg-zinc-700/50 dark:text-zinc-300 dark:ring-zinc-600/40",
  },
  keep_recommended: {
    label: "建议保留",
    badgeClass:
      "bg-teal-500/10 text-teal-700 ring-teal-500/20 dark:bg-teal-400/15 dark:text-teal-300 dark:ring-teal-400/25",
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
  const title = getDisplayTitle(item).trim().replace(/^[^A-Za-z0-9\u4e00-\u9fff]+/, "");
  if (!title) return "#";
  const first = title.charAt(0);
  if (/[A-Za-z]/.test(first)) return first.toUpperCase();
  if (/[\u4e00-\u9fff]/.test(first)) return "中文";
  return "#";
}

function FallbackCategoryIcon({ category }: { category: StartupCategory }) {
  const cls = "h-5 w-5 text-slate-500 dark:text-zinc-400";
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

interface StartupItemViewProps {
  item: StartupItem;
  viewMode: "list" | "card";
  busy: boolean;
  onToggleEnabled: (item: StartupItem) => void;
  onToggleBlacklist: (item: StartupItem) => void;
  onRevealPath: (path: string) => void;
}

export function StartupItemView({
  item,
  viewMode,
  busy,
  onToggleEnabled,
  onToggleBlacklist,
  onRevealPath,
}: StartupItemViewProps) {
  const meta = CATEGORY_META[item.category];
  const adviceMeta = ADVICE_META[item.advice];
  const displayName = getDisplayTitle(item);
  const isProtected = !item.canDisable;

  const actionControls = (
    <div className="flex shrink-0 items-center gap-2">
      {item.imagePath && !item.fileMissing && (
        <button
          type="button"
          onClick={() => onRevealPath(item.imagePath)}
          title="在资源管理器中定位文件"
          className="flex h-8 w-8 items-center justify-center rounded-lg border border-slate-200/80 bg-slate-50 text-slate-500 transition hover:bg-slate-100 hover:text-slate-800 dark:border-zinc-800 dark:bg-zinc-950 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-200"
        >
          <FolderOpen className="h-3.5 w-3.5" />
        </button>
      )}

      {item.canDisable && (
        <button
          type="button"
          disabled={busy}
          onClick={() => onToggleBlacklist(item)}
          title={
            item.inBlacklist
              ? "已加入防复活黑名单（点击移除）"
              : "加入防复活黑名单（软件更新后自动禁用）"
          }
          className={`inline-flex h-8 items-center gap-1 rounded-lg border px-2 text-xs font-medium transition disabled:opacity-50 ${
            item.inBlacklist
              ? "border-indigo-500/30 bg-indigo-500/12 text-indigo-700 hover:bg-indigo-500/20 dark:border-indigo-400/30 dark:bg-indigo-400/15 dark:text-indigo-300"
              : "border-slate-200/80 bg-slate-50 text-slate-600 hover:bg-slate-100 dark:border-zinc-800 dark:bg-zinc-950 dark:text-zinc-400 dark:hover:bg-zinc-800"
          }`}
        >
          <ShieldAlert className="h-3.5 w-3.5" />
          <span className="hidden sm:inline">
            {item.inBlacklist ? "防复活中" : "防复活"}
          </span>
        </button>
      )}

      {isProtected ? (
        <div
          title={item.riskReason ?? "系统核心保护项，禁止修改"}
          className="inline-flex h-8 items-center gap-1 rounded-lg border border-slate-200/80 bg-slate-100/80 px-2.5 text-xs font-medium text-slate-500 dark:border-zinc-800 dark:bg-zinc-800/70 dark:text-zinc-400"
        >
          <Lock className="h-3 w-3" />
          <span>受保护</span>
        </div>
      ) : (
        <button
          type="button"
          role="switch"
          aria-checked={item.enabled}
          disabled={busy}
          onClick={() => onToggleEnabled(item)}
          title={item.enabled ? "点击无损禁用" : "点击恢复启用"}
          className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors disabled:cursor-wait disabled:opacity-60 ${
            item.enabled
              ? "bg-blue-600 hover:bg-blue-700"
              : "bg-slate-300 hover:bg-slate-400 dark:bg-zinc-700 dark:hover:bg-zinc-600"
          }`}
        >
          {busy ? (
            <Loader2 className="mx-auto h-3.5 w-3.5 animate-spin text-white" />
          ) : (
            <span
              className={`inline-block h-4 w-4 transform rounded-full bg-white shadow-xs transition-transform ${
                item.enabled ? "translate-x-6" : "translate-x-1"
              }`}
            />
          )}
        </button>
      )}
    </div>
  );

  if (viewMode === "card") {
    return (
      <div
        className={`flex flex-col justify-between rounded-xl border p-4 shadow-2xs transition ${
          item.enabled
            ? "border-slate-200/90 bg-white hover:border-blue-300/80 hover:shadow-sm dark:border-zinc-800/90 dark:bg-zinc-900/80 dark:hover:border-blue-500/40"
            : "border-slate-200/60 bg-slate-50/80 opacity-80 hover:opacity-100 dark:border-zinc-800/50 dark:bg-zinc-900/40"
        }`}
      >
        <div>
          <div className="flex items-start justify-between gap-3">
            <div className="flex min-w-0 items-center gap-3">
              <div className="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-xl border border-slate-200/80 bg-slate-50 dark:border-zinc-800 dark:bg-zinc-950">
                {item.iconBase64 ? (
                  <img
                    src={item.iconBase64}
                    alt={displayName}
                    className="h-7 w-7 object-contain"
                    loading="lazy"
                  />
                ) : (
                  <FallbackCategoryIcon category={item.category} />
                )}
              </div>
              <div className="min-w-0">
                <h3
                  className="truncate text-sm font-semibold text-slate-900 dark:text-zinc-100"
                  title={item.name}
                >
                  {displayName}
                </h3>
                <p className="truncate text-xs text-slate-500 dark:text-zinc-400">
                  {item.publisher || "未知发布者"}
                </p>
              </div>
            </div>

            <span
              className={`inline-flex shrink-0 items-center rounded-md px-2 py-0.5 text-[11px] font-medium ring-1 ring-inset ${meta.badgeClass}`}
            >
              {item.categoryLabel}
            </span>
          </div>

          <div className="mt-2.5 flex flex-wrap items-center gap-1.5">
            <span
              title={item.adviceReason ?? undefined}
              className={`inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium ring-1 ring-inset ${adviceMeta.badgeClass}`}
            >
              {adviceMeta.label}
            </span>
            {item.tags.map((tag) => (
              <span
                key={tag}
                className="rounded-md bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium text-slate-600 dark:bg-zinc-800 dark:text-zinc-300"
              >
                {tag}
              </span>
            ))}
          </div>

          {(item.adviceReason || item.description) && (
            <p className="mt-2 line-clamp-2 text-xs leading-relaxed text-slate-600 dark:text-zinc-300">
              {item.adviceReason ?? item.description}
            </p>
          )}

          <div className="mt-2.5 space-y-1 rounded-lg bg-slate-100/70 px-2.5 py-2 text-[11px] text-slate-500 dark:bg-zinc-950/70 dark:text-zinc-400">
            <div className="truncate font-mono" title={item.imagePath || item.name}>
              {item.fileMissing ? `[文件已丢失] ${item.imagePath || item.name}` : item.imagePath || item.name}
            </div>
            <div className="truncate font-mono opacity-80" title={item.entryLocation}>
              {item.entryLocation}
            </div>
          </div>
        </div>

        <div className="mt-3.5 flex items-center justify-between gap-2 border-t border-slate-100 pt-3 dark:border-zinc-800/80">
          <div className="flex flex-wrap items-center gap-1.5">
            <span
              className={`inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium ${
                item.enabled
                  ? "bg-emerald-500/10 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300"
                  : "bg-slate-200/80 text-slate-600 dark:bg-zinc-800 dark:text-zinc-400"
              }`}
            >
              {item.enabled ? "已启用" : "已禁用"}
            </span>
            {item.signer.toLowerCase().includes("(verified)") && (
              <span
                title={item.signer}
                className="inline-flex items-center gap-1 rounded-md bg-teal-500/10 px-1.5 py-0.5 text-[11px] font-medium text-teal-700 dark:bg-teal-400/15 dark:text-teal-300"
              >
                {item.isVerifiedMicrosoft ? (
                  <ShieldCheck className="h-3 w-3" />
                ) : (
                  <CheckCircle2 className="h-3 w-3" />
                )}
                已签名
              </span>
            )}
          </div>
          {actionControls}
        </div>
      </div>
    );
  }

  return (
    <div
      className={`group flex items-center justify-between gap-4 rounded-xl border p-3.5 shadow-2xs transition ${
        item.enabled
          ? "border-slate-200/80 bg-white hover:border-blue-300/80 hover:shadow-sm dark:border-zinc-800/80 dark:bg-zinc-900/75 dark:hover:border-blue-500/40"
          : "border-slate-200/60 bg-slate-50/70 opacity-80 hover:opacity-100 dark:border-zinc-800/50 dark:bg-zinc-900/40"
      }`}
    >
      <div className="flex min-w-0 flex-1 items-start gap-3.5">
        <div className="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-slate-200/80 bg-slate-50 dark:border-zinc-800 dark:bg-zinc-950">
          {item.iconBase64 ? (
            <img
              src={item.iconBase64}
              alt={displayName}
              className="h-7 w-7 object-contain"
              loading="lazy"
            />
          ) : (
            <FallbackCategoryIcon category={item.category} />
          )}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-1.5">
            <span
              className="truncate text-sm font-semibold text-slate-900 dark:text-zinc-100"
              title={item.name}
            >
              {displayName}
            </span>

            <span
              className={`inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium ring-1 ring-inset ${meta.badgeClass}`}
            >
              {item.categoryLabel}
            </span>

            <span
              title={item.adviceReason ?? undefined}
              className={`inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium ring-1 ring-inset ${adviceMeta.badgeClass}`}
            >
              {adviceMeta.label}
            </span>

            {item.tags.map((tag) => (
              <span
                key={tag}
                className="rounded-md bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium text-slate-600 dark:bg-zinc-800 dark:text-zinc-300"
              >
                {tag}
              </span>
            ))}

            <span
              className={`inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium ${
                item.enabled
                  ? "bg-emerald-500/10 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300"
                  : "bg-slate-200/70 text-slate-600 dark:bg-zinc-800 dark:text-zinc-400"
              }`}
            >
              {item.enabled ? "已启用" : "已禁用"}
            </span>

            {item.signer.toLowerCase().includes("(verified)") && (
              <span
                title={item.signer}
                className="inline-flex items-center gap-1 rounded-md bg-teal-500/10 px-1.5 py-0.5 text-[11px] font-medium text-teal-700 dark:bg-teal-400/15 dark:text-teal-300"
              >
                {item.isVerifiedMicrosoft ? (
                  <ShieldCheck className="h-3 w-3" />
                ) : (
                  <CheckCircle2 className="h-3 w-3" />
                )}
                {item.publisher || item.signer}
              </span>
            )}
          </div>

          {(item.adviceReason || item.description) && (
            <p className="mt-1 truncate text-xs text-slate-600 dark:text-zinc-300">
              {item.description ? `${item.description}` : ""}
              {item.description && item.adviceReason ? " · " : ""}
              {item.adviceReason ? (
                <span className="text-slate-500 dark:text-zinc-400">{item.adviceReason}</span>
              ) : null}
            </p>
          )}

          <div className="mt-1 flex flex-col gap-0.5 text-[11px] text-slate-500 dark:text-zinc-400">
            {(item.imagePath || item.fileMissing) && (
              <div className="truncate font-mono" title={item.imagePath}>
                <span className="text-slate-400 dark:text-zinc-500">路径: </span>
                {item.fileMissing ? (
                  <span className="text-rose-600 dark:text-rose-400">
                    [目标缺失] {item.imagePath || "(空路径)"}
                  </span>
                ) : (
                  item.imagePath
                )}
              </div>
            )}
            <div className="truncate font-mono" title={item.entryLocation}>
              <span className="text-slate-400 dark:text-zinc-500">位置: </span>
              {item.category === "scheduled_task" ? `${item.entryLocation} → ${item.name}` : item.entryLocation}
            </div>
          </div>
        </div>
      </div>

      {actionControls}
    </div>
  );
}
