import { cn } from "@/lib/utils";
import { t } from "@/i18n/de";

export function DateSectionHeader({ label, count, sticky }: { label: string; count: number; sticky: boolean }) {
  return (
    <div
      className={cn(
        "flex h-full items-end gap-2 bg-background/85 px-6 pb-2 backdrop-blur-md",
        sticky && "z-10 shadow-[0_1px_0_var(--border)]",
      )}
    >
      <h2 className="text-base font-semibold">{label}</h2>
      <span className="pb-px text-xs text-muted-foreground">{t.library.projectCount(count)}</span>
    </div>
  );
}
