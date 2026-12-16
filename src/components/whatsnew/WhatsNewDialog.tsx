import { Sparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useWhatsNew } from "@/hooks/useWhatsNew";
import { t } from "@/i18n";

/** Kleine Übersicht der Neuerungen nach einem Update; „OK“ schließt sie dauerhaft. */
export function WhatsNewDialog() {
  const { whatsNew, dismiss } = useWhatsNew();
  if (!whatsNew) return null;
  const several = whatsNew.notes.length > 1;
  return (
    <Dialog open onOpenChange={(open) => !open && dismiss()}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <div className="mb-1 flex size-10 items-center justify-center rounded-full bg-primary/10 text-primary">
            <Sparkles className="size-5" aria-hidden />
          </div>
          <DialogTitle>{t.whatsNew.title(whatsNew.version)}</DialogTitle>
          <DialogDescription>{t.whatsNew.intro}</DialogDescription>
        </DialogHeader>
        <div className="max-h-[50vh] space-y-4 overflow-y-auto pr-1">
          {whatsNew.notes.map((release) => (
            <section key={release.version}>
              {several && (
                <h3 className="mb-1.5 text-xs font-semibold text-muted-foreground">
                  {t.whatsNew.version(release.version)}
                </h3>
              )}
              <ul className="space-y-2">
                {release.items.map((item) => (
                  <li key={item} className="flex gap-2.5 text-sm leading-snug">
                    <span className="mt-1.5 size-1.5 shrink-0 rounded-full bg-primary" aria-hidden />
                    <span>{item}</span>
                  </li>
                ))}
              </ul>
            </section>
          ))}
        </div>
        <DialogFooter>
          <Button autoFocus onClick={dismiss} className="min-w-24">
            {t.whatsNew.ok}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
