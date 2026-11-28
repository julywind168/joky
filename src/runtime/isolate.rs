//! Failure categories and local execution boundary shared by both engines.
use crate::{Error, ErrorCode};
use std::cell::Cell;
thread_local! { static DEPTH: Cell<usize> = const { Cell::new(0) }; }

pub(crate) struct Guard;
impl Guard {
    pub(crate) fn enter() -> Self {
        DEPTH.with(|depth| depth.set(depth.get() + 1));
        Self
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        DEPTH.with(|depth| depth.set(depth.get() - 1));
    }
}
pub(crate) fn active() -> bool {
    DEPTH.with(|depth| depth.get() != 0)
}

// Stable language categories, independent of the Rust enum's discriminants.
// Cancellation and ABI violations must never become recoverable business values.
pub(crate) fn code(error: &Error) -> Option<u64> {
    Some(match error.code() {
        ErrorCode::Cancelled | ErrorCode::AbiError => return None,
        ErrorCode::RuntimeError | ErrorCode::Panic => 1,
        ErrorCode::ResourceLimit => 2,
        ErrorCode::HostError => 3,
        ErrorCode::IoError => 4,
        ErrorCode::InvalidState => 5,
        ErrorCode::InvalidArgument => 6,
        _ => 8,
    })
}

/// Preserve the first recoverable error, but never let it hide an ABI violation
/// or cancellation reported by a later cleanup in the same isolated subtree.
pub(crate) fn retain_failure(failure: &mut Option<Error>, error: Error) {
    if replaces_failure(failure.as_ref().map(Error::code), error.code()) {
        *failure = Some(error);
    }
}

// Shared with the native channel so an emergency error can be compared by
// category without materializing a heap-backed Error during cleanup.
pub(crate) fn replaces_failure(previous: Option<ErrorCode>, next: ErrorCode) -> bool {
    let fatal = |code| matches!(code, ErrorCode::Cancelled | ErrorCode::AbiError);
    previous.is_none()
        || previous == Some(ErrorCode::Cancelled) && next != ErrorCode::Cancelled
        || fatal(next) && previous.is_some_and(|old| !fatal(old))
}

/// Best-effort reporting must never replace a caught failure (including a full
/// task budget or a closed stderr). A status-only CPS host has no Error to print.
pub(crate) fn report<'a>(
    label: &str,
    error: Option<&Error>,
    location: impl FnOnce(crate::Span) -> Option<(&'a str, usize)>,
) {
    use std::fmt::Write;
    let message = error.map_or("host failure", Error::message);
    let span = error.and_then(Error::span);
    // Embedded VM errors carry their own source identities across reloads.
    let position = span.and_then(|span| {
        error?
            .sources()
            .get(span.source_id())
            .map(|file| (file.name(), span.line_column(file.text()).0))
            .or_else(|| location(span))
    });
    let mut out = String::new();
    let size = label
        .len()
        .saturating_add(message.len())
        .saturating_add(position.map_or(0, |(file, _)| file.len()))
        .saturating_add(128);
    if out.try_reserve(size).is_err() {
        return;
    }
    let _ = write!(out, "{label}: {message}");
    if let Some(span) = span {
        if let Some((file, line)) = position {
            let _ = write!(out, " at {file}:{line}");
        } else {
            let _ = write!(out, " at source {}", span.source_id().raw());
        }
        let _ = write!(out, " (bytes {}..{})", span.start(), span.end());
    }
    out.push('\n');
    let _ = crate::stdlib::try_stderr(&out);
}

/// Self-contained, relocatable source IDs, display names and line starts.
/// Native diagnostics work after the source files are moved or removed.
pub(crate) fn location_table<'a>(files: impl Iterator<Item = &'a crate::SourceFile>) -> Vec<u8> {
    let mut table = Vec::new();
    for file in files {
        let text = file.text().as_bytes();
        let breaks: Vec<_> = (0..text.len())
            .filter(|&i| crate::core::span::is_line_break(text, i))
            .collect();
        for n in [
            file.id().raw(),
            file.name().len() as u64,
            breaks.len() as u64,
        ] {
            table.extend_from_slice(&n.to_le_bytes());
        }
        table.extend_from_slice(file.name().as_bytes());
        for i in breaks {
            table.extend_from_slice(&(i as u64).to_le_bytes());
        }
    }
    table
}

pub(crate) fn native_location(mut table: &[u8], span: crate::Span) -> Option<(&str, usize)> {
    fn word(bytes: &[u8]) -> u64 {
        u64::from_le_bytes(bytes.try_into().expect("u64 location word"))
    }
    while !table.is_empty() {
        let (header, tail) = table.split_at(24);
        let (name, tail) = tail.split_at(word(&header[8..16]) as usize);
        let (breaks, tail) = tail.split_at(word(&header[16..24]) as usize * 8);
        if word(&header[..8]) == span.source_id().raw() {
            let n = breaks
                .as_chunks::<8>()
                .0
                .partition_point(|v| word(v) < span.start() as u64);
            return Some((std::str::from_utf8(name).ok()?, n + 1));
        }
        table = tail;
    }
    None
}
