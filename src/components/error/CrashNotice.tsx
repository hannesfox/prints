import { TriangleAlert } from "lucide-react";
import { openLogs } from "@/api/commands";
import { Button } from "@/components/ui/button";
import { t } from "@/i18n";

interface Props {
  title: string;
  text?: string;
  /** Beschriftung und Aktion der Hauptschaltfläche */
  actionLabel: string;
  onAction: () => void;
  onBack?: () => void;
}

/** Ersatzanzeige für einen abgestürzten Bereich. */
export function CrashNotice({ title, text, actionLabel, onAction, onBack }: Props) {
  return (
    <div
      role="alert"
      data-tauri-drag-region
      className="flex size-full flex-col items-center justify-center gap-3 px-8 text-center text-sm"
    >
      <TriangleAlert aria-hidden className="size-8 text-destructive" />
      <p className="font-semibold">{title}</p>
      {text && <p className="max-w-sm text-muted-foreground">{text}</p>}
      <div className="flex flex-wrap justify-center gap-2 pt-1">
        {onBack && (
          <Button variant="outline" onClick={onBack}>
            {t.common.back}
          </Button>
        )}
        <Button onClick={onAction}>{actionLabel}</Button>
        <Button variant="ghost" onClick={() => void openLogs().catch(() => {})}>
          {t.logs.open}
        </Button>
      </div>
    </div>
  );
}
