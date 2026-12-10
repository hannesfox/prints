import { useEffect, useState } from "react";
import type { VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { useSetLabel } from "@/hooks/useDetail";
import { t } from "@/i18n/de";

export function LabelDialog({ version, onClose }: { version: VersionInfo | null; onClose: () => void }) {
  const [value, setValue] = useState("");
  const setLabel = useSetLabel();
  useEffect(() => setValue(version?.label ?? ""), [version]);

  const submit = (label: string | null) => {
    if (version) setLabel.mutate({ versionId: version.id, label });
    onClose();
  };

  return (
    <Dialog open={version !== null} onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-sm">
        <DialogHeader>
          <DialogTitle>{t.versions.labelTitle}</DialogTitle>
        </DialogHeader>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            submit(value.trim() || null);
          }}
        >
          <Input
            autoFocus
            value={value}
            maxLength={80}
            placeholder={t.versions.labelPlaceholder}
            aria-label={t.versions.labelTitle}
            onChange={(e) => setValue(e.target.value)}
          />
          <DialogFooter className="mt-4">
            {version?.label && (
              <Button type="button" variant="ghost" className="mr-auto" onClick={() => submit(null)}>
                {t.versions.labelRemove}
              </Button>
            )}
            <Button type="submit">{t.versions.labelSave}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
