import type { FileInfo, VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n/de";
import { FileList } from "./FileList";
import { MetaPanel } from "./MetaPanel";
import { Section } from "./Section";
import { SlicerActions } from "./SlicerActions";
import { VersionActions } from "./VersionActions";
import { VersionTimeline } from "./VersionTimeline";

interface Props {
  projectId: string;
  files: FileInfo[];
  file: FileInfo | null;
  versions: VersionInfo[];
  shown: VersionInfo | null;
  tags: string[];
  notes: string;
  onRestore: (v: VersionInfo) => void;
  onExport: (v: VersionInfo) => void;
  onLabel: (v: VersionInfo) => void;
  onOpenVersion: (v: VersionInfo) => void;
}

export function DetailPanel(props: Props) {
  const { projectId, files, file, versions, shown, tags, notes, onRestore, onExport, onLabel, onOpenVersion } = props;
  const { compareIds, selectFile, selectVersion, toggleCompare, setComparing } = useDetailStore();
  return (
    <aside className="w-[340px] shrink-0 overflow-y-auto border-l bg-sidebar/40">
      <SlicerActions projectId={projectId} file={file} />
      <Section title={t.detail.files}>
        <FileList files={files} selectedId={file?.id ?? null} onSelect={selectFile} />
      </Section>
      {file && (
        <Section
          title={t.detail.history}
          action={
            <Button
              size="xs"
              variant="secondary"
              disabled={compareIds.length !== 2}
              title={t.versions.compareHint}
              onClick={() => setComparing(true)}
            >
              {t.versions.compare}
            </Button>
          }
        >
          <VersionTimeline
            versions={versions}
            selectedId={shown?.id ?? null}
            compareIds={compareIds}
            onSelect={(id) => selectVersion(versions.find((v) => v.id === id)?.isHead ? null : id)}
            onToggleCompare={toggleCompare}
            actions={(v) => <VersionActions
                version={v}
                onRestore={onRestore}
                onExport={onExport}
                onLabel={onLabel}
                onOpenInSlicer={onOpenVersion}
              />}
          />
        </Section>
      )}
      {file && (
        <Section title={t.detail.info}>
          <MetaPanel versionId={shown?.id ?? null} size={shown?.size ?? null} />
        </Section>
      )}
      <Section title={t.detail.tags}>
        {tags.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t.detail.noTags}</p>
        ) : (
          <div className="flex flex-wrap gap-1.5">
            {tags.map((tag) => (
              <span key={tag} className="rounded-md bg-muted px-2 py-0.5 text-xs">
                #{tag}
              </span>
            ))}
          </div>
        )}
      </Section>
      <Section title={t.detail.notes}>
        <p className="text-sm whitespace-pre-wrap text-muted-foreground">{notes || t.detail.noNotes}</p>
      </Section>
    </aside>
  );
}
