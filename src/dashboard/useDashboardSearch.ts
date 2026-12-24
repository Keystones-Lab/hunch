import { useEffect, useState } from "react";
import type { SearchHit } from "../api/types";
import { inGroup, type Group } from "../lib/fileKind";
import { useFileSearch } from "../search/useFileSearch";

/** The Search page's query, filter and selection. Lives in the dashboard, so
 *  they are still there after a visit to another page. */
export function useDashboardSearch(revision: number) {
  const [query, setQuery] = useState("");
  const [group, setGroup] = useState<Group>("all");
  const [active, setActive] = useState(0);
  const { hits, searching, stale, error } = useFileSearch(query, revision);
  const shownHits = hits.filter(hit => inGroup(hit.file_type, group));
  const selected: SearchHit | undefined = shownHits[Math.min(active, shownHits.length - 1)];

  useEffect(() => setActive(0), [query, group]);
  // A filter chosen for one search should not hide the results of the next.
  useEffect(() => { if (!query.trim()) setGroup("all"); }, [query]);

  return { query, setQuery, group, setGroup, active, setActive, hits, shownHits, selected, searching, stale, error };
}

export type DashboardSearch = ReturnType<typeof useDashboardSearch>;
