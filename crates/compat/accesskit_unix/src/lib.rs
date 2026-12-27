//! Re-export the zbus 6 NexAccess adapter under GPUI's existing crate name.

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub use nexaccess_unix::Adapter;
