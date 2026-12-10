//! Windows: `.printvault` zusätzlich mit dem Attribut „versteckt“ versehen.
//! Manuell unter Windows testen.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn set_hidden(path: &Path) {
    let result = Command::new("attrib")
        .arg("+h")
        .arg(path)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if let Err(e) = result {
        tracing::warn!(path = %path.display(), error = %e, "Ordner konnte nicht versteckt werden");
    }
}
