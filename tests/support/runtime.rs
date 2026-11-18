//! Locate the Cargo-built static runtime shared by native test subprocesses.
use std::path::{Path, PathBuf};

pub fn runtime_archive() -> PathBuf {
    static ARCHIVE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ARCHIVE
        .get_or_init(|| {
            let executable = std::env::current_exe().unwrap();
            let configured = std::env::var_os("JOKY_RUNTIME");
            select_archive(
                executable.parent().unwrap(),
                configured.as_deref().map(Path::new),
            )
            .unwrap_or_else(|error| panic!("{error}"))
        })
        .clone()
}

pub(crate) fn select_archive(deps: &Path, configured: Option<&Path>) -> std::io::Result<PathBuf> {
    if let Some(path) = configured {
        if path.is_file() && path.extension().is_some_and(|ext| ext == "a") {
            // Some tests launch the CLI with a different working directory.
            return path.canonicalize();
        }
        return Err(std::io::Error::other(format!(
            "JOKY_RUNTIME must name a static runtime archive: {}",
            path.display()
        )));
    }

    let hint = "Run scripts/cargo-with-runtime.py test (or bench) with the same arguments, or set JOKY_RUNTIME to the matching archive.";
    let mut archive = None;
    for entry in std::fs::read_dir(deps)? {
        let path = entry?.path();
        let filename = path.file_name().unwrap().as_encoded_bytes();
        if !filename.starts_with(b"libjoky-") || !filename.ends_with(b".a") || !path.is_file() {
            continue;
        }
        if archive.replace(path).is_some() {
            return Err(std::io::Error::other(format!(
                "Multiple Joky runtime archives in {}. {hint}",
                deps.display()
            )));
        }
    }
    archive.ok_or_else(|| {
        std::io::Error::other(format!(
            "No Joky runtime archive in {}. {hint}",
            deps.display()
        ))
    })
}
