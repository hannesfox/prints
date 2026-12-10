# Architekturentscheidungen

Kurz und datiert. Abweichungen von CLAUDE.md und nicht dort geregelte Entscheidungen.

## 2026-12-10 – M1 Grundgerüst

- **React 19 statt 18.** Das aktuelle Tauri-Template und `@react-three/fiber` 9 setzen React 19 voraus. Keine Nachteile für die geplanten Bibliotheken.
- **Tailwind CSS v4** mit `@tailwindcss/vite`, ohne `postcss`/`autoprefixer` und ohne `tailwind.config`. shadcn/ui (Stil `radix-nova`, Basis Radix) unterstützt v4 direkt. Die Theme-Variablen liegen in `src/styles/globals.css`.
- **Systemschrift statt Geist.** shadcn installiert standardmäßig Geist; entfernt nach Abschnitt 13.6.
- **Kein `next-themes`.** Das Theme kommt aus den App-Einstellungen (`useTheme.ts`); `components/ui/sonner.tsx` wurde darauf umgestellt.
- **shadcn-CLI-Fehler:** Die CLI hat `import { cn } from "cn"` erzeugt und das fremde npm-Paket `cn` installiert. Das wurde korrigiert auf `@/lib/utils` (clsx + tailwind-merge) und das Paket entfernt. Bei `shadcn add` künftig darauf achten.
- **Logging:** `tracing` mit Feature `log` leitet an `tauri-plugin-log` weiter (Stdout, Log-Datei im App-Log-Verzeichnis, Webview). `tracing-subscriber` wird daher nicht gebraucht.
- **Rust-Abhängigkeiten pro Meilenstein:** Es werden nur die Crates eingebunden, die der aktuelle Meilenstein braucht (z. B. `blake3`, `notify`, `zip` ab M2–M5).
- **Einstellungen:** `onboardingCompleted` (Ersteinrichtung fertig) ergänzt. Der Bibliothekspfad lässt sich nur über `set_library_path` ändern, nicht über `update_settings`.
- **`set_library_path(path, createIfMissing?)`:** Der Vorschlag `~/Dokumente/3D-Druck` existiert eventuell noch nicht; nur dann legt das Backend den Ordner an.
- **Zusätzlicher Command `get_library_status`:** liefert Pfad, Bibliotheks-ID, Projektanzahl und gegebenenfalls einen Öffnungsfehler (z. B. Ordner verschwunden), damit die UI das anzeigen kann.
- **`library.json`** enthält `libraryId`, `formatVersion` (Ordner-/Dateiformat) und `createdAt`. Die DB-Schema-Version steht separat in `PRAGMA user_version`. Neuere Versionen als bekannt werden abgelehnt statt überschrieben.
- **`pnpm lint`** ist vorerst `tsc --noEmit`; ESLint folgt bei Bedarf.
- **GitHub-Actions** auf die aktuellen Versionen angehoben (checkout v7, pnpm/action-setup v6, setup-node v7, tauri-action v1). Die genutzten tauri-action-Inputs sind in v1 unverändert.
- **pnpm-Version** über `packageManager` in `package.json` festgelegt (pnpm 12.28.0, lokal über `corepack`).

## 2026-12-10 – M2 Versionierungskern

- **Zusätzliche Module** `vcs/history.rs` (Verlauf, Labels, Vergleich) und `vcs/verify.rs` (Integritätsprüfung). Damit bleiben `commit.rs`/`restore.rs`/`gc.rs` übersichtlich.
- **Sicherung vor dem Wiederherstellen:** Hat die Arbeitskopie ungesicherte Änderungen, werden sie vorher als eigene Version gesichert (Regel 7, Abschnitt 18). Ein Wiederherstellen auf den Inhalt von HEAD erzeugt keine neue Version (Regel 7.2.2), schreibt aber eine fehlende Arbeitskopie zurück.
- **Retention & Verweise:** Wird eine Version gelöscht, aus der eine andere wiederhergestellt wurde, setzen wir `restored_from` auf `NULL`. Die Nachricht „Wiederhergestellt aus Version n“ bleibt erhalten. Das Schema bleibt dadurch unverändert.
- **Verwaiste Blob-Dateien** (Commit abgebrochen) löscht GC erst nach 1 h, um einen gleichzeitig laufenden Commit nicht zu stören.
- **Arbeitskopien und Exporte** werden nie per `fs::copy` geschrieben: Das würde das Read-only-Attribut des Blobs mitkopieren. Stattdessen wird gestreamt, der Hash geprüft und die Zwischendatei umbenannt.
- **`VersionInfo`** enthält zusätzlich `restoredFromNumber` und `isHead` für die Zeitleiste.

