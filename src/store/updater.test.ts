import { beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
  checkForUpdate: vi.fn(),
  downloadAndInstall: vi.fn(),
  restartApp: vi.fn(),
  appVersion: vi.fn(),
}));
vi.mock("@/api/updater", () => api);

import { downloadPercent, useUpdaterStore } from "./updater";

const fakeUpdate = { version: "0.3.0", body: "Neu" } as never;

describe("downloadPercent", () => {
  it("rechnet Prozent, unbekannte Größe ergibt null", () => {
    expect(downloadPercent(null)).toBeNull();
    expect(downloadPercent({ downloaded: 5, total: null })).toBeNull();
    expect(downloadPercent({ downloaded: 1, total: 4 })).toBe(25);
    expect(downloadPercent({ downloaded: 9, total: 4 })).toBe(100);
  });
});

describe("useUpdaterStore", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useUpdaterStore.getState().reset();
  });

  it("meldet „aktuell“, wenn kein Update da ist", async () => {
    api.checkForUpdate.mockResolvedValue(null);
    expect(await useUpdaterStore.getState().check()).toBeNull();
    expect(useUpdaterStore.getState().phase).toBe("upToDate");
  });

  it("merkt sich ein gefundenes Update", async () => {
    api.checkForUpdate.mockResolvedValue(fakeUpdate);
    expect(await useUpdaterStore.getState().check()).toBe(fakeUpdate);
    expect(useUpdaterStore.getState().phase).toBe("available");
  });

  it("zeigt Fehler beim Prüfen an", async () => {
    api.checkForUpdate.mockRejectedValue(new Error("offline"));
    await useUpdaterStore.getState().check();
    expect(useUpdaterStore.getState()).toMatchObject({ phase: "error", error: "offline" });
  });

  it("installiert mit Fortschritt und startet neu", async () => {
    api.checkForUpdate.mockResolvedValue(fakeUpdate);
    api.downloadAndInstall.mockImplementation(async (_u, onProgress) => {
      onProgress({ downloaded: 50, total: 100 });
      expect(useUpdaterStore.getState().phase).toBe("downloading");
      expect(useUpdaterStore.getState().progress).toEqual({ downloaded: 50, total: 100 });
    });
    await useUpdaterStore.getState().check();
    await useUpdaterStore.getState().install();
    expect(api.downloadAndInstall).toHaveBeenCalledWith(fakeUpdate, expect.any(Function));
    expect(api.restartApp).toHaveBeenCalledOnce();
    expect(useUpdaterStore.getState().phase).toBe("restarting");
  });

  it("behält das Update nach einem Download-Fehler für einen neuen Versuch", async () => {
    api.checkForUpdate.mockResolvedValue(fakeUpdate);
    api.downloadAndInstall.mockRejectedValue(new Error("Signatur ungültig"));
    await useUpdaterStore.getState().check();
    await useUpdaterStore.getState().install();
    expect(useUpdaterStore.getState()).toMatchObject({ phase: "error", error: "Signatur ungültig", update: fakeUpdate });
    expect(api.restartApp).not.toHaveBeenCalled();
  });

  it("installiert nichts ohne gefundenes Update", async () => {
    await useUpdaterStore.getState().install();
    expect(api.downloadAndInstall).not.toHaveBeenCalled();
  });
});
