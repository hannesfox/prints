// Spiegelt die Rust-DTOs exakt (serde rename_all = "camelCase").

export type Theme = "system" | "light" | "dark";

export interface Settings {
  libraryPath: string | null;
  onboardingCompleted: boolean;
  theme: Theme;
  maxVersionsPerFile: number;
  rescanIntervalMinutes: number;
  importSubfoldersAsProjects: boolean;
}

export type SettingsPatch = Partial<Omit<Settings, "libraryPath">>;

export interface ImportPreview {
  libraryPath: string;
  fileCount: number;
  existingLibrary: boolean;
  projectCount: number;
}

export interface LibraryStatus {
  libraryPath: string | null;
  libraryId: string | null;
  projectCount: number;
  error: string | null;
}

/** Fehler, wie ihn das Backend serialisiert (`AppError`). */
export interface AppError {
  code: string;
  message: string;
}

export function isAppError(value: unknown): value is AppError {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as Record<string, unknown>).code === "string" &&
    typeof (value as Record<string, unknown>).message === "string"
  );
}