## 2026-12-10 – M3 Import & Organizer

- **Migration 0002 (`files.seen_size`, `files.seen_mtime_ns`):** Fingerabdruck der Arbeitskopie beim letzten Abgleich. Ein Re-Scan (bald auch periodisch) hasht nur Dateien, bei denen Größe oder mtime abweichen. Ein fehlender oder veralteter Fingerabdruck führt zu einem einmaligen Hash-Vergleich.
- **Reihenfolge beim Einsortieren:** erst Blob sichern, dann Ordner anlegen, dann verschieben, dann DB-Transaktion. Bricht der Vorgang nach dem Verschieben ab, liegt die Datei in einem Projektordner ohne DB-Eintrag. Der nächste Re-Scan übernimmt sie als Ordner-Projekt.
- **Verschieben über Laufwerksgrenzen:** Scheitert `rename`, wird aus dem bereits geprüften Blob kopiert. Das Original wird nur gelöscht, wenn sein Hash noch dem gesicherten Stand entspricht.
- **Re-Scan einer bestehenden Bibliothek** (bereits Projekte vorhanden): Für lose Dateien im Hauptordner gilt Fall A. Hat eine bekannte Datei denselben Namen, wird die lose Datei eine neue Version davon (zuletzt aktualisiertes Projekt bei mehreren Treffern). Beim Erst-Import wird jede lose Datei ein neues Projekt (Abschnitt 9).
- **Fall A sichert vorher die Arbeitskopie:** Weicht sie vom HEAD ab, entsteht zuerst die Version „Automatisch gesichert vor dem Übernehmen“.
- **Option „Unterordner als Projekte übernehmen“ aus:** Dateien aus unbekannten Unterordnern werden wie lose Dateien in eigene Projektordner verschoben. Andere Dateien und die leeren Ordner bleiben unangetastet.
- **`ImportReport`** enthält zusätzlich `updated` (bekannte Datei mit neuem Inhalt) und `projectIds` (für `library://changed`).
- **Projekt-`created_at`/`updated_at`** neuer Projekte aus losen Dateien = Änderungsdatum der Datei.
- **Fortschritts-Events** höchstens alle 100 ms, das letzte (done = total) immer. Gleichzeitig läuft immer nur ein Import (`import_running`).

## 2026-12-10 – M4 Watcher

- **Aufbau:** `notify-debouncer-full` 0.8 (bringt `notify` 9 mit, daher kein eigener `notify`-Eintrag) leitet über einen `tokio::sync::mpsc`-Kanal an **einen** Worker-Thread weiter. Wartende Events werden zu einem Stapel zusammengefasst. Die Verarbeitung (`watcher::Processor`) ist ohne Tauri testbar und liefert `WatchOutcome`s; `tasks.rs` macht daraus Events.
- **Filter schon im notify-Callback:** Alles unter `.printvault/` wird verworfen, sonst entstünde durch die WAL-Schreibvorgänge der DB ein Dauerstrom an Events.
- **Stabilitätsprüfung pro Stapel:** ein gemeinsames Warteintervall für alle Dateien statt 1 s pro Datei. Wichtig, wenn ein ganzer Ordner hineinkopiert wird.
- **Vorgangs-Lock (`LibraryService::begin_operation`):** Import-Lauf und Watcher-Stapel schließen sich gegenseitig aus. Sonst könnten Re-Scan und Watcher dieselbe lose Datei gleichzeitig einsortieren, und es entstünde ein Duplikat-Projekt.
- **„Fehlt“-Status wird nicht gespeichert,** sondern beim Anzeigen live geprüft (Existenz der Arbeitskopie). Der Watcher meldet bei Löschungen nur `library://changed`. So kann der Zustand nie veralten.
- **Umbenannte Projektordner** (Fall D) erkennt `reconcile_moved_folder`: Gleicher relativer Dateiname und gleicher HEAD-Inhalt in einem Projekt, dessen Ordner fehlt, ergibt einen Treffer, und `folder_name` wird aktualisiert. Hatte das Projekt den Ordnernamen als Anzeigenamen, wird der Anzeigename mit umbenannt. Das greift im Watcher und beim Re-Scan.
- **Watcher läuft erst nach der Ersteinrichtung.** Beim Ordnerwechsel in den Einstellungen gibt es zuerst nur eine Vorschau (`preview_library`, ohne Nebenwirkungen). Erst „Wechseln & einlesen“ öffnet die Bibliothek und importiert, danach startet der Watcher. Damit wird nichts verschoben, bevor der Nutzer zugestimmt hat.
- **Stiller Re-Scan** alle `rescanIntervalMinutes` (Standard 5, 0 = aus) und beim Fokussieren des Fensters (höchstens 1×/min). Er überspringt Dateien, die in den letzten 15 s geändert wurden (`skip_recent`); die übernimmt der Watcher nach seiner Stabilitätsprüfung.
- **Gesperrte Dateien (Windows):** Ein-/Aussortieren wird mit Backoff 1/2/4/8/15 s wiederholt (≈ 30 s). Scheitert beim Verschieben nur das Löschen des Originals, wird die Kopie am Ziel zurückgenommen, damit ein neuer Versuch sauber startet.
- **Polling-Fallback**, wenn das native Watching nicht startet (z. B. inotify-Limit). Der Nutzer bekommt einen Hinweis mit `fs.inotify.max_user_watches`.
- **Unterdrückung eigener Schreibvorgänge:** Organizer, Restore und Export tragen Quelle (`None` = soll verschwinden) und Ziel (erwarteter Hash) für 5 s ein, case-insensitive. Hat die Datei inzwischen anderen Inhalt, wird das Event nicht unterdrückt.
- **Manuell zu testen:** Abnahme M4 mit echten Slicern (Bambu Studio, OrcaSlicer, PrusaSlicer); Windows-Sperren; Linux mit sehr vielen Ordnern (Polling-Fallback).

