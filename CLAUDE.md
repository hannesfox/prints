# CLAUDE.md – Prints (3D-Druck-Bibliothek)

> App-Name: **Prints** (früher Arbeitsname „PrintVault“). Bundle-ID `com.hannesfox.printvault` und interner Ordner `.printvault` bleiben bewusst unverändert, siehe `docs/DECISIONS.md` (2026-12-12). Wo unten noch „PrintVault“ steht, ist „Prints“ gemeint.

Diese Datei ist die verbindliche Bauanleitung für das Projekt. Lies sie vollständig, bevor du Code schreibst, und halte dich an Architektur, Konventionen und Meilenstein-Reihenfolge. Wenn eine Entscheidung hier nicht geregelt ist: einfachste robuste Lösung wählen und in `docs/DECISIONS.md` kurz festhalten.

---

## 1. Projektziel

Eine plattformübergreifende Desktop-App (Windows, macOS, Linux) zur Verwaltung von 3D-Druckdateien (`.3mf`, `.stl`, `.step`/`.stp`, `.obj`, `.gcode`/`.gco`/`.bgcode`) – aufgebaut wie die Apple-Fotos-Mediathek, nur für 3D-Modelle.

Kernfunktionen:

1. **Bibliotheksordner** wird beim ersten Start gewählt (später in den Einstellungen änderbar).
2. **Automatisches Einsortieren:** Wird eine Datei (z. B. aus dem Slicer) in den Bibliotheksordner gespeichert, legt die App einen Projektordner `Name_JJJJ-MM-TT` an und verschiebt die Datei hinein.
3. **Versionierung wie bei Git:** Jede Änderung einer Datei erzeugt eine neue Version. Man kann jede ältere Version ansehen und wiederherstellen – ohne dass Verlauf verloren geht.
4. **Bestehende Dateien** im Ordner werden beim ersten Start (und beim Ordnerwechsel) importiert und einsortiert.
5. **Bibliotheksansicht:** scrollbares Raster mit Vorschaubildern, gruppiert nach Monat/Jahr; Live-3D-Ansicht beim Hovern und in der Detailansicht.
6. **Detailansicht:** großes 3D-Modell, Dateiliste, Versionsverlauf, Metadaten, Tags, Notizen.
7. **„In Slicer öffnen“:** Bambu Studio, OrcaSlicer, PrusaSlicer automatisch erkennen und starten; eigene Pfade konfigurierbar.
8. **Suche & Filter:** nach Name, Datum, Dateityp, Tags, Favoriten, Notizen.
9. **Schöne, einfache UI** mit Hell/Dunkel-Modus. UI-Sprache: **Deutsch** (i18n-fähig vorbereiten).

---

## 2. Tech-Stack

| Bereich | Technologie |
|---|---|
| App-Rahmen | **Tauri 2** |
| Backend | **Rust** (stable, Edition 2021), `tokio` |
| Frontend | **React 18 + TypeScript + Vite** |
| Styling | **Tailwind CSS** + **shadcn/ui** (Radix-Basis) + `lucide-react` Icons |
| 3D | **three.js** über `@react-three/fiber` + `@react-three/drei` |
| STEP im Frontend | `occt-import-js` (OpenCascade als WASM) in einem **Web Worker** |
| Virtualisiertes Raster | `@tanstack/react-virtual` |
| State | `zustand` (UI-State), `@tanstack/react-query` (Backend-Daten) |
| Datenbank | **SQLite** via `rusqlite` (Feature `bundled`) mit **FTS5** |
| Dateiüberwachung | `notify` + `notify-debouncer-full` |
| 3MF-Parsing | `zip` + `quick-xml` |
| STL-Parsing (Metadaten) | `stl_io` |
| Hashing | `blake3` |
| Sonstiges | `chrono`, `serde`, `serde_json`, `thiserror`, `anyhow` (nur in main), `tracing` + `tracing-subscriber`, `uuid`, `walkdir`, `directories`, `which` |
| Tauri-Plugins | `tauri-plugin-dialog`, `tauri-plugin-opener`, `tauri-plugin-store`, `tauri-plugin-log`, später `tauri-plugin-updater` |

Keine weiteren großen Abhängigkeiten ohne Begründung in `docs/DECISIONS.md`.

---

## 3. Projekt anlegen

```bash
# Voraussetzungen: Rust (rustup), Node.js LTS, pnpm
# Linux zusätzlich: webkit2gtk-4.1, libayatana-appindicator3, librsvg2 (siehe Tauri-Doku "Prerequisites")

pnpm create tauri-app@latest printvault -- --template react-ts --manager pnpm
cd printvault
pnpm add three @react-three/fiber @react-three/drei @tanstack/react-virtual @tanstack/react-query zustand lucide-react occt-import-js clsx tailwind-merge date-fns
pnpm add -D tailwindcss postcss autoprefixer @types/three vitest @testing-library/react
pnpm tauri add dialog
pnpm tauri add opener
pnpm tauri add store
pnpm tauri add log
# shadcn/ui initialisieren und Basis-Komponenten hinzufügen (button, dialog, input, dropdown-menu, tooltip, slider, tabs, badge, scroll-area, toast/sonner)
```

Rust-Abhängigkeiten in `src-tauri/Cargo.toml` ergänzen (siehe Abschnitt 2).

### Wichtige Befehle

```bash
pnpm tauri dev          # Entwicklung
pnpm tauri build        # Release-Build (.msi/.exe, .dmg/.app, .AppImage/.deb/.rpm)
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml
pnpm vitest run
pnpm lint && pnpm typecheck
```

Vor jedem Commit: `cargo fmt`, `cargo clippy -D warnings`, `cargo test`, `pnpm typecheck`, `pnpm vitest run` müssen grün sein.

---

## 4. Verzeichnisstruktur

