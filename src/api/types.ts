// Spiegelt die Rust-DTOs exakt (serde rename_all = "camelCase").

export type Theme = "system" | "light" | "dark";

export interface Settings {
  libraryPath: string | null;
  onboardingCompleted: boolean;
  theme: Theme;
  maxVersionsPerFile: number;
  rescanIntervalMinutes: number;
  importSubfoldersAsProjects: boolean;
  customSlicers: CustomSlicer[];
  /** Dateityp → Slicer-ID */
  defaultSlicers: Partial<Record<FileKind, string>>;
  /** Fenster schließen → im Tray-/Menüleisten-Symbol weiterlaufen */
  closeToTray: boolean;
  /** Bekannte Bibliotheken zum Umschalten */
  libraries: LibraryEntry[];
  /** Zuletzt gewählter Sicherungsordner */
  backupDir: string | null;
  backupMode: BackupMode;
  backupIntervalDays: number;
  /** So viele automatische Sicherungen bleiben je Bibliothek erhalten */
  backupKeep: number;
  /** Bibliotheks-ID → letzte Sicherung */
  libraryBackups: Record<string, LibraryBackups>;
}

export type BackupMode = "manual" | "auto";

export interface LibraryEntry {
  path: string;
  name: string;
}

export interface LibraryBackups {
  /** ISO 8601 UTC */
  lastAt: string | null;
  autoFiles: string[];
}

export interface CustomSlicer {
  id: string;
  name: string;
  path: string;
}

/** Eigene Slicer werden über eigene Commands verwaltet. */
export type SettingsPatch = Partial<Omit<Settings, "libraryPath" | "customSlicers" | "libraries" | "libraryBackups" | "backupDir">> & {
  backupDir?: string;
};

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

// ── Bibliothek ────────────────────────────────────────────────────────────

export type FileKind = "3mf" | "stl" | "step" | "obj" | "gcode";

export type ProjectSort = "createdDesc" | "updatedDesc" | "nameAsc" | "printTimeDesc" | "weightDesc" | "versionsDesc";

export type DateField = "created" | "updated";

export interface ProjectQuery {
  sort?: ProjectSort;
  favoritesOnly?: boolean;
  /** Leer = alle Dateitypen */
  kinds?: FileKind[];
  /** Freitext (Präfixsuche) */
  text?: string;
  /** Alle müssen vorhanden sein */
  tags?: string[];
  dateField?: DateField;
  /** ISO 8601 UTC, inklusive */
  from?: string | null;
  /** ISO 8601 UTC, exklusive */
  to?: string | null;
  printers?: string[];
  filaments?: string[];
  slicers?: string[];
  cursor?: string | null;
  limit?: number;
}

export interface ProjectSummary {
  id: string;
  name: string;
  folderName: string;
  /** ISO 8601, UTC */
  createdAt: string;
  updatedAt: string;
  favorite: boolean;
  kinds: FileKind[];
  fileCount: number;
  /** Höchste HEAD-Versionsnummer („v4“) */
  versionCount: number;
  coverVersionId: string | null;
  /** Absoluter Pfad – nur über `thumbnailUrl()` verwenden */
  thumbnailPath: string | null;
  /** Analyse steht aus → Platzhalter-Shimmer */
  thumbnailPending: boolean;
  /** Für Hover-Live-3D */
  coverKind: FileKind | null;
  coverSize: number | null;
  /** Summe über die Dateien des Projekts (Angaben des Slicers) */
  printTimeS: number | null;
  weightG: number | null;
  /** Gewicht ganz oder teilweise geschätzt */
  weightEstimated: boolean;
}

export interface Page<T> {
  items: T[];
  nextCursor: string | null;
  total: number;
}

export interface ThumbnailEvent {
  versionId: string;
  projectId: string;
  kind: FileKind;
}

/** Projekt löschen: Ordner bleibt (wird ignoriert) oder in den Papierkorb. */
export type DeleteMode = "library_only" | "move_to_trash";

export interface IgnoredFolder {
  folderName: string;
  ignoredAt: string;
}

/** Version, deren Vorschaubild das Frontend rendern soll. */
export interface ThumbnailJob {
  versionId: string;
  projectId: string;
  kind: FileKind;
  size: number;
}

export interface FileInfo {
  id: string;
  /** Relativ zum Projektordner */
  fileName: string;
  kind: FileKind;
  headVersionId: string | null;
  headNumber: number;
  versionCount: number;
  size: number;
  updatedAt: string | null;
  /** Arbeitskopie fehlt im Projektordner */
  missing: boolean;
}

export interface ProjectDetail {
  id: string;
  name: string;
  folderName: string;
  createdAt: string;
  updatedAt: string;
  favorite: boolean;
  notes: string;
  tags: string[];
  coverFileId: string | null;
  /** Eigenes Titelbild (absoluter Pfad), geht jeder Datei vor */
  coverImage: string | null;
  files: FileInfo[];
}

export type VersionMeta = Record<string, string>;

// ── Slicer ────────────────────────────────────────────────────────────────

export type LaunchKind = "direct" | "macOpenApp" | "flatpak";

export interface SlicerInfo {
  /** "bambu" | "orca" | "prusa" | "custom-<uuid>" */
  id: string;
  name: string;
  path: string;
  launch: LaunchKind;
  detected: boolean;
}

export interface FacetValue {
  value: string;
  count: number;
}

export interface Facets {
  tags: FacetValue[];
  printers: FacetValue[];
  filaments: FacetValue[];
  slicers: FacetValue[];
}

// ── Intelligente Alben, Duplikate, Drag & Drop, Sicherung ───────────────

/** Gespeicherte Suche (Inhalt bestimmt das Frontend, siehe `lib/smartAlbum.ts`). */
export interface SmartAlbum {
  id: string;
  name: string;
  query: Record<string, unknown>;
  createdAt: string;
}

export interface DuplicateFile {
  projectId: string;
  projectName: string;
  fileId: string;
  fileName: string;
  versionId: string;
  kind: FileKind;
  updatedAt: string;
}

export interface DuplicateGroup {
  hash: string;
  size: number;
  redundantBytes: number;
  files: DuplicateFile[];
}

export interface DropIssue {
  name: string;
  message: string;
}

export interface DropReport {
  newProjects: { projectId: string; name: string }[];
  projectIds: string[];
  filesAdded: number;
  newVersions: number;
  unchanged: number;
  skipped: DropIssue[];
  errors: DropIssue[];
}

export interface BackupReport {
  path: string;
  size: number;
  files: number;
}

export interface BackupProgress {
  done: number;
  total: number;
}

// ── Zuletzt gelöscht, Zuordnung, Statistik ───────────────────────────────

export interface TrashedProject {
  id: string;
  name: string;
  deletedAt: string;
  /** Ab dann wird endgültig gelöscht */
  purgeAt: string;
  fileCount: number;
  versionCount: number;
  /** Nur aus der Bibliothek entfernt, der Ordner liegt noch dort */
  folderKept: boolean;
  /** Absoluter Pfad – nur über `thumbnailUrl()` verwenden */
  thumbnailPath: string | null;
}

export interface ProjectRefDto {
  projectId: string;
  name: string;
}

export interface StatRow {
  /** JJJJ-MM */
  month: string;
  /** „PLA“, „PETG, PLA“ oder leer */
  filament: string;
  printer: string;
  files: number;
  weightG: number;
  printTimeS: number;
  /** Gewicht ganz oder teilweise geschätzt */
  estimated: boolean;
}

export interface Statistics {
  projects: number;
  files: number;
  versions: number;
  rows: StatRow[];
}