## 2026-12-10 – M5 Bibliotheksraster

- **Analyse-Warteschlange in der DB:** Migration `0003` ergänzt `versions.analyzed`. Ein einzelner Hintergrund-Worker (`tasks::kick_analysis`) arbeitet ausstehende Versionen in Runden zu 16 ab. Er wird angestoßen beim Öffnen der Bibliothek, nach Import, Re-Scan, Watcher-Stapeln und Wiederherstellen. Anforderungen während eines Laufs werden zusammengefasst und nicht parallel gestartet. Gleicher Blob → Metadaten und Vorschaubild werden übernommen statt neu gelesen. Kaputte Dateien gelten als analysiert, damit sie nicht endlos wiederholt werden.
- **3MF-Analyse gestreamt:** ZIP-Einträge werden einzeln gelesen (Größenlimit 10 MB für PNG, 20 MB für Konfigurationsdateien). `3D/3dmodel.model` wird nur bis `<resources>` gelesen, die Geometrie also nie. Ein Vorschaubild muss mit der PNG-Signatur beginnen. Druckzeit und Gewicht werden über alle Platten summiert, Filamenttypen dedupliziert. Der Klartext-Druckername aus `project_settings.config` hat Vorrang vor der internen ID aus `slice_info.config`.
- **Test-Fixtures:** Echte Slicer-Dateien liegen noch nicht vor. Die Tests erzeugen 3MF-Dateien im Aufbau von Bambu, Orca und Prusa im Code (`formats::threemf::tests`). Echte Dateien (< 500 KB) sollen später unter `src-tauri/tests/fixtures/` ergänzt werden.
- **Asset-Protokoll:** In der Konfiguration aktiviert, aber mit leerem Scope. Zur Laufzeit wird nur `<Bibliothek>/.printvault/thumbnails` freigegeben (`on_library_opened`).
- **`list_projects`:** Offset-Cursor (undurchsichtiger String), höchstens 1000 Einträge pro Seite. Das Raster lädt alle Seiten nacheinander, weil die Monatsgruppierung die vollständige Liste braucht. Messwert: 10.000 Projekte vollständig in ≈ 0,5 s (Release). Das Coverbild wird so gewählt: `cover_file_id`, sonst eine Datei mit Vorschaubild, sonst eine 3MF-Datei. `thumbnailPending` steuert den Shimmer: Er erscheint nur, solange die Analyse aussteht; danach zeigt die Kachel einen neutralen Platzhalter (STL/STEP bis M9).
- **Raster:** Zeilen-Virtualisierung mit `@tanstack/react-virtual`. Klebende Monatsüberschrift über einen `rangeExtractor`, der die aktive Überschrift immer mitrendert. Spaltenzahl (3–10), Gruppierung und eingeklappte Seitenleiste werden per `zustand/persist` in `localStorage` gemerkt; das sind reine Ansichtsvorlieben. `library://changed` lädt die Liste mit 250 ms Debounce neu.
- **Noch offen (folgt mit M6/M10):** Hover-Live-3D (M6), Tastaturnavigation, Kontextmenü und Öffnen per Klick (Detailansicht M6). Die Sortierung nach Name, Druckzeit und Versionsanzahl im UI kommt mit M8 (Backend kann bereits nach Name sortieren).
