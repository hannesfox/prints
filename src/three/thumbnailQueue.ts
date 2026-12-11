// Warteschlange für gerenderte Vorschaubilder: höchstens N Aufträge gleichzeitig,
// jede Version nur einmal pro Sitzung. Ohne three/Tauri testbar (Abhängigkeiten injiziert).
import type { ThumbnailJob } from "@/api/types";

export type { ThumbnailJob };

export interface QueueDeps {
  /** Lädt, rendert und speichert ein Bild. */
  render: (job: ThumbnailJob) => Promise<void>;
  /** Meldet einen endgültigen Fehlschlag ans Backend. */
  fail: (job: ThumbnailJob, error: unknown) => Promise<void>;
  concurrency?: number;
}

export class ThumbnailQueue {
  private readonly queue: ThumbnailJob[] = [];
  /** Wartend, laufend oder in dieser Sitzung schon erledigt. */
  private readonly seen = new Set<string>();
  private running = 0;
  private readonly idle: (() => void)[] = [];

  constructor(private readonly deps: QueueDeps) {}

  get size() {
    return this.queue.length + this.running;
  }

  /** Fügt neue Aufträge hinzu (bereits bekannte werden ignoriert). Liefert die Anzahl neuer. */
  add(jobs: ThumbnailJob[]): number {
    let added = 0;
    for (const job of jobs) {
      if (this.seen.has(job.versionId)) continue;
      this.seen.add(job.versionId);
      this.queue.push(job);
      added++;
    }
    this.pump();
    return added;
  }

  /** Version erneut zulassen (z. B. nachdem sie anderweitig erledigt wurde). */
  forget(versionId: string) {
    this.seen.delete(versionId);
  }

  /** Wartet, bis nichts mehr läuft. */
  whenIdle(): Promise<void> {
    if (this.size === 0) return Promise.resolve();
    return new Promise((res) => this.idle.push(res));
  }

  private pump() {
    const max = this.deps.concurrency ?? 2;
    while (this.running < max && this.queue.length > 0) {
      const job = this.queue.shift() as ThumbnailJob;
      this.running++;
      this.deps
        .render(job)
        .catch((e: unknown) => this.deps.fail(job, e).catch(() => undefined))
        .finally(() => {
          this.running--;
          this.pump();
          if (this.size === 0) this.idle.splice(0).forEach((f) => f());
        });
    }
  }
}
