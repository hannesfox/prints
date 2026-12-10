import { Boxes } from "lucide-react";
import { t } from "@/i18n/de";

/** Übergangsansicht bis zum Bibliotheksraster (M5). */
export function LibraryPlaceholder({ count }: { count: number }) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center">
      <Boxes className="size-10 text-primary" strokeWidth={1.5} />
      <h2 className="text-lg font-semibold">{t.library.projectCount(count)}</h2>
      <p className="max-w-md text-sm text-muted-foreground">{t.library.gridLater}</p>
    </div>
  );
}
