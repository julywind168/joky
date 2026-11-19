//! CLI-only startup policy. Embedding APIs never consult the environment.
use super::cli_argument_error;
use joky::{runtime::parallel::ExecutionMode, Error};
use std::ffi::OsStr;

/// A bare Parallel option defers CPU detection until the program starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StartupMode {
    Local,
    Parallel { workers: Option<usize> },
}

impl StartupMode {
    pub(super) fn execution_mode(self) -> ExecutionMode {
        match self {
            Self::Local => ExecutionMode::Local,
            Self::Parallel { workers } => ExecutionMode::Parallel {
                workers: workers.unwrap_or_else(|| {
                    joky::runtime::parallel::standalone::available_task_workers() as usize
                }),
            },
        }
    }
}

pub(super) fn parse(value: &OsStr, source: &str) -> Result<usize, Error> {
    value
        .to_str()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| (1..=256).contains(n))
        .ok_or_else(|| cli_argument_error(format!("{source} requires a worker count in 1..=256")))
}

pub(super) fn resolve(
    parallel: bool,
    explicit: Option<usize>,
    environment: Option<&OsStr>,
) -> Result<StartupMode, Error> {
    if !parallel {
        if environment.is_some() {
            return Err(cli_argument_error(
                "JOKY_TASK_WORKERS requires Parallel execution; use --parallel",
            ));
        }
        return Ok(StartupMode::Local);
    }
    let workers = match explicit {
        Some(n) => Some(n),
        None => environment
            .map(|v| parse(v, "JOKY_TASK_WORKERS"))
            .transpose()?,
    };
    Ok(StartupMode::Parallel { workers })
}
