import { Download, ExternalLink, History, X } from "lucide-react";
import type { VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { t } from "@/i18n/de";

interface Props {
  version: VersionInfo;
  onRestore: () => void;
  onExport: () => void;
  onOpenInSlicer?: () => void;
  onClose: () => void;
}

/** „Du siehst Version 2 – [Wiederherstellen] [Exportieren]“ */
export function VersionBanner({ version, onRestore, onExport, onOpenInSlicer, onClose }: Props) {
  return (
    <div
      role="status"
      className="absolute inset-x-4 top-3 z-10 flex flex-wrap items-center gap-2 rounded-lg border bg-background/90 px-3 py-2 text-sm shadow-sm backdrop-blur"
    >
      <History className="size-4 text-primary" />
      <span className="font-medium">{t.versions.viewing(version.number)}</span>
      <span className="truncate text-muted-foreground">{version.message}</span>
      <div className="ml-auto flex gap-1.5">
        <Button size="sm" onClick={onRestore}>
          {t.versions.restore}
        </Button>
        <Button size="sm" variant="secondary" onClick={onExport}>
          <Download />
          {t.versions.export}
        </Button>
        {onOpenInSlicer && (
          <Button size="sm" variant="secondary" title={t.slicer.versionHint} onClick={onOpenInSlicer}>
            <ExternalLink />
            {t.slicer.openInShort}
          </Button>
        )}
        <Button size="icon-sm" variant="ghost" aria-label={t.versions.showCurrent} onClick={onClose}>
          <X />
        </Button>
      </div>
    </div>
  );
}
