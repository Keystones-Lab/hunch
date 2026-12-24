//! Puts a search result into the app the user was typing in, like a text
//! expander: Spotlight remembers that window when it opens, and on Enter the
//! result goes on the clipboard, that window comes back to the front and gets
//! Ctrl+V. What was on the clipboard before is put back afterwards, if it was text.
//!
//! A passage pastes as text. A whole file pastes as a file, the same as Copy
//! in File Explorer, so chat apps and email attach it.

use std::sync::Mutex;

/// What Spotlight pastes.
#[derive(serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Text, such as a passage of a document.
    Text,
    /// A file, attached where the app accepts files.
    File,
}

/// The window that was in front when Spotlight opened, and its app's name.
#[derive(Clone)]
struct Target {
    window: isize,
    app: String,
}

static TARGET: Mutex<Option<Target>> = Mutex::new(None);

/// Remember the window in front, unless it is one of Hunch's own. Call it just
/// before Spotlight shows. Returns that app's name, for "Enter to paste into …".
pub fn remember_target() -> Option<String> {
    let target = foreground_target();
    let app = target.as_ref().map(|t| t.app.clone());
    if let Ok(mut slot) = TARGET.lock() {
        *slot = target;
    }
    app
}

/// The name of the app remembered by [`remember_target`], if any.
pub fn target_app() -> Option<String> {
    TARGET.lock().ok()?.as_ref().map(|t| t.app.clone())
}

#[cfg(windows)]
fn foreground_target() -> Option<Target> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let window = unsafe { GetForegroundWindow() };
    if window.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    let app = active_win_pos_rs::get_active_window()
        .ok()
        .filter(|w| w.process_id == u64::from(pid))
        .map(|w| w.app_name)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "the app you were in".to_string());
    Some(Target {
        window: window.0 as isize,
        app,
    })
}

#[cfg(not(windows))]
fn foreground_target() -> Option<Target> {
    None
}

/// Where the user is typing in the remembered app, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    /// True for the caret or the text box itself; false for the whole window.
    pub precise: bool,
}

/// Where the user is typing in the app remembered by [`remember_target`]: the
/// text caret, else the focused text box, else the app's window.
pub fn typing_spot() -> Option<Spot> {
    let window = TARGET.lock().ok()?.as_ref()?.window;
    imp::typing_spot(window)
}

/// Whether the result was pasted into the remembered app, or only copied.
#[derive(serde::Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Pasted,
    Copied,
}

/// Put `content` (text, or a file's path for [`Kind::File`]) on the clipboard and
/// paste it into the remembered window. `hide` puts Spotlight away; it is called
/// after the other window is brought back, so Windows lets that happen. Without a
/// window to go back to, the content is only copied.
pub fn paste(kind: Kind, content: &str, hide: impl FnOnce()) -> Result<Outcome, String> {
    let target = TARGET.lock().ok().and_then(|mut slot| slot.take());
    imp::paste(kind, content, target.map(|t| t.window), hide)
}

#[cfg(windows)]
mod imp {
    use super::{Kind, Outcome};
    use std::time::{Duration, Instant};
    use windows::core::w;
    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable,
        OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    const CF_UNICODETEXT: u32 = 13;
    const CF_HDROP: u32 = 15;