```
printvault/
├─ CLAUDE.md
├─ docs/
│  ├─ DECISIONS.md            # Architekturentscheidungen (kurz, datiert)
│  └─ VERSIONING.md           # Detailbeschreibung Versionsmodell (aus Abschnitt 7 ableiten)
├─ src/                       # React-Frontend
│  ├─ main.tsx, App.tsx
│  ├─ api/                    # typisierte Wrapper um invoke() + Event-Listener
│  │  ├─ commands.ts
│  │  ├─ events.ts
│  │  └─ types.ts             # spiegelt Rust-DTOs exakt
│  ├─ components/
│  │  ├─ library/             # LibraryGrid, ProjectTile, DateSectionHeader, ZoomSlider
│  │  ├─ detail/              # DetailView, ModelViewer, FileList, VersionTimeline, MetaPanel
│  │  ├─ search/              # SearchBar, FilterChips, SmartAlbums
│  │  ├─ settings/            # SettingsDialog, SlicerSettings, LibraryFolderPicker
│  │  ├─ onboarding/          # FirstRunWizard, ImportProgress
│  │  └─ ui/                  # shadcn-Komponenten
│  ├─ three/
│  │  ├─ loaders.ts           # STL/3MF via three-Loader, STEP via Worker
│  │  ├─ step.worker.ts       # occt-import-js
│  │  ├─ ModelScene.tsx       # Licht, Boden, Kamera-Fit, OrbitControls
│  │  └─ renderThumbnail.ts   # Offscreen-Rendering für fehlende Vorschaubilder
│  ├─ store/                  # zustand-Stores
│  ├─ hooks/
│  ├─ i18n/de.ts
│  └─ styles/
└─ src-tauri/
   ├─ Cargo.toml
   ├─ tauri.conf.json
   ├─ capabilities/default.json
   └─ src/
      ├─ main.rs              # nur Aufruf von lib::run()
      ├─ lib.rs               # Tauri-Builder, State, Plugins, Commands registrieren
      ├─ error.rs             # AppError (thiserror) + Serialize für Frontend
      ├─ config.rs            # Einstellungen (Bibliothekspfad, Slicer, Optionen)
      ├─ db/
      │  ├─ mod.rs            # Connection-Pool / Mutex, Migrationen
      │  ├─ migrations/       # 0001_init.sql, ...
      │  └─ queries.rs
      ├─ library/
      │  ├─ mod.rs            # LibraryService – zentrale Fassade
      │  ├─ organizer.rs      # Projektordner anlegen, Namen säubern, Konflikte
      │  ├─ importer.rs       # Erst-Import / Re-Scan
      │  └─ naming.rs         # Namens-/Datumslogik, Sanitizing
      ├─ vcs/                 # Git-artige Versionierung
      │  ├─ mod.rs
      │  ├─ object_store.rs   # inhaltsadressierter Blob-Speicher
      │  ├─ commit.rs         # Versionen anlegen
      │  ├─ restore.rs        # Wiederherstellen / Exportieren
      │  └─ gc.rs             # Aufräumen nicht referenzierter Blobs
      ├─ watcher/
      │  ├─ mod.rs            # notify-Setup, Debounce, Event-Routing
      │  ├─ stability.rs      # "Datei fertig geschrieben?"-Prüfung
      │  └─ suppress.rs       # eigene Schreibvorgänge ignorieren
      ├─ formats/
      │  ├─ mod.rs            # FileKind-Erkennung
      │  ├─ threemf.rs        # Thumbnails + Metadaten aus 3MF
      │  ├─ stl.rs
      │  └─ step.rs           # nur Header-Metadaten (FILE_NAME, Datum)
      ├─ thumbnails.rs        # Cache-Verwaltung
      ├─ slicer/
      │  ├─ mod.rs            # SlicerInfo, Erkennung, Start
      │  ├─ windows.rs
      │  ├─ macos.rs
      │  └─ linux.rs
      ├─ search.rs            # FTS5-Abfragen + Filter
      └─ commands.rs          # alle #[tauri::command]-Funktionen (dünn!)
```

**Regel:** `commands.rs` enthält keine Logik – nur Parameter entgegennehmen, Service aufrufen, DTO zurückgeben. Logik lebt in den Modulen und ist ohne Tauri testbar.

---

## 5. Bibliotheksordner – Aufbau auf der Festplatte

```
<Bibliothek>/
├─ .printvault/                       # interne Daten (versteckt), NIE vom Watcher als Import behandeln
│  ├─ library.db                      # SQLite
│  ├─ objects/                        # Git-artiger Blob-Speicher
│  │  └─ ab/cdef0123…                 # Dateiname = blake3-Hash (hex), erste 2 Zeichen = Unterordner
│  ├─ thumbnails/<file_id>.png
│  ├─ covers/                         # eigene Titelbilder
│  ├─ trash/<projekt_id>/             # „Zuletzt gelöscht“, 30 Tage
│  ├─ tmp/                            # Zwischenablage für atomare Operationen
│  └─ library.json                    # Bibliotheks-ID + Schema-Version
├─ Benchy_2026-12-10/                 # Projektordner
│  ├─ Benchy.3mf                      # = aktuelle Version (Arbeitskopie)
│  └─ Benchy_Teil2.stl                # weitere Dateien des Projekts erlaubt
└─ Halterung_2026-12-11/
   └─ Halterung.step
```

- Projektordner enthält **immer nur die aktuelle Version** jeder Datei (wie ein Git-Working-Tree). Alte Versionen liegen ausschließlich in `.printvault/objects/`.
- Unter Windows `.printvault` zusätzlich mit Attribut „versteckt“ versehen.
- Die Bibliothek ist dadurch **portabel**: Ordner kopieren = Bibliothek inkl. Verlauf kopieren.
- App-Einstellungen (welcher Bibliotheksordner, Slicer-Pfade, Theme) liegen **nicht** in der Bibliothek, sondern im App-Config-Verzeichnis (`tauri-plugin-store`, Datei `settings.json`).

---

## 6. Datenmodell (SQLite)

Migrationen als nummerierte SQL-Dateien, ausgeführt über `PRAGMA user_version`. Immer `PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;`.

```sql
-- 0001_init.sql
CREATE TABLE projects (
  id            TEXT PRIMARY KEY,          -- UUID v4
  name          TEXT NOT NULL,             -- Anzeigename (änderbar)
  folder_name   TEXT NOT NULL UNIQUE,      -- relativer Ordnername, z. B. "Benchy_2026-12-10"
  created_at    TEXT NOT NULL,             -- ISO 8601 UTC
  updated_at    TEXT NOT NULL,
  favorite      INTEGER NOT NULL DEFAULT 0,
  notes         TEXT NOT NULL DEFAULT '',
  cover_file_id TEXT                       -- welches Vorschaubild die Kachel zeigt
);

CREATE TABLE files (
  id                 TEXT PRIMARY KEY,     -- UUID, stabil über alle Versionen
  project_id         TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  file_name          TEXT NOT NULL,        -- "Benchy.3mf"
  kind               TEXT NOT NULL,        -- '3mf' | 'stl' | 'step'
  head_version_id    TEXT,                 -- aktuelle Version (wie Git HEAD)
  deleted_at         TEXT,                 -- Soft-Delete
  UNIQUE(project_id, file_name)
);

CREATE TABLE versions (
  id              TEXT PRIMARY KEY,        -- UUID
  file_id         TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  number          INTEGER NOT NULL,        -- 1, 2, 3 … (fortlaufend je Datei)
  parent_id       TEXT REFERENCES versions(id),  -- vorherige Version (wie Git-Parent)
  blob_hash       TEXT NOT NULL,           -- blake3 hex → objects/
  size            INTEGER NOT NULL,
  created_at      TEXT NOT NULL,
  message         TEXT NOT NULL,           -- z. B. "Importiert", "Gespeichert aus Slicer", "Wiederhergestellt aus v2"
  source          TEXT NOT NULL,           -- 'import' | 'watch' | 'restore' | 'manual'
  restored_from   TEXT REFERENCES versions(id),
  label           TEXT,                    -- optionaler Name/Tag wie "funktioniert gut"
  UNIQUE(file_id, number)
);

CREATE TABLE blobs (
  hash      TEXT PRIMARY KEY,
  size      INTEGER NOT NULL,
  refcount  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE thumbnails (
  version_id  TEXT PRIMARY KEY REFERENCES versions(id) ON DELETE CASCADE,
  path        TEXT NOT NULL,               -- relativ zu .printvault/thumbnails
  source      TEXT NOT NULL                -- 'embedded' | 'rendered'
);

CREATE TABLE meta (
  version_id  TEXT NOT NULL REFERENCES versions(id) ON DELETE CASCADE,
  key         TEXT NOT NULL,               -- 'printer', 'filament_type', 'print_time_s', 'weight_g', 'slicer', 'plates', …
  value       TEXT NOT NULL,
  PRIMARY KEY (version_id, key)
);

CREATE TABLE tags (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE project_tags (
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  tag_id     TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY (project_id, tag_id)
);

CREATE VIRTUAL TABLE search_index USING fts5(
  project_id UNINDEXED, name, file_names, tags, notes,
  tokenize = 'unicode61 remove_diacritics 2'
);
```

`search_index` wird im Service-Code bei jeder relevanten Änderung aktualisiert (kein Trigger-Wildwuchs).

---

## 7. Versionierung (Git-artig) – verbindliches Modell

Inspiriert von Git, aber **selbst implementiert** (keine `git`-Abhängigkeit, kein `.git`-Ordner). Grund: 3MF-Dateien sind ZIP-Archive – Git-Deltas bringen nichts, und Nutzer sollen kein Git installieren müssen.

