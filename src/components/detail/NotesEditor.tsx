import { useEffect, useRef, useState } from "react";
import { useSetNotes } from "@/hooks/useAnnotations";
import { t } from "@/i18n/de";

const AUTOSAVE_MS = 800;

/**
 * Notizen mit automatischem Speichern (nach kurzer Pause und beim Verlassen).
 * Pro Projekt neu einhängen (`key={projectId}`), damit beim Wechsel die alten
 * Notizen sicher beim alten Projekt landen.
 */
export function NotesEditor({ projectId, notes }: { projectId: string; notes: string }) {
  const [value, setValue] = useState(notes);
  const saved = useRef(notes);
  const setNotes = useSetNotes();
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  // Änderung von außen übernehmen, solange hier nichts ungespeichert ist
  useEffect(() => {
    setValue((current) => (current === saved.current ? notes : current));
    saved.current = notes;
  }, [notes]);

  const flush = (text: string) => {
    clearTimeout(timer.current);
    if (text === saved.current) return;
    saved.current = text;
    setNotes.mutate({ id: projectId, text });
  };

  // Beim Schließen noch speichern
  const latest = useRef({ value, flush });
  latest.current = { value, flush };
  useEffect(() => () => latest.current.flush(latest.current.value), []);

  const dirty = value !== saved.current;
  return (
    <div className="space-y-1">
      <textarea
        value={value}
        rows={4}
        maxLength={20000}
        aria-label={t.detail.notes}
        placeholder={t.annotations.notesPlaceholder}
        className="w-full resize-y rounded-md border bg-background px-2 py-1.5 text-sm outline-none focus:border-primary"
        onChange={(e) => {
          const text = e.target.value;
          setValue(text);
          clearTimeout(timer.current);
          timer.current = setTimeout(() => flush(text), AUTOSAVE_MS);
        }}
        onBlur={() => flush(value)}
      />
      <p aria-live="polite" className="h-4 text-right text-[11px] text-muted-foreground">
        {setNotes.isPending || dirty ? t.annotations.notesSaving : setNotes.isSuccess ? t.annotations.notesSaved : ""}
      </p>
    </div>
  );
}
