import { useState } from "react";
import { CircleCheck, TriangleAlert } from "lucide-react";
import type { VerifyReport } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useAdoptWorkingCopy } from "@/hooks/useStorage";
import { t } from "@/i18n/de";

export function VerifyReportView({ report }: { report: VerifyReport }) {
  const adopt = useAdoptWorkingCopy();
  const [adopted, setAdopted] = useState<string[]>([]);
  const clean =
    report.missingBlobs.length + report.corruptBlobs.length + report.modifiedWorkingCopies.length +
      report.missingWorkingCopies.length === 0;

  if (clean) {
    return (
      <p role="status" className="flex items-center gap-2 text-sm text-muted-foreground">
        <CircleCheck className="size-4 text-green-600" />
        {t.storage.verifyClean(report.checkedBlobs)}
      </p>
    );
  }
  return (
    <div role="status" className="space-y-2 rounded-lg border p-3 text-sm">
      <p className="flex items-center gap-2 font-medium">
        <TriangleAlert className="size-4 text-amber-500" />
        {t.storage.verifyProblems}
      </p>
      {report.missingBlobs.length > 0 && <p>{t.storage.missingBlobs(report.missingBlobs.length)}</p>}
      {report.corruptBlobs.length > 0 && <p>{t.storage.corruptBlobs(report.corruptBlobs.length)}</p>}
      {report.modifiedWorkingCopies.length > 0 && (
        <div className="space-y-1">
          <p className="text-muted-foreground">{t.storage.modified}</p>
          <ul className="space-y-1">
            {report.modifiedWorkingCopies.map((w) => (
              <li key={w.fileId} className="flex items-center justify-between gap-2">
                <span className="truncate font-mono text-xs" title={w.path}>
                  {w.path}
                </span>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={adopted.includes(w.fileId) || adopt.isPending}
                  onClick={() =>
                    adopt.mutate(w.fileId, { onSuccess: () => setAdopted((a) => [...a, w.fileId]) })
                  }
                >
                  {t.storage.adopt}
                </Button>
              </li>
            ))}
          </ul>
        </div>
      )}
      {report.missingWorkingCopies.length > 0 && (
        <div className="space-y-1">
          <p className="text-muted-foreground">{t.storage.missingCopies}</p>
          <ul>
            {report.missingWorkingCopies.map((w) => (
              <li key={w.fileId} className="truncate font-mono text-xs" title={w.path}>
                {w.path}
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
