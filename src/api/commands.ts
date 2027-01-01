// Einziger Ort für invoke()-Aufrufe.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Language } from "@/i18n";
import type {
  GcReport,
  ImportOptions,
  ImportPreview,
  LibraryStatus,
  MetaDiff,
  Page,
  FacetValue,
  Facets,
  ProjectDetail,
  SlicerInfo,
  VersionMeta,
  ProjectQuery,
  ProjectSummary,
  Settings,
  SettingsPatch,
  StorageStats,
  DeleteMode,
  IgnoredFolder,
  ThumbnailJob,
  VerifyReport,
  VersionInfo,
  SmartAlbum,
  DuplicateGroup,
  DropReport,
  BackupReport,
  ProjectRefDto,
  Statistics,
  TrashedProject,
} from "./types";

export const getSettings = () => invoke<Settings>("get_settings");

export const updateSettings = (patch: SettingsPatch) =>
  invoke<Settings>("update_settings", { patch });

export const setLibraryPath = (path: string, createIfMissing = false) =>
  invoke<ImportPreview>("set_library_path", { path, createIfMissing });

/** Vorschau für einen Ordnerwechsel – ändert nichts. */
export const previewLibrary = (path: string) =>
  invoke<ImportPreview>("preview_library", { path });

export const getLibraryStatus = () =>
  invoke<LibraryStatus>("get_library_status");

/** Anzeigename einer Bibliothek in der Liste ändern. */
export const renameLibrary = (path: string, name: string) => invoke<Settings>("rename_library", { path, name });

/** Nur aus der Liste nehmen; Ordner und Verlauf bleiben unverändert. */
export const forgetLibrary = (path: string) => invoke<Settings>("forget_library", { path });

// ── Import ────────────────────────────────────────────────────────────────

/** Startet den Import im Hintergrund; Fortschritt über Events. */
export const startImport = (options: ImportOptions) =>
  invoke<void>("start_import", { options });

/** „Ordner neu einlesen“ mit den Optionen aus den Einstellungen. */
export const rescanLibrary = () => invoke<void>("rescan_library");

// ── Versionen ─────────────────────────────────────────────────────────────

export const listVersions = (fileId: string) =>
  invoke<VersionInfo[]>("list_versions", { fileId });

/** Erzeugt eine neue Version mit dem Inhalt der gewählten (nicht-destruktiv). */
export const restoreVersion = (versionId: string) =>
  invoke<VersionInfo>("restore_version", { versionId });

export const exportVersion = (versionId: string, targetPath: string) =>
  invoke<void>("export_version", { versionId, targetPath });

export const setVersionLabel = (versionId: string, label: string | null) =>
  invoke<void>("set_version_label", { versionId, label });

export const compareVersions = (a: string, b: string) =>
  invoke<MetaDiff>("compare_versions", { a, b });

export const historyStorageStats = () =>
  invoke<StorageStats>("history_storage_stats");

export const runGc = () => invoke<GcReport>("run_gc");

export const verifyLibrary = () => invoke<VerifyReport>("verify_library");

// ── Bibliothek ────────────────────────────────────────────────────────────

export const listProjects = (query: ProjectQuery) =>
  invoke<Page<ProjectSummary>>("list_projects", { query });

export const getThumbnailPath = (versionId: string) =>
  invoke<string | null>("get_thumbnail_path", { versionId });

/** Lokaler Pfad eines Vorschaubilds → URL für <img> (Asset-Protokoll). */
export const thumbnailUrl = (path: string) => convertFileSrc(path);

export const getProject = (id: string) => invoke<ProjectDetail>("get_project", { id });

export const getVersionMeta = (versionId: string) => invoke<VersionMeta>("get_version_meta", { versionId });

/** Rohdaten einer Version (binär, kein JSON). */
export const readModelBytes = (versionId: string) => invoke<ArrayBuffer>("read_model_bytes", { versionId });

/** 3MF- oder OBJ-Geometrie, im Backend gelesen (Binärformat, siehe `three/meshPayload.ts`). */
export const readModelMesh = (versionId: string) => invoke<ArrayBuffer>("read_model_mesh", { versionId });

/** Druckbahnen einer G-Code-Version: je Bahnstück sechs f32 (Anfang und Ende). */
export const readToolpath = (versionId: string) => invoke<ArrayBuffer>("read_toolpath", { versionId });

// ── Projekte verwalten ────────────────────────────────────────────────────

/** Ändert Anzeige- und Ordnername; liefert den neuen Ordnernamen. */
export const renameProject = (id: string, name: string) => invoke<string>("rename_project", { id, name });

export const deleteProject = (id: string, mode: DeleteMode) => invoke<void>("delete_project", { id, mode });

export const listIgnoredFolders = () => invoke<IgnoredFolder[]>("list_ignored_folders");

