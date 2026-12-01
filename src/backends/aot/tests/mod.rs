use super::*;
use crate::parser::test_support::{with_suspends, Suspends};
use crate::{FunctionSignature, Type};
use std::process::Command;

#[cfg(unix)]
#[path = "../../../../tests/support/native.rs"]
mod native;
#[cfg(unix)]
#[path = "../../../../tests/support/runtime.rs"]
mod runtime;
#[path = "../../../../tests/support/scratch.rs"]
mod scratch;

#[cfg(unix)]
use native::{c_compiler, link, link_runtime};
pub(crate) use scratch::ScratchDir;

mod aggregates;
mod arena;
mod arrays;
mod borrowed_dyn;
mod closures;
mod compilation;
mod control_flow;
#[cfg(unix)]
mod fixed_array_ffi;
#[cfg(unix)]
mod fixed_array_model;
mod floats;
#[cfg(unix)]
mod for_indexed;
mod function_values;
#[cfg(unix)]
mod generic_borrows;
mod generics;
mod instances;
mod integers;
mod interop;
mod local_slices;
mod local_suspension;
mod members;
mod narrow;
mod ownership;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod stack_admission;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod stack_boundary;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod stack_cps;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod stack_probe;
mod string_collections;
mod strings;
mod support;
mod suspension;

#[cfg(unix)]
mod task_parallel_probe;

use support::check_arena_cps_fixture;
pub(crate) use support::{assert_sync_int32, assert_sync_results};

mod text_ffi;

#[cfg(unix)]
mod lists;

#[cfg(unix)]
mod collections;

mod explicit_arena;
#[cfg(unix)]
mod sets;

#[cfg(unix)]
mod task_parallel_storage;
#[cfg(unix)]
pub(crate) use task_parallel_storage::linked_task_entries;

mod suspending_dyn;

mod codecs;
mod durations;
mod random;
mod time_points;

mod add_operators;

mod suspending_arena;

mod uuid;

mod crypto;
