import { beforeEach, describe, expect, it } from "vitest";
import { useUiStore } from "./ui";

describe("useUiStore", () => {
  beforeEach(() => useUiStore.setState({ sidebarCollapsed: false, filter: "all", kinds: [], columns: 5 }));

  it("klappt die Seitenleiste um", () => {
    useUiStore.getState().toggleSidebar();
    expect(useUiStore.getState().sidebarCollapsed).toBe(true);
  });

  it("setzt den Filter", () => {
    useUiStore.getState().setFilter("favorites");
    expect(useUiStore.getState().filter).toBe("favorites");
  });

  it("schaltet Dateitypen um", () => {
    const { toggleKind } = useUiStore.getState();
    toggleKind("stl");
    toggleKind("3mf");
    expect(useUiStore.getState().kinds).toEqual(["stl", "3mf"]);
    toggleKind("stl");
    expect(useUiStore.getState().kinds).toEqual(["3mf"]);
  });

  it("begrenzt die Spaltenzahl auf 3–10", () => {
    const { setColumns } = useUiStore.getState();
    setColumns(42);
    expect(useUiStore.getState().columns).toBe(10);
    setColumns(1);
    expect(useUiStore.getState().columns).toBe(3);
  });
});
