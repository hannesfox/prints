import { useRef } from "react";
import { Box, Image, RotateCcw, Upload } from "lucide-react";
import type { FileInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useSetCover } from "@/hooks/useCover";
import { t } from "@/i18n";

interface Props {
  projectId: string;
  /** Gerade gewählte Datei */
  file: FileInfo | null;
}

/** Titelbild der Kachel: gewählte Datei, eigenes Foto oder automatisch. */
export function CoverMenu({ projectId, file }: Props) {
  const input = useRef<HTMLInputElement>(null);
  const cover = useSetCover(projectId);
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="xs" variant="ghost" disabled={cover.isPending}>
            <Image />
            {t.cover.title}
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-64">
          {file && (
            <DropdownMenuItem onSelect={() => cover.mutate({ fileId: file.id })}>
              <Box />
              <span className="min-w-0">
                {t.cover.useFile}
                <span className="block truncate text-xs text-muted-foreground">{file.fileName}</span>
              </span>
            </DropdownMenuItem>
          )}
          <DropdownMenuItem onSelect={() => input.current?.click()}>
            <Upload />
            {t.cover.chooseImage}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => cover.mutate({ fileId: null })}>
            <RotateCcw />
            {t.cover.automatic}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <input
        ref={input}
        type="file"
        accept="image/*"
        hidden
        aria-label={t.cover.chooseImage}
        onChange={(e) => {
          const image = e.target.files?.[0];
          e.target.value = ""; // dasselbe Bild erneut wählbar
          if (image) cover.mutate({ image });
        }}
      />
    </>
  );
}
