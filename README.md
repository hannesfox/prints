<p align="center">
  <img src="app-icon.png" width="96" alt="PrintVault-Icon">
</p>

<h1 align="center">PrintVault</h1>

<p align="center">
  Deine 3D-Druckdateien – ordentlich sortiert, mit Vorschau und vollständigem Versionsverlauf.<br>
  Für <code>.3mf</code>, <code>.stl</code> und <code>.step</code> · Windows, macOS und Linux
</p>

![Bibliothek mit Beispielteilen](docs/images/bibliothek.png)

## Was PrintVault macht

PrintVault ist eine Bibliothek für 3D-Modelle, so ähnlich wie die Fotos-App, nur für Druckdateien.

- **Speichern und vergessen:** Speichere aus dem Slicer einfach in deinen Bibliotheksordner. PrintVault legt automatisch einen Projektordner `Name_JJJJ-MM-TT` an.
- **Nichts geht verloren:** Jedes erneute Speichern wird eine neue Version. Ältere Versionen lassen sich ansehen, vergleichen, exportieren und wiederherstellen, ganz ohne Git.
- **Alles auf einen Blick:** Raster nach Monaten, Vorschaubilder (aus der 3MF oder automatisch gerendert) und Live-3D beim Darüberfahren.
- **Direkt in den Slicer:** Bambu Studio, OrcaSlicer und PrusaSlicer werden erkannt, eigene Programme lassen sich hinzufügen.
- **Schnell gefunden:** Suche und Filter nach Name, Datum, Dateityp, Tags, Favoriten, Drucker oder Filament.
- **Hell und dunkel**, komplett per Tastatur bedienbar.

![Detailansicht mit 3D-Vorschau](docs/images/detail.png)

## Installation

Die fertigen Installer gibt es unter [Releases](https://github.com/hannesfox/prints/releases):

| System | Datei |
|---|---|
| Windows | `.msi` oder `-setup.exe` |
| macOS (Apple Silicon / Intel) | `aarch64.dmg` / `x64.dmg` |
| Linux | `.AppImage`, `.deb` oder `.rpm` |

Die Builds sind noch nicht signiert:

- **macOS:** Beim ersten Start Rechtsklick → „Öffnen“, oder `xattr -cr /Applications/PrintVault.app`.
- **Windows:** SmartScreen → „Weitere Informationen“ → „Trotzdem ausführen“.
- **Linux:** `chmod +x PrintVault_*.AppImage`.

## Tastenkürzel

| Taste | Aktion |
|---|---|
| Pfeiltasten | Projekt auswählen |
| Enter / Esc | Detailansicht öffnen / schließen |
| Leertaste | Schnellvorschau |
| ⌘/Strg + O | Im Standard-Slicer öffnen |
| ⌘/Strg + F | Suche |
| ⌘/Strg + Mausrad | Größe der Vorschaubilder |

## Wo liegen meine Daten?

Alles bleibt in deinem Bibliotheksordner: Die Projektordner enthalten immer die aktuelle Datei, Verlauf, Datenbank und Vorschaubilder liegen im versteckten Ordner `.printvault`. Wer den Ordner kopiert, nimmt den ganzen Verlauf mit.

## Entwicklung

Gebaut mit [Tauri 2](https://tauri.app) (Rust) und React + three.js. Voraussetzungen: Rust, Node.js LTS und pnpm.

```bash
pnpm install
pnpm tauri dev
```

Tests: `cargo test --manifest-path src-tauri/Cargo.toml` und `pnpm vitest run`. Architekturentscheidungen stehen in [docs/DECISIONS.md](docs/DECISIONS.md), Änderungen im [CHANGELOG](CHANGELOG.md).

## Lizenz

Apache-2.0, siehe [LICENSE](LICENSE). Für die STEP-Vorschau wird [occt-import-js](https://github.com/kovacsv/occt-import-js) (LGPL-2.1, enthält Open CASCADE Technology) als separates WebAssembly-Modul mitgeliefert.

Die Teile auf den Screenshots sind generierte Beispielmodelle.
