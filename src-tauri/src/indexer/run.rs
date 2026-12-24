//! The two ways files get indexed: a full run over every chosen folder, and
//! syncing one changed path for the folder watcher.

use super::control::{wait_if_paused, RUN_LOCK};
use super::documents::{remove_missing, remove_under, stored_hash};
use super::files::{list_text_files, path_to_document, read_order, wanted_file};
use super::passages::{index_document_content, lexical_fingerprint};
use crate::embeddings;
use crate::settings::{self, Filter, Settings};
use rusqlite::Connection;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// The outcome of a full run.
#[derive(Debug, Serialize, Clone)]
pub struct IndexReport {
    /// Set when EmbeddingGemma could not load and files were indexed for keywords only.
    pub notice: Option<String>,
    pub failed: usize,
    pub first_error: Option<String>,
    pub indexed: usize,
    pub skipped: usize,
    pub scanned: usize,
    pub roots: Vec<String>,
}

/// Where a full run is, reported as it goes.
#[derive(Debug, Serialize, Clone)]
pub struct IndexProgress {
    /// "scanning" (listing folders), "loading_model" or "indexing".
    pub phase: &'static str,
    pub indexed: usize,
    pub skipped: usize,
    pub scanned: usize,
    /// Files found by the folder scan; 0 while still scanning.
    pub total: usize,
    pub current_path: String,
}

/// Index every chosen folder: list the files, forget missing ones, then read
/// what is new or changed.
pub fn index_machine_with_progress<F>(
    conn: &Connection,
    mut on_progress: F,
) -> Result<IndexReport, String>
where
    F: FnMut(IndexProgress),
{
    let _running = RUN_LOCK.lock().map_err(|e| e.to_string())?;
    let settings = settings::load(conn);
    let filter = Filter::new(&settings);
    let roots: Vec<PathBuf> = settings.roots.iter().map(PathBuf::from).collect();
    if roots.is_empty() {
        return Err("Choose at least one folder for Hunch to read in Settings.".into());
    }
    let mut failed = 0;
    let mut first_error = None;
    // None until the first changed file needs it; then whether the model loaded.
    let mut semantic: Option<bool> = None;
    let mut notice = None;
    let mut indexed = 0usize;
    let mut skipped = 0usize;
    let mut scanned = 0usize;

    // List every folder first so progress has a real total.
    let mut seen = std::collections::HashSet::new();
    let mut paths = Vec::new();
    for root in &roots {
        let root_str = root.to_string_lossy();
        on_progress(IndexProgress {
            phase: "scanning",
            indexed,
            skipped,
            scanned,
            total: 0,
            current_path: root_str.to_string(),
        });
        for path in list_text_files(&root_str, &filter)? {
            if seen.insert(path.clone()) {
                paths.push(path);
            }
        }
    }
    paths.sort_by_key(|p| read_order(p));
    let total = paths.len();

    on_progress(IndexProgress {
        phase: "cleaning",
        indexed,
        skipped,
        scanned,
        total,
        current_path: String::new(),
    });
    let removed = remove_missing(conn, &settings, &filter, &seen).unwrap_or(0);

    // Report at most ~8 times a second, so a fast run of unchanged files does
    // not flood the UI and a run of failing files still shows movement.
    let mut last_report: Option<std::time::Instant> = None;
    let mut report = |phase: &'static str, indexed, skipped, scanned, path: &str, force: bool| {
        if force || last_report.is_none_or(|t| t.elapsed().as_millis() >= 120) {
            last_report = Some(std::time::Instant::now());
            on_progress(IndexProgress {
                phase,
                indexed,
                skipped,
                scanned,
                total,
                current_path: path.to_string(),
            });
        }
    };

    for path in paths {
        wait_if_paused(|| report("paused", indexed, skipped, scanned, &path, true));
        scanned += 1;
        let doc = match path_to_document(&path) {
            Ok(d) => d,
            Err(_) => continue,
        };

        // Skip unchanged files (same size + mtime fingerprint). A file indexed
        // without the model is stored under a lexical fingerprint, so it is
        // embedded on a later run once the model is available.
        let stored = stored_hash(conn, &doc.path).ok().flatten();
        let unchanged = |semantic: Option<bool>| match (&stored, semantic) {
            (Some(old), Some(false)) => *old == lexical_fingerprint(&doc.hash),
            (Some(old), _) => *old == doc.hash,
            (None, _) => false,
        };
        if !unchanged(semantic) && semantic.is_none() {
            report("loading_model", indexed, skipped, scanned, "", true);
            semantic = Some(match embeddings::ensure_ready() {
                Ok(()) => true,
                Err(error) => {
                    notice = Some(if embeddings::installed() {
                        format!("AI search did not start, so new files were indexed for keywords only. {error}")
                    } else {
                        "AI search is off, so files were indexed for keywords only. Turn it on and they get AI search on the next update.".to_string()
                    });
                    false
                }
            });
        }
        if unchanged(semantic) {
            skipped += 1;
            report("indexing", indexed, skipped, scanned, &path, false);
            continue;
        }

        report("indexing", indexed, skipped, scanned, &path, false);
        match index_document_content(conn, &doc, semantic == Some(true)) {
            Ok(()) => indexed += 1,
            Err(error) => {
                failed += 1;
                first_error.get_or_insert_with(|| format!("{}: {error}", doc.name));
            }
        }
    }
    if removed > 0 && notice.is_none() {
        notice = Some(format!(
            "Forgot {removed} files that were moved, deleted or are no longer in your folders."
        ));
    }

    Ok(IndexReport {
        notice,
        failed,
        first_error,
        indexed,
        skipped,
        scanned,
        roots: settings.roots.clone(),
    })
}

/// What happened to a path the folder watcher reported.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct SyncResult {
    pub indexed: usize,
    pub removed: usize,
}

/// Bring the index in line with one changed path: index a new or changed file,
/// read a folder that appeared, forget what was deleted or moved away.
pub fn sync_path(
    conn: &Connection,
    settings: &Settings,
    filter: &Filter,
    path: &Path,
    new_folder: bool,
) -> Result<SyncResult, String> {
    let mut result = SyncResult::default();
    let text = path.to_string_lossy().into_owned();
    if settings::root_of(settings, path).is_none() {
        return Ok(result);
    }
    if !path.exists() {
        result.removed = remove_under(conn, &text).map_err(|e| e.to_string())?;
        return Ok(result);
    }
    if filter.skips_path(path) {
        return Ok(result);
    }
    let files = if path.is_dir() {
        if !new_folder || filter.skips_dir(path) {
            return Ok(result);
        }
        list_text_files(&text, filter)?
    } else if wanted_file(path) {
        vec![text]
    } else {
        return Ok(result);
    };
    let semantic = embeddings::installed() && embeddings::ensure_ready().is_ok();
    for file in files {
        wait_if_paused(|| {});
        let Ok(doc) = path_to_document(&file) else {
            continue;
        };
        let stored = stored_hash(conn, &doc.path).ok().flatten();
        let current = if semantic {
            doc.hash.clone()
        } else {
            lexical_fingerprint(&doc.hash)
        };
        if stored.as_deref() == Some(current.as_str()) {
            continue;
        }
        index_document_content(conn, &doc, semantic)?;
        result.indexed += 1;
    }
    Ok(result)
}
