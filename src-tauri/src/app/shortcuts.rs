//! The two global shortcuts: one opens search, the other opens it to paste.

use super::spotlight::{self, SpotlightMode};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use tauri_plugin_global_shortcut::{Builder, GlobalShortcutExt, Shortcut, ShortcutState};

/// The registered search shortcut, such as "ctrl+super+space".
static SEARCH_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
/// The registered paste shortcut, such as "ctrl+shift+space".
static PASTE_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
/// The id of the registered paste shortcut, or 0 when none could be registered.
static PASTE_SHORTCUT_ID: AtomicU32 = AtomicU32::new(0);

/// Keys of the search shortcut, such as ["Ctrl", "Win", "Space"].
pub fn search_keys() -> Option<Vec<String>> {
    keys_of(&SEARCH_SHORTCUT)
}

/// Keys of the paste shortcut, such as ["Ctrl", "Shift", "Space"].
pub fn paste_keys() -> Option<Vec<String>> {
    keys_of(&PASTE_SHORTCUT)
}

fn keys_of(shortcut: &Mutex<Option<String>>) -> Option<Vec<String>> {
    let shortcut = shortcut.lock().ok()?.clone()?;
    Some(
        shortcut
            .split('+')
            .map(|key| match key {
                "ctrl" => "Ctrl".to_string(),
                "super" => "Win".to_string(),
                "shift" => "Shift".to_string(),
                "alt" => "Alt".to_string(),
                "space" => "Space".to_string(),
                other => other.to_uppercase(),
            })
            .collect(),
    )
}

pub fn register(app: &tauri::AppHandle) -> tauri::Result<()> {
    // Build plugin without pre-registering shortcuts (avoids hard panic
    // when a hotkey is already taken by Windows / another app).
    app.plugin(
        Builder::new()
            .with_handler(|app, shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let paste = shortcut.id() == PASTE_SHORTCUT_ID.load(Ordering::SeqCst);
                    spotlight::toggle(
                        app,
                        if paste {
                            SpotlightMode::Paste
                        } else {
                            SpotlightMode::Search
                        },
                    );
                }
            })
            .build(),
    )?;

    // Prefer Wispr-like Ctrl+Win+Space; fall back if already registered.
    let search = register_first(app, "Spotlight", &["ctrl+super+space", "alt+space"]);
    if search.is_none() {
        eprintln!(
            "No global Spotlight shortcut could be registered. Use the Spotlight button in Hunch."
        );
    }
    remember(&SEARCH_SHORTCUT, search);

    // The paste shortcut: press it while typing in any app, find
    // something, and Enter pastes it there.
    let paste = register_first(app, "Paste", &["ctrl+shift+space", "ctrl+alt+space"]);
    if let Some((_, id)) = paste {
        PASTE_SHORTCUT_ID.store(id, Ordering::SeqCst);
    }
    remember(&PASTE_SHORTCUT, paste);
    Ok(())
}

/// Register the first of `candidates` that no other app has taken.
fn register_first(
    app: &tauri::AppHandle,
    name: &str,
    candidates: &[&'static str],
) -> Option<(&'static str, u32)> {
    for &candidate in candidates {
        let Ok(shortcut) = candidate.parse::<Shortcut>() else {
            continue;
        };
        match app.global_shortcut().register(shortcut) {
            Ok(()) => {
                println!("{name} shortcut registered: {candidate}");
                return Some((candidate, shortcut.id()));
            }
            Err(err) => eprintln!("{name} shortcut skipped ({candidate}): {err}"),
        }
    }
    None
}

fn remember(slot: &Mutex<Option<String>>, registered: Option<(&'static str, u32)>) {
    if let (Ok(mut slot), Some((shortcut, _))) = (slot.lock(), registered) {
        *slot = Some(shortcut.to_string());
    }
}
