fn main() {
    // `cfg(windows)` wäre hier das bauende System, nicht das Ziel.
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    let msvc =
        target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc";
    let mut attributes = tauri_build::Attributes::new();
    if msvc {
        // tauri-build bettet das Manifest nur in die App ein. Ohne Common Controls 6
        // starten die Testprogramme unter Windows nicht (STATUS_ENTRYPOINT_NOT_FOUND).
        // Deshalb bettet der Linker dasselbe Manifest in App und Tests ein.
        attributes = attributes
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
        let manifest =
            std::path::Path::new(&target("CARGO_MANIFEST_DIR")).join("windows-app-manifest.xml");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
    tauri_build::try_build(attributes).expect("tauri-build fehlgeschlagen");
}
