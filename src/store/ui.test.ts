import { beforeEach, describe, expect, it } from "vitest";
import { useUiStore } from "./ui";

describe("useUiStore", () => {
  beforeEach(() => useUiStore.setState({ sidebarCollapsed: false, filter: "all" }));

  it("klappt die Seitenleiste um", () => {
    useUiStore.getState().toggleSidebar();
    expect(useUiStore.getState().sidebarCollapsed).toBe(true);
  });

  it("setzt den Filter", () => {
    useUiStore.getState().setFilter("favorites");
    expect(useUiStore.getState().filter).toBe("favorites");
  });
});