export const unignoreFolder = (folder: string) => invoke<void>("unignore_folder", { folder });

export const adoptWorkingCopy = (fileId: string) => invoke<void>("adopt_working_copy", { fileId });

export const openLogs = () => invoke<void>("open_logs");

// ── Zuletzt gelöscht, Zuordnung, Titelbild ────────────────────────────────

export const listTrash = () => invoke<TrashedProject[]>("list_trash");

export const restoreProject = (id: string) => invoke<void>("restore_project", { id });

/** Endgültig, samt Verlauf. */
export const purgeProject = (id: string) => invoke<void>("purge_project", { id });

export const emptyTrash = () => invoke<number>("empty_trash");

/** Falsch zugeordnete neueste Version in ein eigenes Projekt verschieben. */
export const splitVersion = (versionId: string) => invoke<ProjectRefDto>("split_version", { versionId });

/** `null` = automatisches Titelbild */
export const setCoverFile = (projectId: string, fileId: string | null) =>
  invoke<void>("set_cover_file", { projectId, fileId });

/** PNG oder JPEG als Binär-Body, Projekt-ID im Header. */
export const setCoverImage = (projectId: string, image: Uint8Array) =>
  invoke<void>("set_cover_image", image, { headers: { "x-project-id": projectId } });

export const getStatistics = () => invoke<Statistics>("get_statistics");

// ── Gerenderte Vorschaubilder ─────────────────────────────────────────────

export const listThumbnailJobs = (limit = 50) => invoke<ThumbnailJob[]>("list_thumbnail_jobs", { limit });

/** PNG als Binär-Body (kein JSON-Array), Versions-ID im Header. */
export const saveRenderedThumbnail = (versionId: string, png: Uint8Array) =>
  invoke<void>("save_rendered_thumbnail", png, { headers: { "x-version-id": versionId } });

export const reportThumbnailFailed = (versionId: string) => invoke<void>("report_thumbnail_failed", { versionId });

export const forgetMissingFile = (fileId: string) => invoke<void>("forget_missing_file", { fileId });

// ── Slicer ────────────────────────────────────────────────────────────────

export const listSlicers = (refresh = false) => invoke<SlicerInfo[]>("list_slicers", { refresh });

export const addCustomSlicer = (path: string, name: string) =>
  invoke<SlicerInfo>("add_custom_slicer", { path, name });

export const removeSlicer = (id: string) => invoke<void>("remove_slicer", { id });

export const openInSlicer = (fileId: string, slicerId?: string) =>
  invoke<void>("open_in_slicer", { fileId, slicerId: slicerId ?? null });

export const openVersionInSlicer = (versionId: string, slicerId?: string) =>
  invoke<void>("open_version_in_slicer", { versionId, slicerId: slicerId ?? null });

export const revealInFileManager = (target: { projectId?: string; fileId?: string }) =>
  invoke<void>("reveal_in_file_manager", { projectId: target.projectId ?? null, fileId: target.fileId ?? null });

// ── Suche, Tags, Favoriten, Notizen ───────────────────────────────────────

export const search = (query: ProjectQuery) => invoke<Page<ProjectSummary>>("search", { query });

export const listTags = () => invoke<FacetValue[]>("list_tags");

export const listFacets = () => invoke<Facets>("list_facets");

export const setFavorite = (id: string, favorite: boolean) => invoke<void>("set_favorite", { id, favorite });

export const setNotes = (id: string, text: string) => invoke<void>("set_notes", { id, text });

export const setTags = (id: string, tags: string[]) => invoke<string[]>("set_tags", { id, tags });

// ── Intelligente Alben ──

export const listSmartAlbums = () => invoke<SmartAlbum[]>("list_smart_albums");

export const createSmartAlbum = (name: string, query: Record<string, unknown>) =>
  invoke<SmartAlbum>("create_smart_album", { name, query });

export const updateSmartAlbum = (id: string, change: { name?: string; query?: Record<string, unknown> }) =>
  invoke<void>("update_smart_album", { id, name: change.name ?? null, query: change.query ?? null });

export const deleteSmartAlbum = (id: string) => invoke<void>("delete_smart_album", { id });

// ── Duplikate, Drag & Drop, Sicherung, Sprache ──

export const findDuplicates = () => invoke<DuplicateGroup[]>("find_duplicates");

/** Kopiert gezogene Dateien/Ordner in die Bibliothek (mit `projectId` in dieses Projekt). */
export const importDropped = (paths: string[], projectId: string | null) =>
  invoke<DropReport>("import_dropped", { paths, projectId });

/** Fortschritt per `backup://progress`. */
export const createBackup = (targetDir: string) => invoke<BackupReport>("create_backup", { targetDir });

/** Aufgelöste Oberflächensprache fürs Tray-Menü. */
export const setUiLanguage = (language: Language) => invoke<void>("set_ui_language", { language });
