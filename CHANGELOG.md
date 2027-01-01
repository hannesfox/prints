# Changelog

Alle nennenswerten Änderungen an Prints. Format angelehnt an [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), Versionen nach [SemVer](https://semver.org/lang/de/).

## [0.6.0] – 2027-01-01

### Hinzugefügt
- **Ukrainisch** als 13. Sprache, in der App, im Tray-Menü und auf der Webseite.
- **Mehrere Bibliotheken** (z. B. privat und Firma): oben in der Seitenleiste umschalten, in den Einstellungen benennen oder aus der Liste nehmen. Jede hat eigenen Ordner, Verlauf, Tags und Alben.
- **Automatische Sicherung:** in den Einstellungen zwischen „Manuell“ und „Automatisch“ wählen, mit Ordner, Häufigkeit und Anzahl.
- **Zuletzt gelöscht:** Gelöschte oder entfernte Projekte lassen sich 30 Tage lang samt Verlauf wiederherstellen.
- **Titelbild** je Projekt wählen: eine bestimmte Datei, ein eigenes Foto, die aktuelle 3D-Ansicht oder automatisch.
- **G-Code** (`.gcode`, `.gco`, `.bgcode`) mit Druckzeit, Gewicht, Filament, Drucker, Vorschaubild und 3D-Ansicht der Druckbahnen (Binär-G-Code ohne 3D-Ansicht).
- **OBJ** mit Vorschaubild, 3D-Ansicht und Maßen.
- **Druckzeit und Gewicht** stehen groß in der Detailansicht, die Druckzeit auch unter jedem Projekt im Raster; nach beidem lässt sich sortieren. Hat der Slicer in der 3MF kein Gewicht gespeichert (bei PrusaSlicer immer so), schätzt Prints es aus Form, Wänden, Füllung und Filamentdichte und zeigt es mit „≈“. Dazu eine **Statistik** nach Monat, Material und Drucker.

### Geändert
- Die Datenbank bekommt beim ersten Öffnen Schema 8. Danach lässt sich die Bibliothek mit älteren Versionen von Prints nicht mehr öffnen.

### Behoben
- Prints läuft nicht mehr doppelt: Ein zweiter Start holt das offene Fenster nach vorne.
- Nach dem Zurückkommen aus der Detailansicht bleibt kein blauer Rahmen mehr um ein mit der Maus geöffnetes Projekt.
- Landet eine neue Datei wegen gleichen Namens im falschen Projekt, legt „Als eigenes Projekt ablegen“ sie getrennt ab (im Hinweis oder im Menü der neuesten Version).

## [0.5.1] – 2026-12-25

Ohne eigene Installer, die Änderungen kommen mit dem nächsten Release.

### Hinzugefügt
- Webseite zu Prints (`docs/index.html`).

### Behoben
- Stürzt ein Teil der Oberfläche ab (etwa die 3D-Ansicht bei einer defekten Datei), bleibt der Rest von Prints bedienbar. Statt eines leeren Fensters erscheint ein Hinweis mit „Erneut versuchen“ und „Logs öffnen“.

## [0.5.0] – 2026-12-16

### Hinzugefügt
- **Drag & Drop:** Dateien oder ganze Ordner aufs Fenster ziehen legt Projekte an (die Originale bleiben, wo sie sind). In der Detailansicht landen sie im geöffneten Projekt, gleicher Name wird zur neuen Version.
- **Intelligente Alben:** Suche und Filter als Album in der Seitenleiste sichern, umbenennen, aktualisieren, löschen.
- **Duplikate:** eigene Ansicht mit Dateien identischen Inhalts.
- **Menüleisten-/Tray-Symbol** mit „Zuletzt hinzugefügt“. Fenster schließen lässt Prints im Hintergrund weiterlaufen (abschaltbar unter *Einstellungen → Allgemein*).
- **Sicherung:** ganze Bibliothek samt Verlauf als ZIP in einen frei wählbaren Ordner (*Einstellungen → Bibliothek*).
- **12 Sprachen:** Deutsch, Englisch, Bosnisch, Tschechisch, Spanisch, Französisch, Italienisch, Ungarisch, Polnisch, Portugiesisch, Chinesisch, Japanisch – wählbar unter *Einstellungen → Allgemein*.
- **Was ist neu:** Nach einem Update zeigt Prints einmal eine kurze Übersicht der Neuerungen.

### Geändert
- Bibliotheken bekommen eine neue Datenbanktabelle (intelligente Alben). Prints 0.4.0 und älter kann eine damit geöffnete Bibliothek nicht mehr öffnen.

### Sicherheit
- Grenzen für sehr große oder manipulierte 3MF-Dateien, Prüfung gespeicherter Pfade beim Öffnen der Bibliothek, Content-Security-Policy für die Oberfläche.

## [0.4.0] – 2026-12-13

### Geändert
- Neues App-Icon.
- Release-Downloads tragen das System im Namen (`…_Windows_…`, `…_macOS_…`, `…_Linux_…`); die `.sig`-Dateien werden nicht mehr mit hochgeladen.
- Sortiermenü ohne Klammerzusätze, dadurch übersichtlicher.

## [0.3.0] – 2026-12-12

### Hinzugefügt
- **Updates aus der App:** Prints sucht beim Start nach einer neuen Version und installiert sie auf Wunsch samt Neustart. Von Hand unter *Einstellungen → Allgemein → Updates*. Unter Linux nur mit dem AppImage.
- Hinweis: Von 0.2.0 und älter muss einmal von Hand auf 0.3.0 aktualisiert werden, danach geht es aus der App.

## [0.2.0] – 2026-12-12

### Geändert
- Die App heißt jetzt **Prints** (Programmname, Fenstertitel, Texte). Einstellungen und bestehende Bibliotheken bleiben erhalten.
- macOS: eine gemeinsame Universal-DMG für Apple Silicon und Intel, ad-hoc signiert.

### Behoben
- Bambu Studio und OrcaSlicer (macOS): Eine Datei öffnet jetzt in einem eigenen Fenster, statt dem gerade offenen Projekt hinzugefügt zu werden.
- PrusaSlicer 3.0 (macOS): Dateien mit Umlauten im Ordner- oder Dateinamen werden wieder geladen; nicht übergebbare Sonderzeichen ergeben eine verständliche Meldung statt eines leeren Fensters. Beim Kaltstart wird länger gewartet, bis PrusaSlicer bereit ist.

## [0.1.0] – 2026-12-11

### Hinzugefügt
- Bibliotheksordner mit Ersteinrichtung, Import bestehender Dateien (lose Dateien und Unterordner) und Fortschrittsanzeige.
- Git-artiger Versionsverlauf: inhaltsadressierter Speicher, nicht-destruktives Wiederherstellen, Labels, Export, Aufbewahrungsregel, Aufräumen und Integritätsprüfung.
- Dateiüberwachung: neue Dateien werden einsortiert, erneutes Speichern ergibt neue Versionen, umbenannte und fehlende Dateien werden erkannt.
- Bibliotheksraster mit Monatsgruppen, Zoom, eingebetteten 3MF-Vorschaubildern und Live-3D beim Darüberfahren.
- Detailansicht mit 3D-Viewer, Dateiliste, Verlauf, Versionsvergleich, Druckinfos, Tags und Notizen.
- Slicer-Integration für Bambu Studio, OrcaSlicer und PrusaSlicer (Windows, macOS, Linux) sowie eigene Slicer; „Im Finder/Explorer zeigen“.
- Suche (Volltext mit Präfixsuche, Suchsyntax wie `tag:` und `typ:`), Filter, Sortierung, Favoriten.
- STEP-Vorschau (OpenCascade als WebAssembly im Hintergrund) und automatisch gerenderte Vorschaubilder für STL und STEP.
- Kontextmenü im Raster: Öffnen, Schnellvorschau, im Slicer öffnen, im Dateimanager zeigen, Favorit, Umbenennen, Tags, Löschen.
- Projekte umbenennen (Ordner wird mit umbenannt) und löschen (Papierkorb oder nur aus der Bibliothek entfernen; ignorierte Ordner können wieder aufgenommen werden).
- Tastaturbedienung im Raster (Pfeiltasten, Enter, Leertaste für die Schnellvorschau, ⌘/Strg+O, Entf).
- Einstellungen für Speicher und Verlauf (Statistik, maximale Versionen pro Datei, Aufräumen, Bibliothek prüfen mit Übernahme geänderter Arbeitskopien), regelmäßiges Neueinlesen und „Logs öffnen“.
- App-Icon.

### Behoben
- PrusaSlicer (macOS) lädt die Datei jetzt zuverlässig: Übergabe per `--single-instance` an das laufende Fenster.
- Große 3MF-Dateien lassen die Oberfläche nicht mehr einfrieren: Die Geometrie wird im Hintergrund vom Backend gelesen.
- Scharfe Kanten von 3MF-Modellen werden nicht mehr verwaschen dargestellt; STEP-Modelle werden feiner aufgelöst.
- Drahtgitter-Ansicht schaltet sofort um.

### Geändert
- Helles Erscheinungsbild ist weniger grell.
