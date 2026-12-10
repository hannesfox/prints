import { Box } from "lucide-react";
import { t } from "@/i18n/de";

export function EmptyLibrary({ folder }: { folder: string }) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-4 px-8 text-center">
      <div className="flex size-20 items-center justify-center rounded-3xl bg-primary/10 text-primary">
        <Box className="size-10" strokeWidth={1.5} />
      </div>
      <h2 className="text-lg font-semibold">{t.library.emptyTitle}</h2>
      <p className="max-w-md text-sm text-muted-foreground">
        {t.library.emptyText(folder)}
      </p>
    </div>
  );
}
