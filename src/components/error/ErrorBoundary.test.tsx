import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ErrorBoundary } from "./ErrorBoundary";

const log = vi.hoisted(() => vi.fn((_message: string) => Promise.resolve()));
vi.mock("@tauri-apps/plugin-log", () => ({ error: log }));

let broken = true;
function Fragile() {
  if (broken) throw new Error("kaputtes Modell");
  return <p>Inhalt</p>;
}

const ui = (resetKey: string) => (
  <>
    <p>Rest der App</p>
    <ErrorBoundary area="Test" resetKey={resetKey} fallback={(retry) => <button onClick={retry}>Nochmal</button>}>
      <Fragile />
    </ErrorBoundary>
  </>
);

describe("ErrorBoundary", () => {
  beforeEach(() => {
    broken = true;
    log.mockClear();
    vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("zeigt nur für den defekten Bereich die Ersatzanzeige und protokolliert", () => {
    render(ui("a"));
    expect(screen.getByText("Rest der App")).toBeTruthy();
    expect(screen.getByText("Nochmal")).toBeTruthy();
    expect(log).toHaveBeenCalledTimes(1);
    expect(log.mock.calls[0][0]).toContain("(Test)");
    expect(log.mock.calls[0][0]).toContain("kaputtes Modell");
  });

  it("versucht es auf Wunsch erneut", () => {
    render(ui("a"));
    fireEvent.click(screen.getByText("Nochmal"));
    expect(screen.queryByText("Inhalt")).toBeNull();
    broken = false;
    fireEvent.click(screen.getByText("Nochmal"));
    expect(screen.getByText("Inhalt")).toBeTruthy();
  });

  it("erholt sich nur bei geändertem resetKey", () => {
    const { rerender } = render(ui("a"));
    broken = false;
    rerender(ui("a"));
    expect(screen.queryByText("Inhalt")).toBeNull();
    rerender(ui("b"));
    expect(screen.getByText("Inhalt")).toBeTruthy();
  });
});