    pub fn typing_spot(window: isize) -> Option<super::Spot> {
        use windows::Win32::Foundation::{POINT, RECT};
        use windows::Win32::Graphics::Gdi::ClientToScreen;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetGUIThreadInfo, GetWindowRect, GetWindowThreadProcessId, GUITHREADINFO,
        };
        let window = HWND(window as *mut core::ffi::c_void);
        if !unsafe { IsWindow(Some(window)).as_bool() } {
            return None;
        }
        let mut pid = 0u32;
        let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };

        // 1. The text caret, which classic Windows apps (Notepad, Office) report.
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetGUIThreadInfo(thread, &mut info) }.is_ok()
            && !info.hwndCaret.0.is_null()
            && info.rcCaret.bottom > info.rcCaret.top
        {
            let mut a = POINT {
                x: info.rcCaret.left,
                y: info.rcCaret.top,
            };
            let mut b = POINT {
                x: info.rcCaret.right,
                y: info.rcCaret.bottom,
            };
            unsafe {
                let _ = ClientToScreen(info.hwndCaret, &mut a);
                let _ = ClientToScreen(info.hwndCaret, &mut b);
            }
            return Some(super::Spot {
                left: a.x,
                top: a.y,
                right: b.x.max(a.x + 1),
                bottom: b.y,
                precise: true,
            });
        }

        let mut frame = RECT::default();
        unsafe { GetWindowRect(window, &mut frame) }.ok()?;

        // 2. The focused text box, through UI Automation: browsers and Electron
        // apps such as Claude, ChatGPT and Codex draw their own caret. It runs on
        // its own thread with a deadline, so an app that does not answer cannot
        // hold up the search bar.
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(focused_element(pid));
        });
        if let Ok(Some(r)) = receive.recv_timeout(Duration::from_millis(350)) {
            let frame_height = (frame.bottom - frame.top).max(1);
            // A focused element most of the window tall is the page, not a text box.
            if r.right > r.left && r.bottom > r.top && (r.bottom - r.top) * 10 < frame_height * 6 {
                return Some(super::Spot {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                    precise: true,
                });
            }
        }

        // 3. The app's window.
        Some(super::Spot {
            left: frame.left,
            top: frame.top,
            right: frame.right,
            bottom: frame.bottom,
            precise: false,
        })
    }

    /// The screen rectangle of the focused element, if it belongs to process `pid`.
    fn focused_element(pid: u32) -> Option<windows::Win32::Foundation::RECT> {
        use windows::core::Interface;
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_MULTITHREADED,
        };
        use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, IUIAutomation2};
        unsafe {
            let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let rect = (|| {
                let automation: IUIAutomation =
                    CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
                if let Ok(newer) = automation.cast::<IUIAutomation2>() {
                    let _ = newer.SetConnectionTimeout(300);
                    let _ = newer.SetTransactionTimeout(300);
                }
                let element = automation.GetFocusedElement().ok()?;
                if element.CurrentProcessId().ok()? as u32 != pid {
                    return None;
                }
                element.CurrentBoundingRectangle().ok()
            })();
            if initialized {
                CoUninitialize();
            }
            rect
        }
    }

    pub fn paste(
        kind: Kind,
        content: &str,
        window: Option<isize>,
        hide: impl FnOnce(),
    ) -> Result<Outcome, String> {
        let window = window
            .map(|w| HWND(w as *mut core::ffi::c_void))
            .filter(|&w| unsafe { IsWindow(Some(w)).as_bool() });
        let previous = read_text();
        write(kind, content)?;
        let Some(window) = window else {
            hide();
            return Ok(Outcome::Copied);
        };
        // Bring the app back while Hunch is still in front: Windows only lets
        // the app in front hand the focus to another.
        unsafe {
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let _ = SetForegroundWindow(window);
        }
        hide();
        // The rest waits on the user's fingers and the other app, so it runs on
        // its own thread and Spotlight closes at once.
        std::thread::spawn(move || {
            // Shift+Enter is still held: Ctrl+Shift+V means "paste as plain text"
            // in many apps, so wait for the keys to be let go.
            wait_for_modifiers_released(Duration::from_millis(1500));
            std::thread::sleep(Duration::from_millis(60));
            press_ctrl_v();
            // Give the app time to read the clipboard before putting it back.
            std::thread::sleep(Duration::from_millis(900));
            if let Some(text) = previous {
                let _ = write(Kind::Text, &text);
            }
        });
        Ok(Outcome::Pasted)
    }

    fn wait_for_modifiers_released(limit: Duration) {
        let start = Instant::now();
        let held = || {
            [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
                .iter()
                .any(|k| unsafe { GetAsyncKeyState(i32::from(k.0)) } < 0)
        };
        while held() && start.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn press_ctrl_v() {
        let inputs = [
            key(VK_CONTROL, false),
            key(VK_V, false),
            key(VK_V, true),
            key(VK_CONTROL, true),
        ];
        unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    }

    /// Opens the clipboard, retrying briefly: another app may be reading it.
    struct Clipboard;
    impl Clipboard {
        fn open() -> Result<Self, String> {
            for _ in 0..20 {
                if unsafe { OpenClipboard(None) }.is_ok() {
                    return Ok(Clipboard);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err("The clipboard is in use by another app. Try again.".into())
        }
    }
    impl Drop for Clipboard {
        fn drop(&mut self) {
            let _ = unsafe { CloseClipboard() };
        }
    }

    /// The clipboard's text, if it holds text.
    fn read_text() -> Option<String> {
        let _open = Clipboard::open().ok()?;
        unsafe {
            IsClipboardFormatAvailable(CF_UNICODETEXT).ok()?;
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let memory = HGLOBAL(handle.0);
            let data = GlobalLock(memory) as *const u16;
            if data.is_null() {
                return None;
            }
            let max = GlobalSize(memory) / 2;
            let len = (0..max).take_while(|&i| *data.add(i) != 0).count();
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(data, len));
            let _ = GlobalUnlock(memory);
            Some(text)
        }
    }

    /// Copy `bytes` into memory the clipboard can own.
    fn global(bytes: &[u8]) -> Result<HANDLE, String> {
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(|e| e.to_string())?;
            let data = GlobalLock(memory) as *mut u8;
            if data.is_null() {
                return Err("Could not use the clipboard".into());
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
            let _ = GlobalUnlock(memory);
            Ok(HANDLE(memory.0))
        }
    }

    fn utf16z(text: &str) -> Vec<u8> {
        text.encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect()
    }

    fn write(kind: Kind, content: &str) -> Result<(), String> {
        let _open = Clipboard::open()?;
        unsafe {
            EmptyClipboard().map_err(|e| e.to_string())?;
            match kind {
                Kind::Text => {
                    SetClipboardData(CF_UNICODETEXT, Some(global(&utf16z(content))?))
                        .map_err(|e| e.to_string())?;
                }
                Kind::File => {
                    // DROPFILES: where the list starts (20 bytes in), a drop
                    // point, and "wide" set, then the paths, each ending in a
                    // zero, and one more zero to end the list.
                    let mut bytes = Vec::new();
                    bytes.extend(20u32.to_le_bytes());
                    bytes.extend([0u8; 12]);
                    bytes.extend(1u32.to_le_bytes());
                    bytes.extend(utf16z(content));
                    bytes.extend([0u8, 0]);
                    SetClipboardData(CF_HDROP, Some(global(&bytes)?)).map_err(|e| e.to_string())?;
                    // Copy, not move, for apps that paste files into folders.
                    let effect = RegisterClipboardFormatW(w!("Preferred DropEffect"));
                    if effect != 0 {
                        let _ = SetClipboardData(effect, Some(global(&1u32.to_le_bytes())?));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Kind, Outcome};
    pub fn typing_spot(_window: isize) -> Option<super::Spot> {
        None
    }
    pub fn paste(
        _kind: Kind,
        _content: &str,
        _window: Option<isize>,
        _hide: impl FnOnce(),
    ) -> Result<Outcome, String> {
        Err("Pasting into other apps works on Windows only".into())
    }
}
