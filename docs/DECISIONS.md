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

## 2026-12-10 – M6 Detailansicht & 3D

- **Detailansicht als Überlagerung** des Hauptbereichs (`store/detail.ts`, nicht persistiert). Das Raster bleibt darunter eingehängt, damit Scrollposition und geladene Seiten erhalten bleiben. Statt `framer-motion` gibt es eine kurze `tw-animate-css`-Einblendung (fade + zoom), mit `prefers-reduced-motion` ausgeschaltet. Esc schließt den Vergleich bzw. die Detailansicht.
- **Modelldaten** kommen per `read_model_bytes` als `tauri::ipc::Response` (ArrayBuffer) und werden auf dem Hauptthread mit `STLLoader`/`ThreeMFLoader` geparst. Danach: Z-up → Y-up, mittig, auf das Druckbett (y = 0) gestellt. LRU-Cache mit 5 Modellen in `three/loaders.ts`; beim Verdrängen werden Geometrien freigegeben. Jeder Viewer bekommt eine Kopie mit eigenen Materialien (für Drahtgitter), die beim Unmount freigegeben werden. Parsen im Worker kommt mit M9, zusammen mit STEP (`occt-import-js`).
- **Keine `Environment`-HDRs von drei:** Sie würden aus dem Netz geladen. Stattdessen Hemisphären- und zwei Richtungslichter, das funktioniert offline.
- **Kamera-Einpassung selbst gebaut** (statt drei `Bounds`) über die Bounding-Sphere. Ansichten Vorne/Oben/Iso, Doppelklick setzt zurück. Im Vergleich synchronisiert `CameraLink` beide Kameras über die `change`-Events der OrbitControls.
- **Hover-Live-3D:** Global gibt es höchstens eine Kachel mit Live-Canvas (`ui.hoverId`, 400 ms Verzögerung). Der Canvas wird nur für diese Kachel eingehängt und beim Verlassen ausgehängt; r3f gibt dabei den WebGL-Kontext frei. Ein geteilter Renderer (`View`/Scissor) wäre effizienter, ist aber deutlich komplexer. Wir prüfen das, falls es in der Praxis ruckelt. Keine Hover-Vorschau für STEP, Dateien > 40 MB und Modelle > 2 Mio. Dreiecke.
- **three.js wird nachgeladen** (`React.lazy` für Detailansicht und Hover). Der Start-Chunk ist damit ≈ 560 KB statt 1,5 MB. `chunkSizeWarningLimit` steht auf 1200 KB, weil three allein ≈ 1 MB hat und lokal geladen wird.
- **Export nie in die Bibliothek:** `export_version` lehnt Ziele innerhalb des Bibliotheksordners ab (`export_inside_library`). Sonst könnte eine Arbeitskopie ohne Sicherung ersetzt oder eine Datei am Watcher vorbei angelegt werden. Außerhalb wird atomar ersetzt, nachdem der Speichern-Dialog des Systems das Überschreiben bestätigt hat.
- **Fehlende Dateien** (Fall D): „Letzte Version wiederherstellen“ nutzt `restore_version(HEAD)`, das die Arbeitskopie neu schreibt. „Aus Bibliothek entfernen“ (`forget_missing_file`) ist ein Soft-Delete, nur erlaubt, wenn die Datei wirklich fehlt, und mit Bestätigungsdialog. Der Verlauf bleibt erhalten.
- **Noch offen:** Platten-Tabs für 3MF mit mehreren Platten (die Analyse kennt die Plattenzahl, der Viewer zeigt alle Objekte), Bearbeiten von Tags, Notizen und Favorit (M8), „Im Slicer öffnen“ und „Im Finder zeigen“ (M7), Pfeiltasten-Navigation im Raster (M10).

## 2026-12-10 – M7 Slicer-Integration