### 7.1 Begriffe

| Git | PrintVault |
|---|---|
| Blob (inhaltsadressiert) | Blob in `.printvault/objects/<hash>` |
| Commit mit Parent | `versions`-Eintrag mit `parent_id` |
| HEAD | `files.head_version_id` |
| Working Tree | Datei im Projektordner |
| `git revert` / Checkout alter Stand | **Wiederherstellen** = neue Version mit Inhalt der alten |
| Tag | `versions.label` |

### 7.2 Regeln

1. **Inhaltsadressiert:** Blob-Name = `blake3(Dateiinhalt)` als Hex. Gleicher Inhalt wird nur einmal gespeichert (Deduplizierung).
2. **Neue Version nur bei geändertem Inhalt:** Ist der Hash identisch mit dem HEAD-Blob → keine neue Version (Slicer speichern manchmal ohne Änderung).
3. **Verlauf ist linear und unveränderlich.** Versionen werden nie überschrieben. Einzige Ausnahme: „Als eigenes Projekt ablegen“ verschiebt eine falsch zugeordnete neueste Version (siehe `docs/DECISIONS.md`, 2027-01-01).
4. **Wiederherstellen ist nicht-destruktiv:** Wiederherstellen von v2 bei HEAD = v5 erzeugt **v6** mit Blob von v2, `source='restore'`, `restored_from=v2`, Nachricht „Wiederhergestellt aus Version 2“. Danach wird die Arbeitskopie im Projektordner ersetzt. So kann man jederzeit auch zu v5 zurück.
5. **Weitere Aktionen pro Version:**
   - „Als Kopie exportieren…“ (Speichern-Dialog, Blob dorthin kopieren)
   - „Diese Version im Slicer öffnen“ → Blob nach `.printvault/tmp/preview/<Name>_v<n>.<ext>` kopieren und öffnen (read-only Hinweis in UI: Änderungen daran werden nicht versioniert)
   - Label setzen/ändern
   - 3D-Vorschau und Metadaten der Version ansehen; zwei Versionen nebeneinander vergleichen (Metadaten-Diff: Druckzeit, Filament, Gewicht, Drucker)
6. **Speicherplatz:** Standardmäßig unbegrenzte Historie. Einstellung „Maximal N Versionen pro Datei behalten“ (0 = unbegrenzt). Versionen mit Label werden nie automatisch gelöscht. Nach dem Löschen: `gc` entfernt Blobs mit `refcount = 0`. Einstellungen zeigen belegten Speicher der Historie.

### 7.3 Atomarer Commit-Ablauf (`vcs::commit`)

```
1. Datei streamend lesen → blake3-Hash + Größe
2. Wenn Hash == HEAD-Blob → abbrechen (keine Änderung)
3. Wenn Blob nicht existiert:
     in .printvault/tmp/<uuid> kopieren → fsync → rename nach objects/<xx>/<rest>
4. DB-Transaktion:
     blobs upsert (refcount+1), versions insert (number = max+1, parent = HEAD),
     files.head_version_id = neu, projects.updated_at = jetzt, Metadaten + Thumbnail-Job anstoßen
5. Event "library://changed" ans Frontend
```

Blob-Dateien nach dem Schreiben auf read-only setzen. Beim Start: verwaiste Dateien in `tmp/` löschen.

### 7.4 Integritätsprüfung

Befehl „Bibliothek prüfen“ in den Einstellungen: alle Blobs neu hashen, fehlende/beschädigte melden, Arbeitskopien mit HEAD vergleichen (abweichende Arbeitskopie → als neue Version übernehmen, nachdem der Nutzer bestätigt hat).

---

## 8. Dateiüberwachung & automatisches Einsortieren

### 8.1 Watcher

- `notify` **rekursiv** auf den Bibliotheksordner, mit `notify-debouncer-full` (Timeout ca. 1500 ms).
- **Ignorieren:** alles unter `.printvault/`, versteckte Dateien, temporäre Dateien (`*.tmp`, `*.part`, `~*`, `.~lock*`, Dateien die mit `.` beginnen), nicht unterstützte Endungen.
- Unterstützte Endungen (case-insensitive): `.3mf`, `.stl`, `.step`, `.stp`, `.obj`, `.gcode`, `.gco`, `.bgcode`.
- Events werden über einen `tokio::mpsc`-Kanal an **einen** einzelnen Worker gereiht (keine parallelen Schreibzugriffe auf dieselbe Datei).

### 8.2 Stabilitätsprüfung (`watcher::stability`)

Bevor eine Datei verarbeitet wird:
1. Größe + mtime lesen, 1000 ms warten, erneut lesen – müssen gleich sein (max. 30 s Versuche).
2. Datei exklusiv zum Lesen öffnen können (Windows: Sharing-Violation abfangen und erneut versuchen).
3. Bei 3MF: ZIP muss sich öffnen lassen (schützt vor halb geschriebenen Dateien).

### 8.3 Unterdrückung eigener Schreibvorgänge (`watcher::suppress`)

Jede Datei, die die App selbst schreibt/verschiebt/ersetzt, wird mit Pfad + erwartetem Hash für ca. 5 s in eine Suppress-Liste eingetragen. Watcher-Events dazu werden verworfen. Sonst entstehen Endlosschleifen.

### 8.4 Fall A – Neue Datei direkt im Hauptordner

Beispiel: Slicer speichert `<Bibliothek>/Benchy.3mf`.

```
1. Stabilitätsprüfung
2. Gibt es bereits ein Projekt mit einer Datei gleichen Namens (file_name, case-insensitive)?
   → JA:  als neue Version dieser Datei committen (Abschnitt 7.3),
          Arbeitskopie im Projektordner ersetzen, Datei im Hauptordner entfernen.
          Toast: "Benchy.3mf – Version 3 gespeichert".
          Gibt es mehrere Treffer: das zuletzt aktualisierte Projekt nehmen.
   → NEIN: neues Projekt anlegen:
          Ordnername = "<Stamm>_<JJJJ-MM-TT>" (Datum = heute, lokale Zeit)
          Konflikt → "<Stamm>_<JJJJ-MM-TT>_2", "_3", …
          Datei hineinverschieben (gleicher Datenträger: rename; sonst copy + verify + delete)
          Version 1 committen (source='watch', message="Hinzugefügt").
          Toast: "Neues Projekt: Benchy".
```

**Warum Fall A wichtig ist:** Slicer merken sich den letzten Speicherort. Wenn der Nutzer das Projekt erneut speichert, landet es wieder im Hauptordner – das muss als neue Version erkannt werden, nicht als Duplikat.

### 8.5 Fall B – Datei in einem Projektordner wurde geändert

Typisch, wenn der Nutzer die Datei über „In Slicer öffnen“ geöffnet hat und im Slicer speichert.
→ Stabilitätsprüfung → als neue Version committen (wenn Hash anders).

### 8.6 Fall C – Neue Datei in einem bestehenden Projektordner

→ Als neue Datei dem Projekt hinzufügen (Version 1).

### 8.7 Fall D – Datei/Ordner extern gelöscht oder umbenannt

- Gelöschte Arbeitskopie: Datei als „fehlt“ markieren, **Verlauf bleibt erhalten**. UI bietet „Letzte Version wiederherstellen“ oder „Aus Bibliothek entfernen“.
- Umbenannter Projektordner: per Rename-Event oder beim Re-Scan über Datei-Hashes zuordnen und `folder_name` aktualisieren.
- Neuer Unterordner mit Dateien von außen (z. B. hineinkopiert): wie Import (Abschnitt 9) behandeln.

