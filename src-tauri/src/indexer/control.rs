//! Pausing indexing, keeping two runs apart, and staying out of the user's way.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Set from the tray or Settings: indexing waits between files until cleared.
pub static PAUSED: AtomicBool = AtomicBool::new(false);

/// Held while a full index or a batch of watcher changes runs, so the two never
/// write the same files at once.
pub static RUN_LOCK: Mutex<()> = Mutex::new(());

/// Wait while indexing is paused, calling `on_pause` once if it was.
pub fn wait_if_paused(mut on_pause: impl FnMut()) {
    if !PAUSED.load(Ordering::SeqCst) {
        return;
    }
    on_pause();
    while PAUSED.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

/// Run the calling thread at background priority: Windows then gives its CPU
/// time and disk reads to everything else first, so indexing never makes the PC
/// feel slow. Call it at the start of a thread that only does background work.
pub fn lower_thread_priority() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
        };
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
    }
}
