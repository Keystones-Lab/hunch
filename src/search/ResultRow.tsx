import type { SearchHit } from "../api/types";
import { FileIcon } from "../components/FileIcon";
import { folderTrail } from "../lib/format";
import { highlightSnippet } from "./highlight";

/** One search result, used by both result lists. */
export function ResultRow({ hit, active, onSelect, onOpen, onHover }: {
  hit: SearchHit;
  active: boolean;
  onSelect: () => void;
  onOpen?: () => void;
  onHover?: () => void;
}) {
  return (
    <li>
      <button
        type="button"
        className={active ? "hit is-active" : "hit"}
        aria-current={active || undefined}
        onMouseMove={onHover}
        onClick={onSelect}
        onDoubleClick={onOpen}
      >
        <FileIcon type={hit.file_type} />
        <span className="hit-main">
          <span className="hit-top">
            <strong title={hit.name}>{hit.name}</strong>
            <span className="hit-path" title={hit.path}>{folderTrail(hit.path)}</span>
            <span className="hit-where">{hit.location}</span>
          </span>
          <span className="hit-snippet">{highlightSnippet(hit.snippet)}</span>
        </span>
      </button>
    </li>
  );
}

export function SkeletonRows({ count = 5 }: { count?: number }) {
  return Array.from({ length: count }, (_, i) => (
    <li key={i} className="skeleton-row" aria-hidden><span /><span /><span /></li>
  ));
}
