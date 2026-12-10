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
