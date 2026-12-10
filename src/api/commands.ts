// Einziger Ort für invoke()-Aufrufe.
import { invoke } from "@tauri-apps/api/core";
import type {
  ImportPreview,
  LibraryStatus,
  Settings,
  SettingsPatch,
} from "./types";

export const getSettings = () => invoke<Settings>("get_settings");

export const updateSettings = (patch: SettingsPatch) =>
  invoke<Settings>("update_settings", { patch });

export const setLibraryPath = (path: string, createIfMissing = false) =>
  invoke<ImportPreview>("set_library_path", { path, createIfMissing });

export const getLibraryStatus = () =>
  invoke<LibraryStatus>("get_library_status");
