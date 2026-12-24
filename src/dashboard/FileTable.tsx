import type { DocumentRow } from "../api/types";
import { FileIcon } from "../components/FileIcon";
import { folderTrail, formatBytes, formatWhen } from "../lib/format";

export function FileTable({ rows, empty, onOpen }: { rows: DocumentRow[]; empty: string; onOpen: (path: string) => void }) {
  return (
    <table>
      <thead><tr><th>Name</th><th className="col-folder">Folder</th><th className="col-size">Size</th><th className="col-date">Indexed</th></tr></thead>
      <tbody>
        {rows.length === 0 ? (
          <tr><td colSpan={4} className="table-empty">{empty}</td></tr>
        ) : rows.map(doc => (
          <tr key={doc.path} className="is-clickable" onClick={() => onOpen(doc.path)}>
            <td><button type="button" className="cell-file" title={doc.path}><FileIcon type={doc.file_type} size="sm" /><span>{doc.name}</span></button></td>
            <td className="col-folder" title={doc.path}>{folderTrail(doc.path)}</td>
            <td className="col-size">{formatBytes(doc.size)}</td>
            <td className="col-date">{formatWhen(doc.indexed_at)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