### 8.8 Namens-Sanitizing (`library::naming`)

- Verbotene Zeichen für Windows ersetzen: `< > : " / \ | ? *` und Steuerzeichen → `_`
- Reservierte Namen (CON, PRN, AUX, NUL, COM1–9, LPT1–9) → Suffix `_`
- Punkte/Leerzeichen am Ende entfernen, Länge des Ordnernamens auf 100 Zeichen begrenzen
- Unicode beibehalten (Umlaute erlaubt); Vergleich case-insensitive (macOS/Windows sind meist case-insensitive)

---

## 9. Import bestehender Dateien

Ausgelöst beim ersten Start, beim Wechsel des Bibliotheksordners und manuell über „Ordner neu einlesen“.

1. Mit `walkdir` alle unterstützten Dateien finden (`.printvault` ausgenommen).
2. **Dialog vor dem Import** (FirstRunWizard): Anzahl gefundener Dateien anzeigen, kurz erklären, was passiert, Option „Unterordner als Projekte übernehmen“ (Standard: an).
3. Regeln:
   - **Lose Datei im Hauptordner** → neues Projekt `Name_JJJJ-MM-TT`, Datum = **Änderungsdatum der Datei** (nicht heute). Datei verschieben.
   - **Datei in einem Unterordner** (Option an) → Unterordner wird **unverändert** als Projekt übernommen (Projektname = Ordnername, `created_at` = ältestes Änderungsdatum der enthaltenen Dateien). Nichts wird verschoben.
   - **Tiefer verschachtelte Ordner** → oberster Unterordner unterhalb der Bibliothek bildet das Projekt; Dateien bleiben, wo sie sind (`file_name` speichert dann den relativen Pfad innerhalb des Projekts).
   - Jede Datei bekommt Version 1 (`source='import'`, message="Importiert").
4. Import läuft im Hintergrund, Fortschritt per Event `import://progress { done, total, current }`. Die UI zeigt einen Fortschrittsbalken und füllt das Raster live.
5. Import ist **idempotent**: Bereits bekannte Dateien (Pfad + Hash) werden übersprungen.
6. Fehler bei einzelnen Dateien brechen den Import nicht ab – sammeln und am Ende anzeigen.
7. Thumbnails werden nach dem Import in einer separaten Warteschlange erzeugt (Raster zeigt Platzhalter-Shimmer, bis das Bild da ist).

---

## 10. Dateiformate & Vorschaubilder

### 10.1 3MF (`formats::threemf`)

3MF = ZIP-Archiv. Vorschaubild in dieser Reihenfolge suchen (erstes Vorhandenes gewinnt):

1. `Metadata/plate_1.png` (Bambu Studio / OrcaSlicer)
2. `Metadata/thumbnail.png` (PrusaSlicer & Standard)
3. `Metadata/top_1.png`, `Metadata/pick_1.png` nicht verwenden (technische Bilder)
4. Beziehung aus `_rels/.rels` mit Typ `…/metadata/thumbnail`
5. Sonst: kein eingebettetes Bild → Frontend rendert (10.3)

Metadaten (best effort, Fehler ignorieren):
- `Metadata/slice_info.config` (Bambu/Orca, XML): Druckzeit (`prediction`), Gewicht (`weight`), Filamenttyp/-farbe, Druckermodell
- `Metadata/project_settings.config` (JSON): `printer_model`, `filament_type`
- `Metadata/Slic3r_PE.config` (Prusa, Textzeilen `; key = value`)
- `3D/3dmodel.model` – `<metadata name="Title">`, `Designer`, `Application`
- Anzahl Platten (Anzahl `plate_*.png` oder Plate-Einträge)

Alle Werte normalisiert in `meta` speichern (`print_time_s`, `weight_g`, `filament_type`, `printer`, `slicer`, `plates`, `title`, `designer`).

Wichtig: Große 3MF-Dateien (>100 MB) nicht komplett in den Speicher laden – ZIP-Einträge einzeln lesen.

### 10.2 STL & STEP

- STL: Dreiecksanzahl und Bounding-Box (mm) als Metadaten (`stl_io`, bei ASCII + Binär). Kein eingebettetes Bild → Frontend rendert.
- STEP: Nur Header (`FILE_NAME`, `FILE_DESCRIPTION`, Ursprungssoftware) per Textsuche in den ersten 64 KB auslesen. Geometrie wird ausschließlich im Frontend per `occt-import-js` geladen.

### 10.3 Gerenderte Vorschaubilder

- Backend legt Thumbnail-Jobs für Versionen ohne eingebettetes Bild in eine Warteschlange und sendet `thumbnails://needed { version_id, kind }`.
- Frontend hat einen unsichtbaren Offscreen-Renderer (`three/renderThumbnail.ts`): Modell laden, Kamera isometrisch einpassen, 512×512 PNG mit transparentem Hintergrund rendern, per Command `save_rendered_thumbnail(version_id, png_bytes)` ans Backend schicken.
- Maximal 2 Renders gleichzeitig; STEP-Konvertierung immer im Worker.
- Cache: `.printvault/thumbnails/<version_id>.png`. Im Frontend über `convertFileSrc()` laden (Asset-Protokoll aktivieren und Scope auf `.printvault/thumbnails/**` beschränken).

---

## 11. Slicer-Integration (`slicer`)

```rust
pub struct SlicerInfo {
    pub id: String,            // "bambu" | "orca" | "prusa" | "custom-<uuid>"
    pub name: String,          // "Bambu Studio"
    pub path: PathBuf,         // Programm bzw. .app / Flatpak-ID
    pub launch: LaunchKind,    // Direct | MacOpenApp | Flatpak
    pub detected: bool,        // automatisch gefunden vs. manuell
}
```

### Erkennung

| Slicer | Windows | macOS | Linux |
|---|---|---|---|
| Bambu Studio | `%ProgramFiles%\Bambu Studio\bambu-studio.exe` | `/Applications/BambuStudio.app` | `which bambu-studio`, Flatpak `com.bambulab.BambuStudio`, AppImage in `~/Applications` |
| OrcaSlicer | `%ProgramFiles%\OrcaSlicer\orca-slicer.exe` | `/Applications/OrcaSlicer.app` | `which orca-slicer`, Flatpak `io.github.softfever.OrcaSlicer` (bzw. `com.orcaslicer.OrcaSlicer`), AppImage |
| PrusaSlicer | `%ProgramFiles%\Prusa3D\PrusaSlicer\prusa-slicer.exe` | `/Applications/PrusaSlicer.app`, `Original Prusa Drivers/PrusaSlicer.app` | `which prusa-slicer`, Flatpak `com.prusa3d.PrusaSlicer`, AppImage |

- Windows zusätzlich: Registry `HKLM`/`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\*` nach `DisplayName` durchsuchen (Crate `winreg`, nur `cfg(windows)`), auch `%LOCALAPPDATA%\Programs`.
- macOS zusätzlich `~/Applications`.
- Flatpak: `flatpak info <id>` prüfen.
- Die Pfade/IDs oben beim Implementieren gegen die aktuellen Installer prüfen und als Liste in einer Konstante pflegen. Erkennung darf nie fehlschlagen – nicht gefundene Slicer werden einfach nicht gelistet.

### Starten

- Windows/Linux direkt: `Command::new(path).arg(file).spawn()` – **nicht** auf Beenden warten.
- macOS: `open -a <App.app> <file>`.
- Flatpak: `flatpak run <id> <file>`.
- Windows: Flag `CREATE_NO_WINDOW` bzw. `DETACHED_PROCESS` setzen, damit kein Konsolenfenster aufgeht.

### Einstellungen

