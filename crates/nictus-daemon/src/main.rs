//! Daemon that runs the Nictus core and handles IPC.

// Release builds use the GUI subsystem so Windows doesn't open a console window.
// `main` attaches to the parent's console instead, so terminal output still works.
//
// Setting `consoleAllocationPolicy` to `detached` in the manifest would avoid this
// workaround, but it requires Windows 11 24H2.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::panic;

mod platform;
mod util;

fn main() -> anyhow::Result<!> {
    #[cfg(windows)]
    platform::win::console::attach_parent_console();

    // Dropping this flushes the remaining lines and stops the background writer.
    let _guard = util::logging::init()?;

    // The default hook only prints to stderr, which is lost without a console, so log panics too.
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        tracing::error!("{info}");
        default_hook(info);
    }));

    todo!()
}