- **Erkennung als reine Logik über dem Trait `slicer::Fs`.** Die Plattformmodule `macos.rs`, `windows.rs` und `linux.rs` werden überall kompiliert und mit `MockFs` getestet. `slicer::detect` wählt per `cfg` das passende Modul. Echte Systemzugriffe stehen hinter `cfg`: Registry über `winreg`, nur `cfg(windows)`; Prozess-Flags `DETACHED_PROCESS | CREATE_NO_WINDOW`. Die Erkennung schlägt nie fehl, nicht Gefundenes wird nicht gelistet.
- **macOS-Bundles per Präfix statt fester Pfade.** Auf dem Entwicklungsrechner liegt PrusaSlicer als `PrusaSlicer-3.0.0-alpha15.app`. Gesucht wird in `/Applications`, `/Applications/Original Prusa Drivers` und `~/Applications` nach normalisierten Namen („bambustudio…“, „orcaslicer…“, „prusaslicer…“). Mehrere Funde: Der unversionierte Name gewinnt, sonst der lexikografisch größte; die Version erscheint im Anzeigenamen. Unter Linux gilt dasselbe für AppImages in `~/Applications` und `~/AppImages`.
- **Windows:** zuerst `%ProgramFiles%`, `%ProgramW6432%`, `%ProgramFiles(x86)%` und `%LOCALAPPDATA%\Programs`, dann `Uninstall\*` (`DisplayName`-Präfix + `InstallLocation` + Programmname). Konnte nur gegen die winreg-Quellen geprüft, nicht unter Windows kompiliert werden. Den Build übernimmt der Release-Workflow, manuell testen auf Windows 11.
- **Linux:** PATH (`which`-Crate) → Flatpak (`flatpak info <id>`) → AppImage.
- **Eigene Slicer und Standard je Dateityp** liegen in den App-Einstellungen (`customSlicers`, `defaultSlicers`), nicht in der Bibliothek. Die Auswahl erfolgt so: explizit gewählt → Standard des Typs → erster verfügbarer (`slicer::resolve`, im Frontend gespiegelt in `lib/slicers.ts`). Entfernte Slicer verschwinden auch aus den Standards. Die Erkennung wird zwischengespeichert; „Erneut suchen“ erzwingt eine neue.
- **Start ohne Warten.** Der Kindprozess wird in einem Thread eingesammelt (keine Zombies). `.app` startet über `open -a`, Flatpak über `flatpak run`. Fehlt die Arbeitskopie, wird nicht gestartet (`working_copy_missing`).
- **Ältere Version im Slicer:** Sie wird als Kopie in `.printvault/tmp/preview/<Name>_v<n>.<ext>` geöffnet. Der Watcher ignoriert `.printvault`, Änderungen daran werden also bewusst nicht versioniert; die UI weist darauf hin. Die Kopien werden beim nächsten Start mit `tmp/` aufgeräumt.
- **Im Dateimanager zeigen** über `tauri-plugin-opener` (`reveal_item_in_dir`). Fehlt die Datei, wird der Projektordner gezeigt.
- **Ersteinrichtung:** Ein neuer Schritt „Slicer“ wählt einen Standard für alle Dateitypen. Cmd/Strg+O öffnet in der Detailansicht im Standard-Slicer.

## 2026-12-10 – M8 Suche, Filter, Tags, Favoriten, Notizen

- **Ein Abfragepfad:** `ProjectQuery` umfasst Freitext, Tags, Zeitraum, Dateityp, Favoriten, Drucker/Filament/Slicer und Sortierung. `search` und `list_projects` nutzen dieselbe Funktion; das WHERE baut `search::filter_sql` zusammen.
- **Freitext:** Die Eingabe wird in alphanumerische Begriffe zerlegt, aus jedem wird `"begriff"*`. Alle Begriffe müssen vorkommen, die Suche läuft über FTS5 (Name, Dateinamen, Tags, Notizen; `unicode61 remove_diacritics 2` → „uberhang“ findet „Überhang“). Anführungszeichen werden verdoppelt, die FTS-Syntax kann also nicht von außen eingeschleust werden.
- **Drucker-, Filament- und Slicer-Filter** beziehen sich auf die **HEAD-Versionen** der Dateien eines Projekts. Filament ist eine Liste („PETG, PLA“) und wird elementweise verglichen, ein Teilwort trifft nicht. Die Facetten (`list_facets`) zählen Projekte, nicht Dateien.
- **Zeiträume** rechnet das Frontend in lokaler Zeit aus („Heute“, 7/30 Tage, Dieses Jahr, Benutzerdefiniert mit eingeschlossenem Endtag). Ans Backend gehen ISO-Grenzen in UTC: `from` inklusive, `to` exklusive. Das Datumsfeld richtet sich nach der Gruppierung (Erstellt/Geändert).
- **Suchsyntax** wird nur im Frontend geparst (`lib/searchSyntax.ts`): `tag:`/`#`, `typ:` (stp → step), `nach:`/`ab:`, `vor:`/`bis:` (inklusive Tag), `ist:favorit`, Werte in Anführungszeichen. Ungültiges bleibt Freitext. Syntax und Chips werden kombiniert: Tags und Typen vereinigt, Zeiträume geschnitten.
- **Sortierung** nach Druckzeit (längste HEAD-Druckzeit, ohne Angabe ans Ende) und nach Anzahl Versionen. Bei Sortierung nach Name, Druckzeit oder Versionen gibt es keine Monatsgruppen.
- **Tags:** Vor dem Speichern wird `#` entfernt, Leerraum zusammengefasst, auf 40 Zeichen gekürzt und ohne Groß-/Kleinschreibung dedupliziert. Eine vorhandene Schreibweise wird wiederverwendet; ungenutzte Tags werden gelöscht. Tags, Notizen und Favorit ändern `updated_at` **nicht**, denn „Zuletzt geändert“ meint die Dateien. Der Suchindex wird bei jeder Änderung im selben Vorgang aktualisiert.
- **Notizen** werden 800 ms nach der letzten Eingabe, beim Verlassen des Feldes und beim Schließen gespeichert. Der Editor wird pro Projekt neu eingehängt (`key`), damit ungesicherte Notizen nie beim falschen Projekt landen; dafür gibt es einen Regressionstest.
- **Messwerte (Release, 10.000 Projekte, erste Seite à 500):** Teilname 0,8 ms, Datumsbereich 3,9 ms, Tag 7,3 ms, Typ + Drucker 19,6 ms, alles kombiniert nach Druckzeit 6,1 ms. Akzeptanzgrenze 100 ms; im Release-Build wird sie per Test geprüft.
- **Umbenennen und Löschen von Projekten** folgen mit dem Kontextmenü in M10.