- Liste erkannter Slicer + „Slicer hinzufügen…“ (Dateiauswahl).
- Standard-Slicer je Dateityp (`3mf`, `stl`, `step`).
- In der Detailansicht: Hauptbutton „In <Standard-Slicer> öffnen“ + Dropdown für die anderen.
- Zusätzlich: „Im Explorer/Finder/Dateimanager zeigen“ (`tauri-plugin-opener`, `reveal_item_in_dir`).

---

## 12. Backend-API (Tauri-Commands & Events)

Alle Commands sind `async`, geben `Result<T, AppError>` zurück. `AppError` serialisiert zu `{ code: string, message: string }` (Nachricht auf Deutsch, nutzerfreundlich). DTOs mit `#[serde(rename_all = "camelCase")]`. TypeScript-Typen in `src/api/types.ts` exakt spiegeln (optional später mit `ts-rs` automatisch erzeugen).

### Commands

```
// Einrichtung & Einstellungen
get_settings() -> Settings
set_library_path(path) -> ImportPreview          // zählt Dateien, startet Import noch nicht
start_import(options: ImportOptions) -> ()
update_settings(patch: SettingsPatch) -> Settings

// Bibliothek
list_projects(query: ProjectQuery) -> Page<ProjectSummary>   // Sortierung, Filter, Paging (Cursor)
get_project(id) -> ProjectDetail                             // Dateien, Tags, Notizen, Metadaten
rename_project(id, name) -> ProjectSummary                   // ändert Anzeigename + Ordnername
set_favorite(id, bool) -> ()
set_notes(id, text) -> ()
set_tags(id, tags: Vec<String>) -> ()
list_tags() -> Vec<TagCount>
delete_project(id, mode: "library_only" | "move_to_trash") -> ()   // Papierkorb via crate `trash`
rescan_library() -> ()

// Versionen
list_versions(file_id) -> Vec<VersionInfo>
restore_version(version_id) -> VersionInfo             // erzeugt neue Version (Abschnitt 7.2)
export_version(version_id, target_path) -> ()
open_version_in_slicer(version_id, slicer_id?) -> ()
set_version_label(version_id, label?) -> ()
compare_versions(a, b) -> MetaDiff
history_storage_stats() -> StorageStats
run_gc() -> GcReport
verify_library() -> VerifyReport

// Dateien & Vorschau
read_model_bytes(version_id) -> tauri::ipc::Response   // Binärdaten für three.js (kein JSON-Array!)
get_thumbnail_path(version_id) -> Option<String>
save_rendered_thumbnail(version_id, png: Vec<u8>) -> ()
reveal_in_file_manager(project_id | file_id) -> ()

// Slicer
list_slicers() -> Vec<SlicerInfo>
add_custom_slicer(path, name) -> SlicerInfo
remove_slicer(id) -> ()
open_in_slicer(file_id, slicer_id?) -> ()

// Suche
search(query: SearchQuery) -> Page<ProjectSummary>
```

### Events (Backend → Frontend)

```
library://changed        { projectIds: string[] }        → react-query invalidieren
library://new-version    { projectId, fileName, number } → Toast
library://new-project    { projectId, name }             → Toast
import://progress        { done, total, current }
import://finished        { imported, skipped, errors: [] }
thumbnails://needed      { versionId, kind }
thumbnails://ready       { versionId }
watcher://error          { message }
```

---

## 13. Frontend – UI/UX-Spezifikation

Leitbild: **Apple Fotos**. Ruhig, viel Weißraum, Inhalte (Modelle) stehen im Vordergrund, wenige Bedienelemente.

### 13.1 Layout

```
┌──────────────┬──────────────────────────────────────────────────────┐
│ Seitenleiste │  [🔍 Suche……………]   [Filter-Chips]       [Zoom ─●─]   │
│              ├──────────────────────────────────────────────────────┤
│ Bibliothek   │  Dezember 2026                                       │
│  Alle        │  ┌────┐ ┌────┐ ┌────┐ ┌────┐ ┌────┐                  │
│  Favoriten   │  │ 🧊 │ │ 🧊 │ │ 🧊 │ │ 🧊 │ │ 🧊 │                  │
│  Zuletzt     │  └────┘ └────┘ └────┘ └────┘ └────┘                  │
│  geändert    │  Benchy  Halter  …                                   │
│              │  November 2026                                       │
│ Dateitypen   │  ┌────┐ ┌────┐ …                                     │
│  3MF STL STEP│                                                      │
│              │                                                      │
│ Tags         │                                                      │
│  #ersatzteil │                                                      │
│  #deko       │                                                      │
│              │                                                      │
│ ⚙ Einstellung│                                                      │
└──────────────┴──────────────────────────────────────────────────────┘
```

### 13.2 Bibliotheksraster

- Virtualisiert (`@tanstack/react-virtual`), Gruppierung nach Monat mit **klebenden** Überschriften. Gruppieren nach: Erstellt / Zuletzt geändert (Umschalter).
- Kachel: quadratisch, abgerundete Ecken (12 px), Vorschaubild zentriert auf dezentem Hintergrund. Darunter Name (1 Zeile, abgeschnitten) und Datum klein/grau. Kleine Badges: Dateityp, Versionsanzahl (z. B. `v4`), Favoriten-Herz.
- **Hover (nach 400 ms):** Kachel wechselt zu Live-3D mit langsamer Auto-Rotation. Es darf **höchstens ein** Live-Canvas gleichzeitig existieren (geteilter Renderer), Modell-Cache als LRU (max. ca. 5 Modelle).
- Zoom-Regler und Strg/Cmd + Mausrad: 3–10 Spalten.
- Tastatur: Pfeiltasten navigieren, Enter öffnet Detail, Leertaste = Schnellvorschau (wie macOS Quick Look), Cmd/Strg+F fokussiert Suche, Cmd/Strg+O öffnet im Standard-Slicer.
- Rechtsklick-Kontextmenü: Öffnen in Slicer, Im Dateimanager zeigen, Favorit, Umbenennen, Tags, Löschen.
- Leerer Zustand: freundliche Illustration und Text „Speichere eine Datei aus deinem Slicer in <Ordner> – sie erscheint hier automatisch.“

### 13.3 Detailansicht

Öffnet als Vollflächen-Ansicht mit sanfter Zoom-Animation aus der Kachel (Shared-Element-Gefühl; mit `framer-motion` erlaubt, falls nötig).

```
┌───────────────────────────────────────────────┬────────────────────┐
│ ← Zurück      Benchy                ♡  ⋯       │ [In Bambu Studio ▾]│
│                                               │ [Im Finder zeigen] │
│                                               ├────────────────────┤
│              großes 3D-Modell                 │ Dateien            │
│        (Orbit, Zoom, Doppelklick = Reset)     │  • Benchy.3mf  v4  │
│        Druckplatte als Raster angedeutet      │  • Rumpf.stl   v1  │
│                                               ├────────────────────┤
│  [Ansicht: Vorne | Oben | Iso]  [Drahtgitter] │ Verlauf            │
│                                               │  ● v4 heute 16:20  │
│                                               │  ○ v3 gestern      │
│                                               │  ○ v2 „gut“ 🏷     │
│                                               │  ○ v1 Importiert   │
│                                               ├────────────────────┤
│                                               │ Infos              │
│                                               │  Druckzeit 1h 42m  │
│                                               │  Filament PLA 14 g │
│                                               │  Drucker X1C       │
│                                               │ Tags  Notizen      │
└───────────────────────────────────────────────┴────────────────────┘
```

