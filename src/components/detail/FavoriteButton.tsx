import { Heart } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useSetFavorite } from "@/hooks/useAnnotations";
import { cn } from "@/lib/utils";
import { t } from "@/i18n/de";

export function FavoriteButton({ id, favorite }: { id: string; favorite: boolean }) {
  const set = useSetFavorite();
  const label = favorite ? t.annotations.favoriteRemove : t.annotations.favoriteAdd;
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={label}
      aria-pressed={favorite}
      title={label}
      onClick={() => set.mutate({ id, favorite: !favorite })}
    >
      <Heart className={cn("transition-colors duration-150", favorite && "fill-red-500 text-red-500")} />
    </Button>
  );
}
