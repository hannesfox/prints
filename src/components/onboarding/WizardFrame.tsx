import type { ReactNode } from "react";

interface Props {
  icon: ReactNode;
  title: string;
  children: ReactNode;
  footer: ReactNode;
  step: number;
  total: number;
}

/** Gemeinsamer Rahmen der Assistentenschritte. */
export function WizardFrame({ icon, title, children, footer, step, total }: Props) {
  return (
    <div className="flex h-full flex-col bg-background">
      <div data-tauri-drag-region className="h-10 shrink-0" />
      <div className="flex flex-1 items-center justify-center px-6 pb-10">
        <div className="w-full max-w-lg rounded-2xl bg-card p-8 shadow-sm ring-1 ring-foreground/5">
          <div className="mb-5 flex size-12 items-center justify-center rounded-xl bg-primary/10 text-primary">
            {icon}
          </div>
          <h1 className="mb-2 text-xl font-semibold tracking-tight">{title}</h1>
          <div className="space-y-4 text-sm text-muted-foreground">{children}</div>
          <div className="mt-8 flex items-center justify-between gap-3">
            <div className="flex gap-1.5" aria-hidden>
              {Array.from({ length: total }, (_, i) => (
                <span
                  key={i}
                  className={`h-1.5 rounded-full transition-all duration-200 ${
                    i === step ? "w-5 bg-primary" : "w-1.5 bg-muted-foreground/30"
                  }`}
                />
              ))}
            </div>
            <div className="flex gap-2">{footer}</div>
          </div>
        </div>
      </div>
    </div>
  );
}