- **Verlauf (VersionTimeline):** vertikale Zeitleiste wie ein Git-Log. Klick auf eine Version zeigt deren 3D-Modell und Infos (Banner „Du siehst Version 2 – [Wiederherstellen] [Exportieren] [Im Slicer öffnen]“). Wiederhergestellte Versionen zeigen „↺ aus v2“.
- Wiederherstellen mit Bestätigungsdialog: „Version 2 wird als neue Version 5 wiederhergestellt. Die aktuelle Version bleibt im Verlauf erhalten.“
- Zwei Versionen markieren → „Vergleichen“: zwei 3D-Ansichten nebeneinander (synchronisierte Kamera) und Metadaten-Diff.
- Dateien mit Status „fehlt“ deutlich, aber freundlich markieren.

### 13.4 Suche & Filter

- Suchfeld oben, Ergebnisse live (Debounce 150 ms), FTS5 mit Präfixsuche (`benc*`).
- Filter-Chips: Dateityp, Zeitraum (Heute, 7 Tage, 30 Tage, Dieses Jahr, Benutzerdefiniert mit Datumsbereich), Tags, Favoriten, Slicer, Drucker, Filament.
- Einfache Syntax optional: `tag:deko`, `typ:stl`, `nach:2026-01-01`.
- Sortierung: Datum erstellt / geändert, Name, Druckzeit, Anzahl Versionen.

### 13.5 Ersteinrichtung (FirstRunWizard)

1. Willkommen (kurz, mit Illustration)
2. Bibliotheksordner wählen (Vorschlag: `~/Dokumente/3D-Druck`)
3. Gefundene Dateien + Import-Optionen (Abschnitt 9) → Import starten
4. Erkannte Slicer anzeigen, Standard wählen
5. Fertig → Bibliothek

### 13.6 Gestaltung

- Systemschrift (`-apple-system, "Segoe UI", system-ui, …`), dezente Schatten, Hintergrund leicht getönt.
- Hell/Dunkel nach System, manuell umschaltbar.
- Eine Akzentfarbe (z. B. Blau `#0A84FF`), sonst neutral.
- Animationen kurz (150–250 ms), `prefers-reduced-motion` respektieren.
- Fenster mindestens 960×600; Seitenleiste einklappbar.
- macOS: Titlebar-Overlay (`titleBarStyle: "Overlay"`) mit Platz für Ampel-Buttons; Windows/Linux: normale Dekoration.
- Barrierefreiheit: alle Buttons mit `aria-label`, Kontrast WCAG AA, vollständig per Tastatur bedienbar.

### 13.7 3D-Viewer (`three/ModelScene.tsx`)

- Loader: `STLLoader`, `3MFLoader` (three/examples), STEP über Worker → `BufferGeometry`.
- Für 3MF mit mehreren Platten/Objekten: alle Objekte laden, Platten-Auswahl als Tabs, falls mehr als eine Platte.
- Licht: `Environment` (drei) + gerichtetes Licht; Material neutral grau bzw. Farbe aus 3MF, wenn vorhanden.
- Kamera automatisch auf Bounding-Box einpassen (`Bounds` aus drei), Z-up → Y-up korrekt umrechnen (Druckdateien sind Z-up!).
- Druckbett-Raster unter dem Modell (`Grid`), Maße in mm optional anzeigen.
- Große Modelle (>2 Mio. Dreiecke): Ladeindikator, Laden im Worker, kein Hover-Live-3D (nur Thumbnail).
- WebGL-Kontexte sauber freigeben (`dispose()` für Geometrien/Materialien beim Unmount).

---

## 14. Konventionen

### Rust
- Keine `unwrap()`/`expect()` außerhalb von Tests und eindeutig unmöglichen Fällen (dann mit Kommentar).
- Fehler: `thiserror` in Modulen, `AppError` an der Command-Grenze.
- Blockierende Datei-/DB-Arbeit in `tokio::task::spawn_blocking`.
- DB-Zugriff über einen Service mit `Mutex<Connection>` (oder `r2d2_sqlite`-Pool); Transaktionen für alle zusammengesetzten Schreibvorgänge.
- Pfade intern **relativ zur Bibliothek** speichern, nie absolut in der DB.
- Plattformcode mit `#[cfg(target_os = "...")]` in eigenen Dateien.
- Logging mit `tracing`; Log-Datei im App-Log-Verzeichnis, in den Einstellungen „Logs öffnen“.

### TypeScript/React
- `strict: true`, keine `any`.
- Alle `invoke`-Aufrufe nur über `src/api/commands.ts`.
- Serverdaten über react-query, UI-State über zustand – nicht mischen.
- Komponenten klein halten (< ca. 200 Zeilen), Hooks für Logik.
- Alle UI-Texte aus `src/i18n/de.ts`, keine fest verdrahteten Strings in Komponenten.

