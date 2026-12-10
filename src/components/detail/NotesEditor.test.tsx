import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const setNotes = vi.fn((_id: string, _text: string) => Promise.resolve());
vi.mock("@/api/commands", () => ({ setNotes: (id: string, text: string) => setNotes(id, text) }));

import { NotesEditor } from "./NotesEditor";

function renderEditor(projectId: string, notes: string) {
  const qc = new QueryClient();
  const ui = (id: string, n: string) => (
    <QueryClientProvider client={qc}>
      <NotesEditor key={id} projectId={id} notes={n} />
    </QueryClientProvider>
  );
  const r = render(ui(projectId, notes));
  return { ...r, switchTo: (id: string, n: string) => r.rerender(ui(id, n)) };
}

describe("NotesEditor", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    setNotes.mockClear();
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("speichert nach einer Pause automatisch", async () => {
    renderEditor("p1", "");
    fireEvent.change(screen.getByRole("textbox"), { target: { value: "M4 Schraube" } });
    expect(setNotes).not.toHaveBeenCalled();
    await act(() => vi.advanceTimersByTimeAsync(900));
    expect(setNotes).toHaveBeenCalledWith("p1", "M4 Schraube");
  });

  it("speichert ungesicherte Notizen beim Projektwechsel beim alten Projekt", async () => {
    const { switchTo } = renderEditor("p1", "");
    fireEvent.change(screen.getByRole("textbox"), { target: { value: "für p1" } });
    switchTo("p2", "Notiz p2");
    await act(() => vi.advanceTimersByTimeAsync(900));
    expect(setNotes).toHaveBeenCalledTimes(1);
    expect(setNotes).toHaveBeenCalledWith("p1", "für p1");
    expect((screen.getByRole("textbox") as HTMLTextAreaElement).value).toBe("Notiz p2");
  });
});
