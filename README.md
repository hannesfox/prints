# PrintVault

3D-Druck-Bibliothek für `.3mf`, `.stl` und `.step` – automatisch sortiert, mit vollständigem Versionsverlauf. Desktop-App für Windows, macOS und Linux (Tauri 2 + React).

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
