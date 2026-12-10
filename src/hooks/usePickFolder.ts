import { open } from "@tauri-apps/plugin-dialog";

/** Öffnet den systemeigenen Ordner-Dialog. Liefert null bei Abbruch. */
export async function pickFolder(title: string, defaultPath?: string): Promise<string | null> {
  const result = await open({ directory: true, multiple: false, title, defaultPath });
  return typeof result === "string" ? result : null;
}
