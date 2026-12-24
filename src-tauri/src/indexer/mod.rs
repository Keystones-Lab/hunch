//! Keeping the index of the user's files. In the order a file passes through:
//!
//! - `files`      finds files worth reading in the chosen folders
//! - `extract`    turns a file into passages of text
//! - `passages`   gives passages AI vectors and stores them
//! - `documents`  the `documents` table, and forgetting files that are gone
//! - `run`        drives the above: a full run, or one changed path
//! - `watcher`    calls `run` when files change on disk
//! - `control`    pause, and one run at a time

mod control;
mod documents;
mod extract;
mod files;
mod passages;
mod run;
pub mod watcher;

pub use control::{lower_thread_priority, PAUSED, RUN_LOCK};
pub use documents::{forget_skipped, list_documents, remove_under};
pub use files::{list_text_files, media_kind, DocumentsType};
pub use run::{index_machine_with_progress, sync_path, IndexProgress, IndexReport, SyncResult};

#[cfg(test)]
mod tests {
    use super::documents::stored_hash;
    use super::files::path_to_document;
    use super::passages::{index_document_content, lexical_fingerprint};
    use super::*;
    use crate::embeddings;
    use crate::search::{file_preview, search};
    use crate::settings::{Filter, Settings};
    use crate::test_support::fixture;

    #[test]
    fn without_the_model_files_are_kept_for_keywords_and_marked_for_embedding() {
        let dir = std::env::temp_dir().join(format!("hunch-lexical-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("note.txt");
        std::fs::write(&path, "Invoice INV-2291 is overdue").unwrap();
        let conn = fixture();
        let doc = path_to_document(path.to_str().unwrap()).unwrap();
        index_document_content(&conn, &doc, false).unwrap();
        let stored = stored_hash(&conn, &doc.path).unwrap().unwrap();
        assert_eq!(stored, lexical_fingerprint(&doc.hash));
        assert_ne!(stored, doc.hash);
        assert_eq!(search(&conn, "INV-2291", 5).unwrap()[0].name, "note.txt");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "requires the downloaded model: set HUNCH_MODEL_DIR"]
    fn local_model_indexes_and_retrieves_an_actual_file() {
        embeddings::set_data_dir(&std::env::temp_dir(), &[]);
        let dir = std::env::temp_dir().join(format!("hunch-search-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let conn = fixture();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        let path = dir.join("a.txt");
        let other = dir.join("b.txt");
        std::fs::write(
            &path,
            "Replace the worn washer to stop a dripping water tap.",
        )
        .unwrap();
        std::fs::write(&other, "The orchestra will perform a piano concerto.").unwrap();
        for file in [&path, &other] {
            let doc = path_to_document(file.to_str().unwrap()).unwrap();
            index_document_content(&conn, &doc, true).unwrap();
            assert_eq!(stored_hash(&conn, &doc.path).unwrap(), Some(doc.hash));
        }
        embeddings::ensure_ready().unwrap();
        let hits = search(&conn, "How do I repair a leaking sink?", 2).unwrap();
        assert_eq!(hits[0].name, "a.txt");
        let hit = &hits[0];
        assert!(file_preview(
            &conn,
            hit.chunk_id,
            &hit.path,
            hit.line_start,
            hit.line_end,
            hit.page_number,
            hit.slide_number,
            ""
        )
        .unwrap()
        .content
        .contains("washer"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn watcher_changes_add_and_forget_files() {
        let dir = std::env::temp_dir().join(format!("hunch-sync-{}", std::process::id()));
        let skipped = dir.join("node_modules");
        std::fs::create_dir_all(&skipped).unwrap();
        let conn = fixture();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        let settings = Settings {
            roots: vec![dir.to_string_lossy().into_owned()],
            excludes: vec!["node_modules".into()],
            watch: true,
            ocr: false,
        };
        let filter = Filter::new(&settings);
        let file = dir.join("notes.txt");
        std::fs::write(&file, "quarterly budget meeting notes").unwrap();
        std::fs::write(skipped.join("x.txt"), "dependency readme").unwrap();

        let added = sync_path(&conn, &settings, &filter, &file, false).unwrap();
        assert_eq!(added.indexed, 1);
        // Unchanged files are not read again.
        assert_eq!(
            sync_path(&conn, &settings, &filter, &file, false)
                .unwrap()
                .indexed,
            0
        );
        // Skipped folders stay out, even when they appear as a new folder.
        assert_eq!(
            sync_path(&conn, &settings, &filter, &skipped, true)
                .unwrap()
                .indexed,
            0
        );
        assert_eq!(search(&conn, "budget", 5).unwrap().len(), 1);

        std::fs::remove_file(&file).unwrap();
        assert_eq!(
            sync_path(&conn, &settings, &filter, &file, false)
                .unwrap()
                .removed,
            1
        );
        assert!(search(&conn, "budget", 5).unwrap().is_empty());

        // A folder moved in is read whole; removing it from the list forgets it.
        let moved = dir.join("moved");
        std::fs::create_dir_all(&moved).unwrap();
        std::fs::write(moved.join("a.md"), "invoice from the plumber").unwrap();
        assert_eq!(
            sync_path(&conn, &settings, &filter, &moved, true)
                .unwrap()
                .indexed,
            1
        );
        let none = Settings {
            roots: vec![],
            ..settings.clone()
        };
        assert_eq!(search(&conn, "plumber", 5).unwrap().len(), 1);
        assert!(forget_skipped(&conn, &none).unwrap() >= 1);
        assert!(search(&conn, "plumber", 5).unwrap().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