### Git (für das Projekt selbst)
- Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`).
- Lokal regelmäßig committen (nach jedem sinnvollen Schritt). **Pushen nur auf ausdrückliche Anweisung** – Details in Abschnitt 19.

---

## 15. Tests

| Bereich | Was testen |
|---|---|
| `library::naming` | Sanitizing, reservierte Namen, Konfliktsuffixe, Unicode |
| `vcs` | Commit dedupliziert gleichen Inhalt; keine Version bei identischem Hash; Restore erzeugt neue Version mit `restored_from`; GC löscht nur Blobs mit refcount 0; gelabelte Versionen überleben Retention |
| `watcher` | Fall A–D mit `tempfile`-Verzeichnissen; Stabilitätsprüfung mit langsam wachsender Datei; Suppress verhindert Schleifen |
| `importer` | lose Dateien, Unterordner, verschachtelt, Idempotenz, fehlerhafte Datei bricht Import nicht ab |
| `formats::threemf` | Test-Fixtures je Slicer (Bambu, Orca, Prusa) in `src-tauri/tests/fixtures/`, Thumbnail-Auswahl, Metadaten |
| `slicer` | Erkennung mit gemockten Pfaden (Trait `Fs` für Dateisystemzugriffe) |
| Frontend | Vitest für Stores, Such-Parser, Formatierer (Druckzeit, Datum); Komponententests für VersionTimeline |

Fixtures: kleine echte 3MF-Dateien aus jedem Slicer (unter 500 KB) einchecken – Würfel oder Benchy.

---

## 16. Meilensteine (in dieser Reihenfolge umsetzen)

Jeder Meilenstein ist erst fertig, wenn seine Akzeptanzkriterien erfüllt und die Tests grün sind.

### M1 – Grundgerüst
- Git-Repository einrichten (Abschnitt 19.1), `.gitignore`, Workflow `.github/workflows/main.yml` (Abschnitt 19.4) anlegen.
- `package.json`, `src-tauri/Cargo.toml` und `src-tauri/tauri.conf.json` auf Version `0.1.0` setzen, Produktname „PrintVault“, Identifier `com.hannesfox.printvault`.
- Tauri + React + Tailwind + shadcn läuft auf allen drei Systemen.
- Einstellungen mit `tauri-plugin-store`, Ordnerauswahl per Dialog.
- SQLite + Migrationen, `.printvault`-Struktur wird angelegt.
- ✅ App startet, Ordner wählbar, `library.db` existiert.

### M2 – Versionierungskern (`vcs`)
- Object-Store, Commit, Restore, Export, GC, Integritätsprüfung – rein in Rust, voll getestet, noch ohne UI.
- ✅ Alle `vcs`-Tests aus Abschnitt 15 grün.

### M3 – Import & Organizer
- Erst-Import gemäß Abschnitt 9 inkl. Wizard-Schritt und Fortschritt.
- ✅ Ordner mit gemischten losen Dateien und Unterordnern wird korrekt einsortiert; zweiter Import ändert nichts.

### M4 – Watcher
- Fälle A–D, Stabilitätsprüfung, Suppress, Toasts.
- ✅ Aus Bambu Studio/Orca/Prusa in den Hauptordner speichern → Projektordner entsteht; erneut speichern → neue Version statt Duplikat; Speichern in den Projektordner → neue Version.

### M5 – Bibliotheksraster
- 3MF-Thumbnails eingebettet, virtualisiertes Raster mit Monatsgruppen, Zoom, Platzhalter.
- ✅ 2.000 Projekte scrollen flüssig (60 fps auf Mittelklasse-Hardware).

### M6 – Detailansicht & 3D
- Viewer für 3MF/STL, Dateiliste, Infos, Versionsverlauf mit Wiederherstellen/Exportieren/Vergleichen, Hover-Live-3D.
- ✅ Wiederherstellen von v1 bei HEAD v3 erzeugt v4, Arbeitskopie hat Inhalt von v1, v3 bleibt erreichbar.

### M7 – Slicer-Integration
- Erkennung auf allen Plattformen, Start, Einstellungen, „Im Dateimanager zeigen“.
- ✅ Datei öffnet im gewählten Slicer; Speichern dort erzeugt neue Version (über M4).

### M8 – Suche, Filter, Tags, Favoriten, Notizen
- ✅ Suche nach Teilname, Datumsbereich, Tag und Dateityp liefert korrekte Ergebnisse < 100 ms bei 10.000 Projekten.

### M9 – STEP & gerenderte Thumbnails
- `occt-import-js` im Worker, Offscreen-Renderer, Thumbnail-Warteschlange.
- ✅ STL- und STEP-Projekte haben nach dem Import automatisch Vorschaubilder.

### M10 – Feinschliff & Release
- Dark Mode, Tastaturkürzel, Kontextmenüs, Leerzustände, Fehlermeldungen, Einstellungen zu Speicher/Historie, Logs.
- Icons (`pnpm tauri icon app-icon.png`), Installer für alle Plattformen über den Release-Workflow (Abschnitt 19); optional `tauri-plugin-updater` (nutzt die `latest.json` der GitHub-Releases) und Code-Signing (Windows/macOS-Notarisierung).
- ✅ Saubere Installation und Deinstallation auf Windows 11, macOS (Apple Silicon + Intel), Ubuntu LTS.

---

## 17. Bekannte Stolperfallen

- **Halb geschriebene Dateien:** Immer Stabilitätsprüfung (8.2); Slicer schreiben teils erst in eine Temp-Datei und benennen dann um → Rename-Events wie „neue Datei“ behandeln.
- **Eigene Schreibvorgänge triggern den Watcher** → Suppress-Liste (8.3).
- **Slicer hält die Datei offen/gesperrt (Windows):** Verschieben erneut versuchen mit Backoff (max. 30 s), dann Hinweis anzeigen.
- **Verschieben über Laufwerksgrenzen:** `rename` schlägt fehl → kopieren, Hash prüfen, Original löschen.
- **Netzlaufwerke/Cloud-Ordner (OneDrive, iCloud, Dropbox):** `notify` kann unzuverlässig sein → zusätzlich periodischer Re-Scan alle 5 Minuten (Einstellung) und beim Fokussieren des Fensters. iCloud-Platzhalter (`.icloud`) ignorieren.
- **Linux inotify-Limit:** bei sehr vielen Ordnern `max_user_watches` erreicht → Fehler abfangen, Hinweis anzeigen, auf Polling-Watcher zurückfallen.
- **macOS:** Zugriff auf Dokumente/Desktop braucht Nutzerfreigabe; App nicht sandboxen (sonst Probleme mit Slicer-Start und Ordnerzugriff außerhalb des Containers).
- **Z-up vs. Y-up** in three.js (13.7).
- **Große Binärdaten über IPC:** immer `tauri::ipc::Response` bzw. Asset-Protokoll, nie `Vec<u8>` als JSON zurückgeben.
- **WebGL-Kontext-Limit** (~16 pro Seite): nie einen Canvas pro Kachel.
- **Datumsangaben:** in der DB UTC, Ordnernamen und Anzeige in lokaler Zeit.
- **Bibliotheksordner wechseln:** Watcher stoppen, DB schließen, neue Bibliothek öffnen (vorhandene `.printvault` wird wiederverwendet, sonst Import).

---

## 18. Arbeitsweise für Claude

1. Immer am aktuellen Meilenstein arbeiten; nicht vorgreifen.
2. Vor größeren Änderungen kurz den Plan nennen (Dateien, Schritte).
3. Erst Tests für Kernlogik (`vcs`, `naming`, `watcher`-Fälle), dann Implementierung.
4. Nach jeder Änderung: fmt, clippy, Tests, typecheck ausführen und Ergebnis melden.
5. Plattformspezifisches nur hinter `cfg` und mit Hinweis, auf welchem System es manuell getestet werden muss.
6. Neue Entscheidungen oder Abweichungen von dieser Datei in `docs/DECISIONS.md` dokumentieren und diese CLAUDE.md bei Bedarf aktualisieren.
7. Niemals Nutzerdateien ohne vorherige Sicherung im Object-Store löschen oder überschreiben. Jede destruktive Aktion braucht eine Bestätigung in der UI.
8. **Niemals selbstständig pushen, taggen oder Releases anlegen.** Nur wenn der Nutzer es ausdrücklich sagt – dann exakt nach Abschnitt 19.3 vorgehen.

---

## 19. Git, GitHub & Releases

### 19.1 Repository

- Remote: **https://github.com/hannesfox/prints.git**
- Standard-Branch: `main`
- Einrichtung (in M1, einmalig):

```bash
git init -b main
git remote add origin https://github.com/hannesfox/prints.git
git fetch origin && git status   # falls das Remote schon Commits hat (README/LICENSE): erst `git pull --rebase origin main`
```

- `.gitignore` mindestens mit:

```
node_modules/
dist/
src-tauri/target/
src-tauri/gen/schemas/
*.log
.DS_Store
Thumbs.db
.env
.env.*
.printvault/
```

- `pnpm-lock.yaml` und `src-tauri/Cargo.lock` **werden eingecheckt** (reproduzierbare CI-Builds).
- In `package.json` das Feld `"packageManager": "pnpm@<installierte Version>"` setzen, damit die CI dieselbe pnpm-Version nutzt.
- Einmalig auf GitHub prüfen (Nutzer darauf hinweisen): *Settings → Actions → General → Workflow permissions → „Read and write permissions“*, sonst kann der Workflow kein Release anlegen.

### 19.2 Push-Regel (verbindlich)

- Claude committet lokal, **pusht aber nie von sich aus**.
- Gepusht wird nur, wenn der Nutzer es ausdrücklich verlangt, z. B. „push“, „hochladen“, „veröffentlichen“, „release machen“.
- Kein `git push --force` auf `main`, niemals.
- Jeder Push auf `main` löst den Workflow aus und erzeugt – sofern die Version neu ist – **automatisch ein Release** (19.4). Deshalb gehört zu jedem Push eine Versionserhöhung.

### 19.3 Ablauf, wenn der Nutzer „push“ / „release“ sagt

1. Arbeitsbaum prüfen (`git status`); offene Änderungen committen.
2. Alle Prüfungen lokal ausführen: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `pnpm typecheck`, `pnpm vitest run`. Bei Fehlern **nicht** pushen, sondern Fehler melden.
3. Den Nutzer fragen, welche Versionserhöhung gewünscht ist, falls er es nicht gesagt hat – mit Vorschlag nach SemVer:
   - **Patch** (`0.3.1 → 0.3.2`): nur Fehlerbehebungen
   - **Minor** (`0.3.1 → 0.4.0`): neue Funktionen / abgeschlossener Meilenstein
   - **Major** (`0.x → 1.0.0`): erste stabile Version bzw. inkompatible Änderungen (z. B. DB-Format ohne Migration)
4. Version an **allen drei Stellen identisch** setzen: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` (danach `cargo check`, damit `Cargo.lock` aktualisiert wird).
5. `CHANGELOG.md` ergänzen (Abschnitt `## [x.y.z] – JJJJ-MM-TT` mit Hinzugefügt / Geändert / Behoben, auf Deutsch, aus den Commits seit dem letzten Tag zusammengefasst).
   Zusätzlich für Releases mit sichtbaren Neuerungen einen Eintrag oben in `src/whatsnew/releaseNotes.ts` anlegen (3–7 kurze Punkte aus Nutzersicht, in **allen** Sprachen aus `src/i18n/index.ts`; der Test prüft das). Diese Übersicht zeigt die App nach dem Update einmalig an. Reine Fehlerbehebungs-Releases dürfen ohne Eintrag bleiben.
