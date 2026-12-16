import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { t } from "@/i18n";

interface Props {
  title: string;
  description?: string;
  initial: string;
  submitLabel: string;
  busy?: boolean;
  onSubmit: (name: string) => void;
  onClose: () => void;
}

/** Name eingeben (Album anlegen oder umbenennen). */
export function AlbumNameDialog({ title, description, initial, submitLabel, busy, onSubmit, onClose }: Props) {
  const [name, setName] = useState(initial);
  const trimmed = name.trim();
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          className="grid gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            if (trimmed) onSubmit(trimmed);
          }}
        >
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
            {description && <DialogDescription>{description}</DialogDescription>}
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor="album-name">{t.albums.name}</Label>
            <Input
              id="album-name"
              value={name}
              autoFocus
              maxLength={100}
              placeholder={t.albums.namePlaceholder}
              onFocus={(e) => e.currentTarget.select()}
              onChange={(e) => setName(e.target.value)}
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={onClose}>
              {t.common.cancel}
            </Button>
            <Button type="submit" disabled={!trimmed || busy}>
              {submitLabel}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
