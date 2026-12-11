# PrintVault

3D-Druck-Bibliothek für `.3mf`, `.stl` und `.step` – automatisch sortiert, mit vollständigem Versionsverlauf. Desktop-App für Windows, macOS und Linux (Tauri 2 + React).

## Funktionen

- **Bibliotheksordner** mit automatischem Einsortieren: Aus dem Slicer gespeicherte Dateien landen in einem Projektordner `Name_JJJJ-MM-TT`; erneutes Speichern ergibt eine neue Version statt eines Duplikats.
- **Versionsverlauf wie bei Git**, ohne Git: jede Änderung als neue Version. Wiederherstellen erzeugt eine neue Version, nichts geht verloren. Labels, Export, Vergleich zweier Versionen.
- **Raster wie in Apple Fotos**, nach Monaten gruppiert, mit Vorschaubildern (aus der 3MF oder für STL/STEP selbst gerendert) und Live-3D beim Darüberfahren.
- **Detailansicht** mit 3D-Viewer (3MF, STL, STEP), Dateien, Verlauf, Druckinfos, Tags und Notizen.
- **In Slicer öffnen**: Bambu Studio, OrcaSlicer und PrusaSlicer werden erkannt; eigene Programme lassen sich hinzufügen.
- **Suche & Filter** nach Name, Datum, Dateityp, Tags, Favoriten, Drucker, Filament, Slicer.

### Tastenkürzel

| Taste | Aktion |
|---|---|
| Pfeiltasten, Pos1, Ende | Projekt im Raster auswählen |
| Enter | Detailansicht öffnen |
| Leertaste | Schnellvorschau |
| ⌘/Strg + O | Im Standard-Slicer öffnen |
| ⌘/Strg + F | Suche |
| Entf bzw. ⌘ + ⌫ | Projekt löschen (mit Rückfrage) |
| ⌘/Strg + Mausrad | Größe der Vorschaubilder |
| Esc | Detailansicht schließen |

### Wo liegen die Daten?

Alles, was zur Bibliothek gehört (Datenbank, Versionen, Vorschaubilder), liegt im versteckten Ordner `.printvault` innerhalb des Bibliotheksordners. Wer den Ordner kopiert, nimmt den Verlauf mit. App-Einstellungen (gewählter Ordner, Slicer, Erscheinungsbild) liegen im Konfigurationsordner der App. Logs lassen sich unter *Einstellungen → Allgemein → Logs öffnen* einsehen.

## Entwicklung

Voraussetzungen: Rust (rustup), Node.js LTS, pnpm (`corepack enable pnpm`). Unter Linux zusätzlich die [Tauri-Voraussetzungen](https://tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm tauri dev
```

Prüfungen:

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm typecheck
pnpm vitest run
```

## Installation unsignierter Builds

Bis Code-Signing eingerichtet ist:

- **macOS:** Beim ersten Öffnen Rechtsklick → „Öffnen“, oder im Terminal `xattr -cr /Applications/PrintVault.app`.
- **Windows:** SmartScreen-Warnung → „Weitere Informationen“ → „Trotzdem ausführen“.
- **Linux:** AppImage ausführbar machen (`chmod +x PrintVault_*.AppImage`).

## Lizenz

Apache-2.0, siehe [LICENSE](LICENSE).

Für die STEP-Vorschau wird [occt-import-js](https://github.com/kovacsv/occt-import-js) (LGPL-2.1, enthält Open CASCADE Technology) als separates WebAssembly-Modul mitgeliefert.