6. Commit: `chore(release): vX.Y.Z`
7. `git push origin main` – **keinen** Tag selbst anlegen; den Tag `vX.Y.Z` erstellt der Workflow beim Release.
8. Dem Nutzer melden: gepushte Version und Link `https://github.com/hannesfox/prints/actions`. Falls `gh` verfügbar ist, mit `gh run watch` den Lauf verfolgen und das Ergebnis berichten.

Möchte der Nutzer **ohne Release** pushen (z. B. „push, aber kein Release“): Version **nicht** erhöhen. Der Workflow erkennt, dass es den Tag zur aktuellen Version schon gibt, führt nur die Prüfungen aus und baut nichts.

### 19.4 Workflow `.github/workflows/main.yml`

Ablauf:
1. **check** – fmt, clippy, Rust-Tests, TypeScript-Prüfung, Vitest (Ubuntu).
   **check-desktop** – clippy und Rust-Tests zusätzlich auf Windows und macOS. Ohne beide grünen Jobs kein Release.
2. **version** – liest die Version aus `tauri.conf.json` und prüft, ob der Tag `v<Version>` schon existiert.
3. **release** – nur wenn die Version neu ist: baut parallel für Windows (x64), macOS (Apple Silicon + Intel) und Linux (x64) und veröffentlicht ein GitHub-Release `vX.Y.Z` mit allen Installern.

Auch manuell startbar (`workflow_dispatch`).

Die Webseite (`docs/index.html`, https://hannesfox.github.io/prints/) veröffentlicht ein eigener Workflow, `.github/workflows/pages.yml`. Pushes, die nur `docs/` ändern, lösen den App-Build nicht aus.

```yaml
name: Build & Release

on:
  push:
    branches: [main]
    # Reine Webseiten-/Doku-Änderungen bauen keine App (siehe pages.yml)
    paths-ignore:
      - 'docs/**'
      - .github/workflows/pages.yml
  workflow_dispatch:

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: false

jobs:
  check:
    name: Prüfungen
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v7

      - name: Linux-Abhängigkeiten
        run: |
          sudo apt-get update
          sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf

      - uses: pnpm/action-setup@v6
      - uses: actions/setup-node@v7
        with:
          node-version: lts/*
          cache: pnpm

      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: swatinem/rust-cache@v2
        with:
          workspaces: './src-tauri -> target'

      - run: pnpm install --frozen-lockfile
      - run: pnpm typecheck
      - run: pnpm vitest run
      - run: pnpm build   # erzeugt dist/, das Tauri beim Rust-Build erwartet
      - run: cargo fmt --manifest-path src-tauri/Cargo.toml --check
      - run: cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
      - run: cargo test --manifest-path src-tauri/Cargo.toml

  version:
    name: Version prüfen
    needs: check
    runs-on: ubuntu-latest
    outputs:
      version: ${{ steps.v.outputs.version }}
      is_new: ${{ steps.v.outputs.is_new }}
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - id: v
        run: |
          VERSION=$(jq -r .version src-tauri/tauri.conf.json)
          echo "version=$VERSION" >> "$GITHUB_OUTPUT"
          if git ls-remote --exit-code --tags origin "refs/tags/v$VERSION" >/dev/null; then
            echo "is_new=false" >> "$GITHUB_OUTPUT"
            echo "::notice::Version v$VERSION existiert bereits – kein neues Release."
          else
            echo "is_new=true" >> "$GITHUB_OUTPUT"
          fi

  release:
    name: Release ${{ matrix.name }}
    needs: version
    if: needs.version.outputs.is_new == 'true'
    permissions:
      contents: write
    strategy:
      fail-fast: false
      matrix:
        include:
          - name: Windows
            platform: windows-latest
            args: ''
          - name: macOS (Apple Silicon)
            platform: macos-latest
            args: '--target aarch64-apple-darwin'
            rust_targets: aarch64-apple-darwin
          - name: macOS (Intel)
            platform: macos-latest
            args: '--target x86_64-apple-darwin'
            rust_targets: x86_64-apple-darwin
          - name: Linux
            platform: ubuntu-22.04
            args: ''
    runs-on: ${{ matrix.platform }}
    steps:
      - uses: actions/checkout@v7

      - name: Linux-Abhängigkeiten
        if: matrix.platform == 'ubuntu-22.04'
        run: |
          sudo apt-get update
          sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf

      - uses: pnpm/action-setup@v6
      - uses: actions/setup-node@v7
        with:
          node-version: lts/*
          cache: pnpm

      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.rust_targets }}
      - uses: swatinem/rust-cache@v2
        with:
          workspaces: './src-tauri -> target'

      - run: pnpm install --frozen-lockfile

      - uses: tauri-apps/tauri-action@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          # Später für Code-Signing / Updater ergänzen:
          # TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          # TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
          # APPLE_CERTIFICATE, APPLE_CERTIFICATE_PASSWORD, APPLE_SIGNING_IDENTITY, APPLE_ID, APPLE_PASSWORD, APPLE_TEAM_ID
        with:
          tagName: v__VERSION__
          releaseName: 'PrintVault v__VERSION__'
          releaseBody: |
            Änderungen: siehe [CHANGELOG.md](https://github.com/hannesfox/prints/blob/main/CHANGELOG.md).

            **Downloads**
            - Windows: `.msi` oder `-setup.exe`
            - macOS Apple Silicon (M1–M4): `aarch64.dmg` · Intel-Mac: `x64.dmg`
            - Linux: `.AppImage`, `.deb` (Ubuntu/Debian) oder `.rpm` (Fedora)
          releaseDraft: false
          prerelease: false
          args: ${{ matrix.args }}
```

Hinweise zum Workflow:
- Die vier Release-Jobs laden alle in **dasselbe** Release hoch (tauri-action legt es beim ersten Job an und ergänzt es bei den weiteren).
- Die Action-Versionen (`@v7`, `@v6`, `@v1`, `@v2`) beim Anlegen gegen die aktuellen Releases der jeweiligen Actions prüfen.
- Schlägt nur eine Plattform fehl, bleibt das Release mit den übrigen Dateien bestehen. Fehler beheben, Patch-Version erhöhen, erneut pushen.
- Scripts in `package.json` müssen existieren: `typecheck` (`tsc --noEmit`), `build` (`tsc && vite build`).

### 19.5 Unsignierte Builds (bis Code-Signing eingerichtet ist)

Im README für Nutzer dokumentieren:
- **macOS:** Beim ersten Öffnen Rechtsklick → „Öffnen“, oder im Terminal `xattr -cr /Applications/PrintVault.app`.
- **Windows:** SmartScreen-Warnung → „Weitere Informationen“ → „Trotzdem ausführen“.
- **Linux:** AppImage ausführbar machen (`chmod +x PrintVault_*.AppImage`).
