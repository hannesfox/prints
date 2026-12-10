import { TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useChangeLibraryFolder } from "@/hooks/useChangeLibraryFolder";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n/de";

export function LibraryOpenError({ message }: { message: string }) {
  const change = useChangeLibraryFolder();
  return (
    <div className="flex h-full flex-col items-center justify-center gap-4 px-8 text-center">
      <TriangleAlert className="size-10 text-destructive" strokeWidth={1.5} />
      <h2 className="text-lg font-semibold">{t.library.openError}</h2>
      <p className="max-w-md text-sm text-muted-foreground" data-selectable>
        {message}
      </p>
      <Button onClick={change.run} disabled={change.isPending}>
        {t.library.chooseOther}
      </Button>
      {change.error != null && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(change.error)}
        </p>
      )}
    </div>
  );
}
