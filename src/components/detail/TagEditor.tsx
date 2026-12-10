import { useId, useState } from "react";
import { X } from "lucide-react";
import { useFacets, useSetTags } from "@/hooks/useAnnotations";
import { t } from "@/i18n/de";

/** Tags als Chips; Enter/Komma fügt hinzu, Rücktaste im leeren Feld entfernt den letzten. */
export function TagEditor({ projectId, tags }: { projectId: string; tags: string[] }) {
  const [input, setInput] = useState("");
  const setTags = useSetTags();
  const { data: facets } = useFacets();
  const listId = useId();
  const save = (next: string[]) => setTags.mutate({ id: projectId, tags: next });

  const add = (raw: string) => {
    const tag = raw.trim().replace(/^#/, "");
    setInput("");
    if (!tag || tags.some((x) => x.toLowerCase() === tag.toLowerCase())) return;
    save([...tags, tag]);
  };

  const suggestions = (facets?.tags ?? []).filter((f) => !tags.some((x) => x.toLowerCase() === f.value.toLowerCase()));

  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {tags.map((tag) => (
        <span key={tag} className="inline-flex items-center gap-0.5 rounded-md bg-muted py-0.5 pr-0.5 pl-2 text-xs">
          #{tag}
          <button
            type="button"
            aria-label={t.annotations.tagRemove(tag)}
            className="rounded p-0.5 text-muted-foreground hover:bg-background hover:text-foreground"
            onClick={() => save(tags.filter((x) => x !== tag))}
          >
            <X className="size-3" />
          </button>
        </span>
      ))}
      <input
        value={input}
        list={listId}
        maxLength={40}
        aria-label={t.annotations.tagInput}
        placeholder={t.annotations.tagPlaceholder}
        className="h-6 min-w-24 flex-1 bg-transparent text-xs outline-none placeholder:text-muted-foreground/70"
        onChange={(e) => {
          const v = e.target.value;
          if (v.endsWith(",")) add(v.slice(0, -1));
          else setInput(v);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            add(input);
          } else if (e.key === "Backspace" && input === "" && tags.length > 0) {
            save(tags.slice(0, -1));
          }
        }}
        onBlur={() => input.trim() && add(input)}
      />
      <datalist id={listId}>
        {suggestions.map((s) => (
          <option key={s.value} value={s.value} />
        ))}
      </datalist>
    </div>
  );
}
