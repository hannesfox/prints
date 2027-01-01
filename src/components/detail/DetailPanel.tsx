import type { FileInfo, VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n";
import { FileList } from "./FileList";
import { MetaPanel } from "./MetaPanel";
import { NotesEditor } from "./NotesEditor";
import { CoverMenu } from "./CoverMenu";
import { Section } from "./Section";
import { useSplitVersion } from "@/hooks/useSplitVersion";
import { TagEditor } from "./TagEditor";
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
  const split = useSplitVersion();
  return (
    <aside className="w-[340px] shrink-0 overflow-y-auto border-l bg-sidebar/40">
      <SlicerActions projectId={projectId} file={file} />
      <Section title={t.detail.files} action={<CoverMenu projectId={projectId} file={file} />}>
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
                onSplit={(v) => split.mutate(v.id)}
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
        <TagEditor projectId={projectId} tags={tags} />
      </Section>
      <Section title={t.detail.notes}>
        <NotesEditor key={projectId} projectId={projectId} notes={notes} />
      </Section>
    </aside>
  );
}
