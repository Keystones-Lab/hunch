import { useEffect, useRef, useState } from "react";
import { documentCount, indexFiles, listDocuments } from "../api/commands";
import { onEvent } from "../api/events";
import type { DocumentRow, IndexDone, IndexProgress } from "../api/types";

const PAGE = 400;

function progressMessage(p: IndexProgress) {
  if (p.phase === "scanning") return "Looking through your folders…";
  if (p.phase === "loading_model") return "Starting the AI model…";
  if (p.phase === "paused") return "Resume to keep reading your files.";
  if (p.phase === "cleaning") return "Forgetting files that were moved or deleted…";
  return p.total ? `${p.scanned.toLocaleString()} of ${p.total.toLocaleString()} checked` : `${p.scanned.toLocaleString()} checked`;
}

function doneMessage({ ok, indexed, skipped, scanned, error }: IndexDone) {
  if (!ok) return error ?? "Index failed";
  if (error) return `${indexed} indexed. ${error}`;
  if (indexed === 0 && skipped > 0) return `Nothing new in ${scanned.toLocaleString()} files.`;
  return `${indexed.toLocaleString()} new or changed, ${skipped.toLocaleString()} unchanged.`;
}

/** The indexed files, and the progress of the run that is reading them. */
export function useIndex() {
  const [documents, setDocuments] = useState<DocumentRow[]>([]);
  const [total, setTotal] = useState(0);
  const [hasMore, setHasMore] = useState(false);
  const [indexing, setIndexing] = useState(false);
  const [progress, setProgress] = useState<IndexProgress | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  /** Goes up after each run, so an open search runs again. */
  const [revision, setRevision] = useState(0);
  const request = useRef(0);
  const limit = useRef(PAGE);

  async function loadDocuments() {
    const current = ++request.current;
    try {
      const wanted = limit.current;
      const rows = await listDocuments(wanted + 1);
      if (current === request.current) {
        setHasMore(rows.length > wanted);
        setDocuments(rows.slice(0, wanted));
      }
      setTotal(await documentCount());
    } catch (error) {
      if (current === request.current) setMessage(String(error));
    }
  }

  function showMore() {
    limit.current += PAGE;
    void loadDocuments();
  }

  /** Read new and changed files. Progress arrives through events. */
  async function start() {
    setIndexing(true);
    setMessage(
      documents.length > 0
        ? "Checking for new or changed files…"
        : "You can keep using Hunch while it reads.",
    );
    try {
      await indexFiles();
    } catch (error) {
      console.error("Index failed", error);
      setIndexing(false);
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }

  useEffect(() => {
    let cancelled = false;
    let lastLibraryRead = 0;
    const onProgress = onEvent("index-progress", (event) => {
      if (cancelled) return;
      if (Date.now() - lastLibraryRead > 3000) {
        lastLibraryRead = Date.now();
        void loadDocuments();
      }
      setIndexing(true);
      setProgress(event);
      setMessage(progressMessage(event));
    });
    const onDone = onEvent("index-done", (event) => {
      if (cancelled) return;
      setIndexing(false);
      setProgress(null);
      setMessage(doneMessage(event));
      setRevision(r => r + 1);
      void loadDocuments();
    });
    // The folder watcher indexed or removed files: show them.
    const onUpdated = onEvent("index-updated", () => {
      if (!cancelled) void loadDocuments();
    });

    // Subscribe first so completion between mount and the initial read cannot be missed.
    void onDone.then(() => { if (!cancelled) void loadDocuments(); });
    return () => {
      ++request.current;
      cancelled = true;
      for (const unlisten of [onProgress, onDone, onUpdated]) void unlisten.then(stop => stop());
    };
  }, []);

  /** How far the run is, from 0 to 1, once the number of files is known. */
  const fraction =
    progress && progress.phase === "indexing" && progress.total ? progress.scanned / progress.total : null;

  return { documents, total, hasMore, showMore, indexing, progress, fraction, message, revision, start };
}

export type IndexApi = ReturnType<typeof useIndex>;