## 2026-12-11 – M9 STEP & gerenderte Vorschaubilder

- **STEP im Worker:** `three/step.worker.ts` lädt `occt-import-js` (WASM ≈ 7,6 MB, über `?url` lokal gebündelt, kein Netz) und liefert Dreiecksnetze als übertragbare `Float32Array`/`Uint32Array` (`three/meshPayload.ts`). Parameter: Einheit mm, Sehnenfehler 0,1 % der Bounding-Box, 0,5 rad Winkel. Ein Worker für die ganze App (`three/stepClient.ts`), nach 60 s ohne Arbeit beendet, weil das WASM-Modul viel Speicher belegt. Farben aus der STEP-Datei werden je Netz übernommen.
- **STL/3MF werden weiter auf dem Hauptthread geparst.** Die three-Loader sind schnell genug (≈ 200 ms bei 50 MB), Hover-Vorschau gibt es ohnehin nur bis 40 MB. `parseModel` ist jetzt asynchron, damit STEP denselben Weg nimmt. STL-Normalen werden immer neu berechnet, weil viele Exporter Null-Normalen schreiben (sonst schwarzes Modell).
- **Keine Hover-Live-Vorschau für STEP:** Die Umwandlung dauert je nach Datei Sekunden; die Detailansicht zeigt STEP dagegen in 3D („STEP-Datei wird umgewandelt…“).
- **Aufträge werden abgeholt, nicht nur gemeldet:** Das Backend kennt die offenen Aufträge (`list_thumbnail_jobs`: analysierte HEAD-Versionen ohne Bild, deren Rendern nicht fehlgeschlagen ist). `thumbnails://needed` und `import://finished` sind nur der Anstoß zum Abholen. So gehen keine Aufträge verloren, wenn das Frontend gerade nicht lief.
- **Offscreen-Renderer:** ein einziger `WebGLRenderer` auf einem nicht eingehängten Canvas, 512×512, transparenter Hintergrund, Iso-Kamera wie im Viewer, gleiche Lichter. Höchstens 2 Aufträge gleichzeitig (`three/thumbnailQueue.ts`, testbar ohne three); das Rendern selbst ist synchron, `toBlob` kopiert das Bild beim Aufruf. Bei Kontextverlust wird der Renderer neu angelegt. Dateien über 150 MB bekommen kein gerendertes Bild.
- **PNG-Übertragung binär:** `save_rendered_thumbnail` nimmt den Request-Body roh (`tauri::ipc::Request`), die Versions-ID steht im Header `x-version-id` (kein JSON-Array). Das Backend prüft PNG-Signatur und Größe (≤ 8 MB), übernimmt das Bild für alle Versionen mit gleichem Blob und überschreibt nie ein eingebettetes Bild.
- **Fehlschläge:** `report_thumbnail_failed` setzt `versions.thumbnail_failed` (Migration 0004) für alle Versionen mit gleichem Inhalt; die Kachel zeigt dann den neutralen Platzhalter statt endlos zu schimmern. Beim Öffnen der Bibliothek wird das zurückgesetzt, jeder Fehlschlag wird also einmal pro Start neu versucht. `thumbnailPending` ist jetzt „noch nicht analysiert **oder** Bild fehlt und Rendern nicht fehlgeschlagen“.
