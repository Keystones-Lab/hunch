import { useEffect, useState } from "react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import type { SearchHit } from "../api/types";
import { FileIcon } from "../components/FileIcon";
import { fileKind } from "../lib/fileKind";
import { folderTrail, formatBytes } from "../lib/format";
import { highlightPreview } from "./highlight";
import { usePreview } from "./usePreview";

/**
 * A worksheet passage is the sheet name, then one line per row with tabs between
 * cells. Empty cells are not indexed, so columns only line up when every row has
 * the same number of cells; otherwise the rows are shown as text.
 */
function sheetRows(content: string): string[][] | null {
  const rows = content.split("\n").slice(1).map(line => line.split("\t"));
  return rows.length > 1 && rows[0].length > 1 && rows.every(row => row.length === rows[0].length) ? rows : null;
}

interface Props {
  hit: SearchHit | undefined;
  query: string;
  onOpen: (hit: SearchHit) => void;
}

export function PreviewPane({ hit, query, onOpen }: Props) {
  const loaded = usePreview(hit, query);
  const [revealError, setRevealError] = useState<string | null>(null);
  useEffect(() => setRevealError(null), [hit]);

  if (!hit) return <aside className="preview is-empty"><p>Select a result to preview it</p></aside>;
  const data = loaded?.data;
  const kind = fileKind(hit.file_type);
  const rows = data && /^(xlsx|xls|ods)$/i.test(hit.file_type) ? sheetRows(data.content) : null;
  // Tables, code and text read from pictures keep their columns.
  const mono = kind === "code" || kind === "sheet" || kind === "image" || (kind === "text" && !/^(md|markdown)$/i.test(hit.file_type));

  return (
    <aside className="preview" aria-label={`Preview of ${hit.name}`}>
      <header className="preview-head">
        <FileIcon type={hit.file_type} />
        <div>
          <h3 title={hit.name}>{hit.name}</h3>
          <p title={hit.path}>{folderTrail(hit.path)}</p>
        </div>
      </header>
      <div className="preview-body">
        {data?.image ? <img className="preview-image" src={data.image} alt={hit.name} /> : null}
        {data && (kind === "audio" || kind === "video") ? (
          <div className="preview-media"><FileIcon type={hit.file_type} size="lg" /><p>{data.content}</p></div>
        ) : rows && data ? (
          <table className="sheet">
            <tbody>
              {rows.map((row, i) => (
                <tr key={i}>{row.map((cell, j) => <td key={j}>{highlightPreview(cell, data.query || query)}</td>)}</tr>
              ))}
            </tbody>
          </table>
        ) : data ? (
          <pre className={mono ? "preview-text is-mono" : "preview-text"}>
            {highlightPreview(data.content, data.query || query)}
          </pre>
        ) : loaded?.error ? (
          <p className="preview-note">{loaded.error}</p>
        ) : (
          <div className="skeleton-row" aria-label="Loading preview"><span /><span /><span /></div>
        )}
      </div>
      <footer className="preview-foot">
        <span className="preview-facts">
          {[data?.location ?? hit.location, hit.file_type.toUpperCase(), data && data.size > 0 ? formatBytes(data.size) : ""].filter(Boolean).join(", ")}
        </span>
        {revealError ? <span className="preview-error" role="alert">{revealError}</span> : null}
        <button type="button" className="btn-ghost" onClick={() => {
          revealItemInDir(hit.path).catch(() => setRevealError("The file was moved or deleted."));
        }}>Show in folder</button>
        <button type="button" className="btn-primary" onClick={() => onOpen(hit)}>
          {hit.page_number ? `Open page ${hit.page_number}` : "Open"}
        </button>
      </footer>
    </aside>
  );
}
