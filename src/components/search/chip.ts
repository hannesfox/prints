import { cn } from "@/lib/utils";

export const chipClass = (active: boolean) =>
  cn(
    "inline-flex h-7 shrink-0 items-center gap-1 rounded-full border px-3 text-xs transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-primary",
    active
      ? "border-primary/40 bg-primary/10 font-medium text-primary"
      : "bg-background text-muted-foreground hover:text-foreground",
  );
