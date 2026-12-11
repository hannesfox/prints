import { describe, expect, it, vi } from "vitest";
import { type ThumbnailJob, ThumbnailQueue } from "./thumbnailQueue";

const job = (id: string): ThumbnailJob => ({ versionId: id, projectId: "p", kind: "stl", size: 1 });

describe("ThumbnailQueue", () => {
  it("rendert höchstens zwei gleichzeitig und jede Version nur einmal", async () => {
    let active = 0;
    let peak = 0;
    const render = vi.fn(async () => {
      active++;
      peak = Math.max(peak, active);
      await new Promise((r) => setTimeout(r, 5));
      active--;
    });
    const q = new ThumbnailQueue({ render, fail: vi.fn(async () => undefined) });
    expect(q.add([job("a"), job("b"), job("c"), job("a")])).toBe(3);
    expect(q.add([job("b"), job("d")])).toBe(1);
    await q.whenIdle();
    expect(render).toHaveBeenCalledTimes(4);
    expect(peak).toBe(2);
  });

  it("meldet Fehler und macht weiter", async () => {
    const fail = vi.fn(async (_job: ThumbnailJob, _e: unknown) => undefined);
    const render = vi.fn(async (j: ThumbnailJob) => {
      if (j.versionId === "x") throw new Error("kaputt");
    });
    const q = new ThumbnailQueue({ render, fail });
    q.add([job("x"), job("y")]);
    await q.whenIdle();
    expect(fail).toHaveBeenCalledTimes(1);
    expect(fail.mock.calls[0]?.[0]).toEqual(job("x"));
    expect(render).toHaveBeenCalledTimes(2);
  });
});
