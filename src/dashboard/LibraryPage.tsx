import type { DocumentRow } from "../api/types";
import { FileTable } from "./FileTable";

interface Props {
  documents: DocumentRow[];
  /** Files in the index, of which `documents` holds the latest. */
  total: number;
  hasMore: boolean;
  showMore: () => void;
  filter: string;
  setFilter: (filter: string) => void;
  onOpen: (path: string) => void;
}

export function LibraryPage({ documents, total, hasMore, showMore, filter, setFilter, onOpen }: Props) {
  const rows = documents.filter(doc =>
    doc.path.toLowerCase().includes(filter.trim().toLowerCase()));

  return (
    <section className="page">
      <header className="page-head">
        <div><h2>Library</h2><p>{total.toLocaleString()} files</p></div>
        <input type="text" className="field" value={filter} onChange={e => setFilter(e.target.value)} placeholder="Filter by name or folder" aria-label="Filter the library" />
      </header>
      <div className="table-wrap">
        <FileTable rows={rows} onOpen={onOpen}
          empty={documents.length ? "No file in this list matches." : "Nothing here yet. Update the index to fill the library."} />
        {hasMore ? (
          <button type="button" className="btn-ghost show-more" onClick={showMore}>Show more files</button>
        ) : null}
      </div>
    </section>
  );
}
