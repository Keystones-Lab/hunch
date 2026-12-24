import { useEffect, useState } from "react";
import { previewFile } from "../api/commands";
import type { FilePreview, SearchHit } from "../api/types";

/** The passage around a result, loaded shortly after it is selected. */
export function usePreview(hit: SearchHit | undefined, query: string) {
  const [loaded, setLoaded] = useState<{ hit: SearchHit; data?: FilePreview; error?: string } | null>(null);
  useEffect(() => {
    if (!hit) return;
    let current = true;
    const timer = window.setTimeout(() => {
      void previewFile(hit, query).then(data => {
        if (current) setLoaded({ hit, data });
      }).catch(error => {
        if (current) setLoaded({ hit, error: String(error) });
      });
    }, 80);
    return () => { current = false; window.clearTimeout(timer); };
  }, [hit, query]);
  return hit && loaded?.hit === hit ? loaded : null;
}
