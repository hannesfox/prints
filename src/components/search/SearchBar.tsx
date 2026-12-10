import { useEffect, useRef } from "react";
import { Search, X } from "lucide-react";
import { useDetailStore } from "@/store/detail";
import { useSearchStore } from "@/store/search";
import { t } from "@/i18n/de";

/** Suchfeld; Cmd/Strg+F fokussiert, Esc leert. */
export function SearchBar() {
  const { text, setText } = useSearchStore();
  const ref = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        useDetailStore.getState().close();
        ref.current?.focus();
        ref.current?.select();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div className="relative w-full max-w-md" title={t.search.syntaxHint}>
      <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
      <input
        ref={ref}
        type="search"
        value={text}
        aria-label={t.search.label}
        placeholder={t.search.placeholder}
        spellCheck={false}
        autoCorrect="off"
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            setText("");
            e.currentTarget.blur();
          }
        }}
        className="h-8 w-full rounded-md border bg-muted/50 pr-8 pl-8 text-sm outline-none placeholder:text-muted-foreground/70 focus:border-primary focus:bg-background [&::-webkit-search-cancel-button]:hidden"
      />
      {text && (
        <button
          type="button"
          aria-label={t.search.clear}
          onClick={() => setText("")}
          className="absolute top-1/2 right-2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
        >
          <X className="size-4" />
        </button>
      )}
    </div>
  );
}
