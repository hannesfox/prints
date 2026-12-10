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
