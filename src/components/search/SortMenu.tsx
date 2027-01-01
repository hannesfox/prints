import { ArrowDownUp } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { type SortChoice, useSearchStore } from "@/store/search";
import { t } from "@/i18n";

const SORTS: SortChoice[] = ["auto", "createdDesc", "updatedDesc", "nameAsc", "printTimeDesc", "weightDesc", "versionsDesc"];

export function SortMenu() {
  const { sort, setSort } = useSearchStore();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-sm" aria-label={`${t.search.sort}: ${t.search.sorts[sort]}`} title={t.search.sorts[sort]}>
          <ArrowDownUp />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuLabel>{t.search.sort}</DropdownMenuLabel>
        <DropdownMenuRadioGroup value={sort} onValueChange={(v) => setSort(v as SortChoice)}>
          {SORTS.map((s) => (
            <DropdownMenuRadioItem key={s} value={s}>
              {t.search.sorts[s]}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
