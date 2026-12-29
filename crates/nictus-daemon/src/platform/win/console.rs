use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    SetStdHandle,
};

/// Prints to the console we were started from, if there is one.
///
/// Redirected output, such as `nictus-daemon.exe > out.txt`, stays redirected.
pub fn attach_parent_console() {
    // `AttachConsole` can replace redirected handles with the console's, so save them first.
    // `GetStdHandle` returns an error if there is no handle to save.
    // SAFETY: `GetStdHandle` has no memory safety preconditions.
    let (stdout, stderr) = unsafe {
        (
            GetStdHandle(STD_OUTPUT_HANDLE),
            GetStdHandle(STD_ERROR_HANDLE),
        )
    };

    // This fails if the parent has no console, or in debug builds, which already have one.
    // Both are fine, since we also log to a file.
    // SAFETY: `AttachConsole` has no memory safety preconditions.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.is_ok() {
        println!(
            "\nNictus is attached to this terminal. Close the window to stop it. Ctrl+C does not work in PowerShell."
        );
    }

    // Restore the handles that were set before `AttachConsole`.
    if let Ok(stdout) = stdout {
        // SAFETY: `GetStdHandle` returned this handle and we never close it, so it's still valid.
        let _ = unsafe { SetStdHandle(STD_OUTPUT_HANDLE, stdout) };
    };
    if let Ok(stderr) = stderr {
        // SAFETY: `GetStdHandle` returned this handle and we never close it, so it's still valid.
        let _ = unsafe { SetStdHandle(STD_ERROR_HANDLE, stderr) };
    };
}
