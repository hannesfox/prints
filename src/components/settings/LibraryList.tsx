import { useState } from "react";
import { Pencil, X } from "lucide-react";
import type { LibraryEntry } from "@/api/types";
import { ConfirmDialog } from "@/components/detail/ConfirmDialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useEditLibraries, useSwitchLibrary } from "@/hooks/useLibraries";
import { useSettings } from "@/hooks/useSettings";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n";

function Row({ library, active, onRemove }: { library: LibraryEntry; active: boolean; onRemove: () => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  const edit = useEditLibraries();
  const switchTo = useSwitchLibrary();
  const importing = useImportStore((s) => s.phase === "running");
  const save = () => {
    const name = draft?.trim();
    if (name && name !== library.name) edit.mutate({ path: library.path, name });
    setDraft(null);
  };
  return (
    <li className="flex items-center gap-2 px-3 py-2">
      <div className="min-w-0 flex-1">
        {draft === null ? (
          <p className="truncate text-sm font-medium">{library.name}</p>
        ) : (
          <Input
            autoFocus
            aria-label={t.project.renameLabel}
            className="h-7"
            value={draft}
            maxLength={60}
            onChange={(e) => setDraft(e.target.value)}
            onBlur={save}
            onKeyDown={(e) => {
              if (e.key === "Enter") save();
              if (e.key === "Escape") {
                e.stopPropagation();
                e.preventDefault();
                setDraft(null);
              }
            }}
          />
        )}
        <p className="truncate text-xs text-muted-foreground" title={library.path}>
          {library.path}
        </p>
      </div>
      <Button
        size="icon-sm"
        variant="ghost"
        aria-label={`${t.project.renameSave}: ${library.name}`}
        onClick={() => setDraft(library.name)}
      >
        <Pencil />
      </Button>
      {active ? (
        <span className="px-2 text-xs font-medium text-primary">{t.libraries.active}</span>
      ) : (
        <>
          <Button
            size="sm"
            variant="secondary"
            aria-label={t.libraries.open(library.name)}
            disabled={importing || switchTo.isPending}
            onClick={() => switchTo.mutate(library.path)}
          >
            {t.project.open}
          </Button>
          <Button size="icon-sm" variant="ghost" aria-label={`${t.libraries.remove}: ${library.name}`} onClick={onRemove}>
            <X />
          </Button>
        </>
      )}
    </li>
  );
}

/** Alle bekannten Bibliotheken: öffnen, umbenennen, aus der Liste nehmen. */
export function LibraryList() {
  const { data: settings } = useSettings();
  const edit = useEditLibraries();
  const [toRemove, setToRemove] = useState<LibraryEntry | null>(null);
  return (
    <div className="space-y-1.5">
      <p className="text-sm font-medium">{t.libraries.title}</p>
      <ul className="divide-y rounded-lg border">
        {(settings?.libraries ?? []).map((l) => (
          <Row key={l.path} library={l} active={l.path === settings?.libraryPath} onRemove={() => setToRemove(l)} />
        ))}
      </ul>
      <ConfirmDialog
        open={toRemove !== null}
        onOpenChange={(o) => !o && setToRemove(null)}
        title={toRemove ? t.libraries.removeTitle(toRemove.name) : ""}
        text={t.libraries.removeText}
        confirmLabel={t.libraries.remove}
        onConfirm={() => toRemove && edit.mutate({ path: toRemove.path, name: null })}
      />
    </div>
  );
}
