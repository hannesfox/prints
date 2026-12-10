# Versionsmodell

Grundlage: CLAUDE.md, Abschnitt 7. Implementierung in `src-tauri/src/vcs/`.

## Bausteine

| Modul | Aufgabe |
|---|---|
| `object_store.rs` | Inhaltsadressierter Blob-Speicher `.printvault/objects/<xx>/<rest>` (blake3, hex) |
| `commit.rs` | `add_file` (Datei + v1), `commit_working_copy` (neue Version, wenn sich der Inhalt geändert hat), `insert_version` |
| `restore.rs` | `restore_version`, `export_version`, `preview_copy` |
| `history.rs` | Verlauf lesen, Labels, Metadaten-Vergleich |
| `gc.rs` | Aufbewahrungsregel, GC, Speicherstatistik |
| `verify.rs` | Integritätsprüfung |

`LibraryService` (in `library/mod.rs`) ist die Fassade dafür. Alle schreibenden Vorgänge (Commit, Restore, GC) laufen nacheinander über eine gemeinsame Sperre (`vcs_lock`).

## Blobs schreiben

1. Quelle streamend nach `tmp/blob-<uuid>` kopieren und dabei hashen. Maßgeblich ist der Hash des **tatsächlich kopierten** Inhalts; ändert sich die Datei währenddessen, zählt der kopierte Stand.
2. `fsync`, Datei schreibgeschützt setzen, nach `objects/<xx>/<rest>` umbenennen, danach den Ordner per `fsync` sichern (Unix).
3. Gibt es den Blob schon, wird die tmp-Datei verworfen (Deduplizierung).

## Commit (`commit_working_copy`)

1. HEAD lesen, Arbeitskopie hashen. Gleicher Hash → **keine** neue Version (`Unchanged`).
2. Blob ablegen. Das passiert ohne DB-Sperre, weil große Dateien dauern.
3. Eine Transaktion: `blobs` upsert (`refcount + 1`), `versions` einfügen (`number = max + 1`, `parent_id = HEAD`), `files.head_version_id` setzen, `projects.updated_at` aktualisieren.
4. Ist der Commit über den Service gelaufen, gilt danach die Aufbewahrungsregel.

Bricht ein Commit nach Schritt 2 ab, bleibt eine Blob-Datei ohne DB-Eintrag übrig. GC entfernt sie nach frühestens einer Stunde.

## Wiederherstellen (`restore_version`)

Beispiel: HEAD = v5, wiederhergestellt wird v2.

1. **Sicherung:** Weicht die Arbeitskopie vom HEAD ab (ungesicherte Änderungen), wird sie zuerst als v6 gesichert („Automatisch gesichert vor dem Wiederherstellen“, `source='manual'`).
2. Der Inhalt von v2 wird in eine versteckte Nachbardatei der Arbeitskopie kopiert (`.<Name>.pv-<uuid>`) und dabei gegen den Hash geprüft. Fehlt der Blob oder ist er beschädigt, endet der Vorgang mit `BlobUnavailable`; Datenbank und Arbeitskopie bleiben unverändert.
3. Transaktion: neue Version v6 bzw. v7 mit dem Blob von v2, `source='restore'`, `restored_from = v2`, Nachricht „Wiederhergestellt aus Version 2“. Hat HEAD schon denselben Inhalt, entsteht keine neue Version.
4. Die Nachbardatei wird per Umbenennen an die Stelle der Arbeitskopie gesetzt (atomar).

Der Verlauf bleibt dabei linear, und alle Versionen bleiben erreichbar.

## Exportieren / Vorschau

- `export_version`: schreibt den Blob an das Ziel, ebenfalls über eine Nachbardatei mit Hash-Prüfung und anschließendem Umbenennen. Die Kopie ist beschreibbar, nicht schreibgeschützt.
- `preview_copy`: legt die Kopie unter `.printvault/tmp/preview/<Name>_v<n>.<ext>` ab, zum Öffnen im Slicer. Änderungen daran werden nicht versioniert; beim nächsten Start wird `tmp/` geleert.

## Aufbewahrung & GC

- Einstellung `maxVersionsPerFile` (0 = unbegrenzt). Gelöscht werden die ältesten Versionen über N; **Versionen mit Label und HEAD bleiben immer erhalten**.
- Beim Löschen einer Version:
  - Kinder werden an deren Parent gehängt, der Verlauf bleibt linear.
  - Verweise in `restored_from` werden auf `NULL` gesetzt; die Nachricht „Wiederhergestellt aus Version n“ bleibt.
  - Der Blob-Refcount sinkt um 1.
  - `meta` und `thumbnails` werden per Cascade gelöscht.
- `run_gc`:
  1. Blobs mit `refcount ≤ 0` löschen. Sicherheitsnetz: Verweisen doch noch Versionen auf den Blob, wird der Refcount korrigiert statt gelöscht.
  2. Blob-Dateien ohne DB-Eintrag löschen, wenn sie älter als 1 h sind.
  3. Vorschaubilder gelöschter Versionen entfernen.

## Integritätsprüfung (`verify_library`)

Verändert nichts und meldet:

- fehlende bzw. beschädigte Blobs (alle neu gehasht),
- Arbeitskopien, die vom HEAD abweichen: Nach Bestätigung in der UI werden sie per `commit_working_copy(source='manual')` als neue Version übernommen,
- fehlende Arbeitskopien: In der UI „Letzte Version wiederherstellen“ = `restore_version(HEAD)` anbieten.
