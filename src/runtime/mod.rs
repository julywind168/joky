//! Single-threaded continuation runtime.
pub(crate) mod abi;
pub(crate) mod bindings;
pub mod borrowed_host;
pub mod cps;
pub mod dns;
pub mod driver;
pub mod error;
pub mod executor;
pub(crate) mod float_env;
pub(crate) mod isolate;
pub mod parallel;
pub(crate) mod password;
pub(crate) mod postgres;
pub mod reactor;
pub mod scheduler;
pub mod shutdown;
pub mod suspension;
pub(crate) mod task_scope;
pub(crate) mod tls;

pub(crate) mod owned_text;
pub mod string;
pub mod text_ffi;

pub(crate) mod arena;
pub(crate) mod buffer;
pub(crate) mod explicit_arena;

pub(crate) mod cleanup;
pub(crate) mod place;

pub mod byte_request;
pub mod resource;
pub(crate) mod tcp;
pub(crate) mod trig;

pub(crate) mod domain;
pub(crate) mod domain_packet;

pub mod fs;

pub(crate) mod value_storage;

pub mod process;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(crate) mod native_stack;
