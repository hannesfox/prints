import type { ReactNode } from "react";

/** Abschnittsüberschrift der Seitenleiste. */
export function SectionTitle({ children }: { children: ReactNode }) {
  return (
    <h2 className="px-2 pt-4 pb-1 text-[11px] font-semibold tracking-wide text-muted-foreground uppercase">
      {children}
    </h2>
  );
}
