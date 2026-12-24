//! Opening a file in the app Windows uses for it.

/// Open a file; for PDFs try to jump near the page when the OS viewer supports it.
pub fn open_document(path: &str, page_number: Option<i64>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Some(page) = page_number {
            let target = format!("{path}#page={page}");
            let _ = Command::new("cmd")
                .creation_flags(CREATE_NO_WINDOW)
                .args(["/C", "start", "", &target])
                .status();
            return Ok(());
        }
        Command::new("cmd")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/C", "start", "", path])
            .status()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, page_number);
        Err("open_document: unsupported OS".into())
    }
}
