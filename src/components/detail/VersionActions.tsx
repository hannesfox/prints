import { MoreHorizontal } from "lucide-react";
import type { VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { t } from "@/i18n";

interface Props {
  version: VersionInfo;
  onRestore: (v: VersionInfo) => void;
  onExport: (v: VersionInfo) => void;
  onLabel: (v: VersionInfo) => void;
  onOpenInSlicer: (v: VersionInfo) => void;
  onSplit: (v: VersionInfo) => void;
}

export function VersionActions({ version, onRestore, onExport, onLabel, onOpenInSlicer, onSplit }: Props) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-xs" aria-label={t.versions.actions(version.number)}>
          <MoreHorizontal />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {!version.isHead && <DropdownMenuItem onSelect={() => onRestore(version)}>{t.versions.restore}</DropdownMenuItem>}
        {!version.isHead && (
          <DropdownMenuItem onSelect={() => onOpenInSlicer(version)} title={t.slicer.versionHint}>
            {t.slicer.openInShort}
          </DropdownMenuItem>
        )}
        <DropdownMenuItem onSelect={() => onExport(version)}>{t.versions.export}</DropdownMenuItem>
        <DropdownMenuItem onSelect={() => onLabel(version)}>{t.versions.setLabel}</DropdownMenuItem>
        {version.isHead && version.parentId && (
          <DropdownMenuItem onSelect={() => onSplit(version)}>{t.split.action}</DropdownMenuItem>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
