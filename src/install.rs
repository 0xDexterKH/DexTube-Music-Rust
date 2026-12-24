//! Platform install-kind helpers and clean self-relaunch (used for settings like proxy/renderer).
//! Automatic updates have been removed.

use std::path::{Path, PathBuf};
use std::process::Command;

/// `--after=<pid>`: wait for that process to exit first (see [`wait_for_predecessor`]).
const AFTER_FLAG: &str = "--after=";

/// The version compiled into this build.
pub fn build_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Whether this copy was installed by an installer or runs from a macOS app bundle.
pub fn installed() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    if cfg!(target_os = "macos") {
        return bundle_of(&exe).is_some() && portable_dir().is_none();
    }
    let marker = if cfg!(windows) { "unins000.exe" } else { "install.txt" };
    exe.parent().is_some_and(|d| d.join(marker).exists())
}

/// Whether this copy runs from an AppImage on Linux.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn appimage() -> bool {
    static APPIMAGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *APPIMAGE.get_or_init(|| {
        cfg!(target_os = "linux")
            && std::env::current_exe()
                .ok()
                .and_then(|e| Some(e.parent()?.join("appimage.txt").exists()))
                .unwrap_or(false)
    })
}

/// Whether this copy runs as a Flatpak on Linux.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn flatpak() -> bool {
    static FLATPAK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FLATPAK.get_or_init(|| cfg!(target_os = "linux") && Path::new("/.flatpak-info").is_file())
}

/// The `.app` bundle a binary is in (`X.app/Contents/MacOS/...`).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn bundle_of(exe: &Path) -> Option<&Path> {
    exe.ancestors().nth(3).filter(|a| a.extension().is_some_and(|x| x == "app"))
}

/// The portable build's folder if `portable.txt` sits beside the executable.
pub fn portable_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if let Some(app) = bundle_of(&exe) {
        if app.to_string_lossy().contains("/AppTranslocation/") {
            return None;
        }
        if !app.join("Contents/Resources/portable.txt").exists() {
            return None;
        }
        return app.parent().map(Path::to_path_buf);
    }
    let dir = exe.parent()?.to_path_buf();
    dir.join("portable.txt").exists().then_some(dir)
}

/// A relaunch (`--after=<pid>`) waits for the copy that started it to exit.
pub fn wait_for_predecessor() {
    let pid = std::env::args_os()
        .skip(1)
        .find_map(|a| a.to_str()?.strip_prefix(AFTER_FLAG)?.parse::<u32>().ok());
    if let Some(pid) = pid {
        wait_for_exit(pid);
    }
}

/// Start `exe` once this process has exited.
pub fn start_after_exit(exe: &Path) -> bool {
    start_after_exit_with_args(exe, &[])
}

/// Start `exe` again with extra arguments after this process exits.
pub fn start_after_exit_with_args(exe: &Path, args: &[&str]) -> bool {
    let after = format!("{AFTER_FLAG}{}", std::process::id());
    #[cfg(target_os = "macos")]
    if let Some(app) = bundle_of(exe) {
        return Command::new("open").arg("-n").arg(app).arg("--args").arg(&after).args(args).spawn().is_ok();
    }
    Command::new(exe).arg(after).args(args).spawn().is_ok()
}

#[cfg(windows)]
fn wait_for_exit(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    // SAFETY: valid handle opened, waited on, and closed here.
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(h, INFINITE);
            let _ = CloseHandle(h);
        }
    }
}

#[cfg(not(windows))]
fn wait_for_exit(pid: u32) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while std::time::Instant::now() < deadline {
        // SAFETY: signal 0 only checks whether the process exists.
        if unsafe { libc::kill(pid as i32, 0) } != 0 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
