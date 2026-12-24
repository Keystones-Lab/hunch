// The JSON Rust sends. Each type mirrors a `Serialize` struct of the same shape
// in src-tauri/src, named in its comment. Change both together.

/** search::SearchHit */
export interface SearchHit {
  chunk_id: number | null;
  path: string;
  name: string;
  snippet: string;
  line_start: number | null;
  line_end: number | null;
  page_number: number | null;
  slide_number: number | null;
  file_type: string;
  location: string;
}

/** search::FilePreview */
export interface FilePreview {
  path: string;
  name: string;
  file_type: string;
  size: number;
  location: string;
  content: string;
  query: string;
  /** A small JPEG of the picture, for image files. */
  image?: string | null;
}

/** indexer::DocumentsType */
export interface DocumentRow {
  path: string;
  name: string;
  file_type: string;
  size: number;
  modified_at: string;
  indexed_at: string;
  hash: string;
}

/** indexer::IndexProgress */
export interface IndexProgress {
  phase: "scanning" | "loading_model" | "indexing" | "paused" | "cleaning";
  total: number;
  indexed: number;
  skipped: number;
  scanned: number;
  current_path: string;
}

/** app::index_jobs::IndexDoneEvent */
export interface IndexDone {
  ok: boolean;
  indexed: number;
  skipped: number;
  scanned: number;
  roots: string[];
  error: string | null;
}

/** app::index_jobs::IndexState */
export interface IndexState {
  running: boolean;
  paused: boolean;
  watching: boolean;
}

/** settings::Settings */
export interface Settings {
  /** Folders Hunch reads, with everything inside them. */
  roots: string[];
  /** Folder names skipped wherever they are (node_modules), or whole paths (D:\Games). */
  excludes: string[];
  /** Index changes as they happen, without clicking Update. */
  watch: boolean;
  /** Read text in pictures and scanned PDFs with Windows OCR. */
  ocr: boolean;
}

/** embeddings::Status */
export interface SemanticStatus {
  state: "idle" | "loading" | "ready" | "unavailable";
  message: string | null;
  /** For "unavailable": "setup" when the model is not downloaded yet, "download"
   *  when a download stopped, "failed" when the model would not load. */
  code?: "setup" | "download" | "failed" | null;
  /** For "loading": the current step, such as "Downloading the AI model". */
  stage?: string | null;
  /** For "loading": progress of the step from 0 to 1, when known. */
  progress?: number | null;
  /** Bytes downloaded so far, while downloading. */
  downloaded?: number | null;
  /** Bytes the whole model takes. */
  download_size?: number;
}

/** commands::app::AppInfo */
export interface AppInfo {
  version: string;
  /** Keys of the registered Spotlight shortcut, such as ["Ctrl", "Win", "Space"]. */
  shortcut: string[] | null;
  /** Keys of the registered paste shortcut, such as ["Ctrl", "Shift", "Space"]. */
  paste_shortcut: string[] | null;
  autostart: boolean;
  ai_installed: boolean;
}

/** commands::system::SystemInfo */
export interface SystemInfo {
  cpu_percent: number;
  used_memory: number;
  total_memory: number;
  used_disk: number;
  total_disk: number;
}

/** commands::system::ProcessInfo */
export interface ProcessInfo {
  process_name: string;
  cpu_usage: number;
  memory_used: number;
  process_id: number;
}

/** activity::ActivityEvent */
export interface ActivityEvent {
  started_at: string;
  ended_at: string;
  application: string;
  window_title: string;
  path: string;
  event_type: string;
}

/** app::spotlight::SpotlightMode */
export type SpotlightMode = "search" | "paste";

/** app::spotlight::SpotlightShown */
export interface SpotlightShown {
  /** The app a result pastes into, or null when Spotlight opened over Hunch. */
  target: string | null;
  mode: SpotlightMode;
}
