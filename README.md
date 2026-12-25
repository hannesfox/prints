<p align="center">
  <img src="app-icon.png" width="96" alt="Prints-Icon">
</p>

<h1 align="center">Prints</h1>

<p align="center">
  Deine 3D-Druckdateien – ordentlich sortiert, mit Vorschau und vollständigem Versionsverlauf.<br>
  Für <code>.3mf</code>, <code>.stl</code> und <code>.step</code> · Windows, macOS und Linux
</p>

![Bibliothek mit Beispielteilen](docs/images/bibliothek.png)

## Was Prints macht

Prints ist eine Bibliothek für deine 3D-Druckdateien.

- **Speichern und vergessen:** Speichere aus dem Slicer einfach in deinen Bibliotheksordner. Prints legt automatisch einen Projektordner `Name_JJJJ-MM-TT` an.
- **Nichts geht verloren:** Jedes erneute Speichern wird eine neue Version. Ältere Versionen lassen sich ansehen, vergleichen, exportieren und wiederherstellen, ganz ohne Git.
- **Alles auf einen Blick:** Raster nach Monaten, Vorschaubilder (aus der 3MF oder automatisch gerendert) und Live-3D beim Darüberfahren.
- **Direkt in den Slicer:** Bambu Studio, OrcaSlicer und PrusaSlicer werden erkannt, eigene Programme lassen sich hinzufügen.
- **Schnell gefunden:** Suche und Filter nach Name, Datum, Dateityp, Tags, Favoriten, Drucker oder Filament. Häufige Suchen lassen sich als **intelligente Alben** sichern.
- **Einfach hineinziehen:** Dateien oder ganze Ordner aufs Fenster ziehen – Prints legt Projekte an (die Originale bleiben, wo sie sind). In der Detailansicht landen sie im geöffneten Projekt.
- **Aufgeräumt:** Die Ansicht „Duplikate“ zeigt Dateien mit identischem Inhalt.
- **Gesichert:** Die ganze Bibliothek samt Verlauf mit einem Klick als ZIP sichern (Einstellungen → Bibliothek). Wiederherstellen: ZIP entpacken und den Ordner als Bibliothek wählen.
- **Läuft im Hintergrund:** Mit Symbol in der Menüleiste bzw. Taskleiste und „Zuletzt hinzugefügt“; Speichern aus dem Slicer wird auch bei geschlossenem Fenster versioniert.
- **13 Sprachen** (Deutsch, Englisch, Bosnisch, Tschechisch, Spanisch, Französisch, Italienisch, Ungarisch, Polnisch, Portugiesisch, Ukrainisch, Chinesisch, Japanisch), hell und dunkel, komplett per Tastatur bedienbar.
- **Was ist neu:** Nach einem Update zeigt Prints einmal kurz, was sich verbessert hat.

![Detailansicht mit 3D-Vorschau](docs/images/detail.png)

## Installation

Die fertigen Installer gibt es unter [Releases](https://github.com/hannesfox/prints/releases):

Jede Datei trägt das System im Namen:

| System | Datei | Hinweis |
|---|---|---|
| Windows | `Prints_<Version>_Windows_x64-setup.exe` | empfohlen; alternativ `…_Windows_x64.msi` |
| macOS (Apple Silicon & Intel) | `Prints_<Version>_macOS_universal.dmg` | |
| Linux | `Prints_<Version>_Linux_amd64.AppImage` | empfohlen, aktualisiert sich selbst; alternativ `.deb` (Ubuntu/Debian) oder `.rpm` (Fedora) |

`latest.json` und `…_macOS_universal.app.tar.gz` braucht die Update-Funktion, zum Installieren werden sie nicht benötigt.

Die Builds sind noch nicht signiert:

- **macOS:** Beim ersten Start Rechtsklick → „Öffnen“, oder `xattr -cr /Applications/Prints.app`.
- **Windows:** SmartScreen → „Weitere Informationen“ → „Trotzdem ausführen“.
- **Linux:** `chmod +x Prints_*.AppImage`.

### Updates

Prints sucht beim Start nach einer neuen Version und bietet sie zur Installation an; danach startet die App neu. Von Hand: *Einstellungen → Allgemein → Nach Updates suchen*. Unter Linux geht das nur mit dem AppImage; `.deb`/`.rpm` werden wie gewohnt über eine neue Paketdatei aktualisiert. Versionen vor 0.3.0 haben noch keine Update-Funktion und müssen einmal von Hand ersetzt werden.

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
