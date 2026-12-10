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

// ── Versionierung ─────────────────────────────────────────────────────────

export type VersionSource = "import" | "watch" | "restore" | "manual";

export interface VersionInfo {
  id: string;
  fileId: string;
  number: number;
  parentId: string | null;
  blobHash: string;
  size: number;
  /** ISO 8601, UTC */
  createdAt: string;
  message: string;
  source: VersionSource;
  restoredFrom: string | null;
  /** Für „↺ aus v2“ */
  restoredFromNumber: number | null;
  label: string | null;
  isHead: boolean;
}

export interface MetaDiffEntry {
  key: string;
  a: string | null;
  b: string | null;
  changed: boolean;
}

export interface MetaDiff {
  a: VersionInfo;
  b: VersionInfo;
  sameContent: boolean;
  entries: MetaDiffEntry[];
}

export interface StorageStats {
  versionCount: number;
  blobCount: number;
  historyBytes: number;
}

export interface GcReport {
  removedBlobs: number;
  freedBytes: number;
  removedThumbnails: number;
}

export interface WorkingCopyIssue {
  fileId: string;
  projectId: string;
  path: string;
}

export interface VerifyReport {
  checkedBlobs: number;
  missingBlobs: string[];
  corruptBlobs: string[];
  modifiedWorkingCopies: WorkingCopyIssue[];
  missingWorkingCopies: WorkingCopyIssue[];
}

// ── Import ────────────────────────────────────────────────────────────────

export interface ImportOptions {
  subfoldersAsProjects: boolean;
  /** Nur für stille Re-Scans; im UI immer false. */
  skipRecent?: boolean;
}

export interface ImportProgress {
  done: number;
  total: number;
  current: string;
}

export interface ImportIssue {
  path: string;
  message: string;
}

export interface ImportReport {
  imported: number;
  updated: number;
  skipped: number;
  errors: ImportIssue[];
  projectIds: string[];
}
