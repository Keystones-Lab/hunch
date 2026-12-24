# Architecture

How Hunch is put together, and where to look when you want to change something.

```
 React (src/)                          Rust (src-tauri/src/)
 ───────────                           ─────────────────────
 page or window
   └─ hook (use….ts)
        └─ api/commands.ts ─ invoke ─▶ commands/  ─▶  indexer/  search/  embeddings/ …
        └─ api/events.ts   ◀─ emit ──  app/                        │
                                                                   ▼
                                                          SQLite (database.rs)
```

Three rules keep it easy to follow:

1. **The UI talks to Rust only through `src/api/`.** `commands.ts` has every request, `events.ts` every event, and `types.ts` the JSON they carry.
2. **`commands/` is the only way in on the Rust side.** A command is thin: it gets a database connection and calls the module that does the work.
3. **The modules that do the work do not know about the UI.** `indexer`, `search`, `embeddings` and `settings` never touch a window. `app/` starts them and sends events. (`activity.rs` is the exception: its tracker sends its own event.)

## The UI: `src/`

| Folder | What is in it |
|---|---|
| `main.tsx` | Loaded by both windows. Shows `Dashboard` or `SpotlightWindow`, by window label. |
| `api/` | Commands, events and types shared with Rust |
| `dashboard/` | The main window: `Dashboard.tsx` puts it together, one file per page, and one hook per kind of state |
| `spotlight/` | The search bar that opens over other apps |
| `search/` | What both windows use to search: running a query, result rows, the preview |
| `ai/` | Turning on AI search and showing its status |
| `settings/`, `onboarding/` | The settings panel and first-run setup |
| `components/`, `lib/`, `styles/` | Icons, formatting and file kinds, CSS |

Dashboard state lives in hooks called by `Dashboard.tsx` (`useIndex`, `useDashboardSearch`, `useActivity`, `useSystemMetrics`), so it survives moving between pages. The pages receive it as props.

## The backend: `src-tauri/src/`

| Module | What is in it |
|---|---|
| `lib.rs` | `run()`: startup, and the list of commands |
| `commands/` | One file per area, in the same groups as `src/api/commands.ts` |
| `app/` | The desktop side: search bar window, tray, shortcuts, start at sign-in, data folder, and background index runs (`index_jobs.rs`) |
| `indexer/` | From files on disk to passages in the database |
| `search/` | From a query to ranked results, and previews |
| `embeddings/` | The AI model: download, loading, text, image, audio and video vectors |
| `platform/` | What Hunch asks of Windows: OCR and video frames (`winmedia.rs`), pasting into other apps (`paste.rs`), opening files (`open.rs`) |
| `database.rs`, `settings.rs`, `activity.rs` | Schema and migrations, folders to read and skip, focus history |

## How data flows

### A file gets indexed

1. `commands/indexing.rs` `index_files` → `app/index_jobs.rs` `spawn_index` starts a background thread. A second request while one runs is remembered and runs next.
2. `indexer/run.rs` `index_machine_with_progress` drives the run:
   - `files.rs` walks the chosen folders and keeps supported types and sizes
   - `documents.rs` forgets files that are gone
   - for each file whose size or modified time changed, `passages.rs` reads it: `extract/` turns it into passages of text, `embeddings/` gives them vectors, and one transaction replaces the file's old passages
3. `index_jobs.rs` sends `index-progress` on the way and `index-done` at the end. `useIndex` shows them.

After the first run, `indexer/watcher.rs` watches the folders and calls `run.rs` `sync_path` for each changed path. That sends `index-updated`.

### A search

1. `useFileSearch` waits for a pause in typing, then calls `searchFiles`.
2. `commands/search.rs` opens its own connection on a worker thread, so a search never waits for other work.
3. `search/mod.rs` matches file names, then ranks passages by keyword (FTS5) and by meaning (vectors), and merges the two lists. Without the model it uses keywords only.
4. Selecting a result calls `previewFile` → `search/preview.rs`.

### Pasting a result

1. The paste shortcut (`app/shortcuts.rs`) → `app/spotlight.rs`, which asks `platform/paste.rs` to remember the app in front, then opens the bar at its text box and sends `spotlight-shown`.
2. Enter → `pasteHit` → `commands/spotlight.rs` `paste_hit` → `platform/paste.rs` hides the bar and pastes into that app.

### Settings change

`useSettings` → `commands/settings.rs` `save_settings` saves them, forgets files in removed folders, restarts the watcher and starts a run if there is more to read. `settings-changed` then updates the UI.

## Database connections

- One **shared** connection (`database::Db`), behind a lock, for quick reads and the activity tracker.
- Index runs, the watcher, searches and saving settings each **open their own** with `database::open_connection`. The database is in WAL mode, so they can read while another writes.

## Where do I change…?

| To… | Go to |
|---|---|
| Support another file type | `indexer/files.rs` (`INDEXABLE_EXTENSIONS`), `indexer/extract/`, and its icon group in `src/lib/fileKind.ts` |
| Change how results are ranked | `search/mod.rs` (`ranked_hits`) |
| Add a command | a function in `commands/`, its name in `lib.rs`, a wrapper in `src/api/commands.ts` |
| Add an event | `app.emit` in `app/`, and its name and payload in `src/api/events.ts` |
| Add a dashboard page | a page in `src/dashboard/`, `VIEWS` in `Sidebar.tsx`, and `Dashboard.tsx` |
| Change the database | `database.rs` (`migrate`) |
| Change a shortcut | `app/shortcuts.rs` |

For a longer, function-by-function walkthrough, see [docs/guide](guide/index.html). It was written for an early version, so trust this page and the code where they differ.
