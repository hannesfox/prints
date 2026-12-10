import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { VersionInfo } from "@/api/types";
import { VersionTimeline } from "./VersionTimeline";

const v = (n: number, extra: Partial<VersionInfo> = {}): VersionInfo => ({
  id: `v${n}`,
  fileId: "f",
  number: n,
  parentId: n > 1 ? `v${n - 1}` : null,
  blobHash: "h",
  size: 1,
  createdAt: new Date(2026, 11, 10, 10, n).toISOString(),
  message: `Nachricht ${n}`,
  source: "watch",
  restoredFrom: null,
  restoredFromNumber: null,
  label: null,
  isHead: false,
  ...extra,
});

const versions = [
  v(3, { isHead: true, restoredFrom: "v1", restoredFromNumber: 1, message: "Wiederhergestellt aus Version 1" }),
  v(2, { label: "gut" }),
  v(1),
];

describe("VersionTimeline", () => {
  afterEach(cleanup);
  it("zeigt Versionen mit Label, Herkunft und aktueller Version", () => {
    render(
      <VersionTimeline
        versions={versions}
        selectedId="v3"
        compareIds={[]}
        onSelect={() => {}}
        onToggleCompare={() => {}}
        now={new Date(2026, 11, 10, 18)}
      />,
    );
    expect(screen.getByText("v3")).toBeTruthy();
    expect(screen.getByText("↺ aus v1")).toBeTruthy();
    expect(screen.getByText("„gut“")).toBeTruthy();
    expect(screen.getByText("aktuell")).toBeTruthy();
    expect(screen.getByText("heute 10:01")).toBeTruthy();
    expect(screen.getAllByRole("button")[0].getAttribute("aria-current")).toBe("true");
  });

  it("meldet Auswahl und Vergleichsmarkierung", () => {
    const onSelect = vi.fn();
    const onToggle = vi.fn();
    render(
      <VersionTimeline versions={versions} selectedId="v3" compareIds={["v2"]} onSelect={onSelect} onToggleCompare={onToggle} />,
    );
    fireEvent.click(screen.getByText("Nachricht 1"));
    expect(onSelect).toHaveBeenCalledWith("v1");
    const box = screen.getByLabelText("Version 2 zum Vergleich auswählen") as HTMLInputElement;
    expect(box.checked).toBe(true);
    fireEvent.click(screen.getByLabelText("Version 1 zum Vergleich auswählen"));
    expect(onToggle).toHaveBeenCalledWith("v1");
  });
});
