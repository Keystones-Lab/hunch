import { useCallback, useEffect, useRef, useState } from "react";
import { getSemanticStatus } from "../api/commands";
import type { SemanticStatus } from "../api/types";

/** Polls whether EmbeddingGemma is loaded. Fast while it may change, slow once settled. */
export function useSemanticStatus() {
  const [status, setStatus] = useState<SemanticStatus>({ state: "idle", message: null });
  const poke = useRef<() => void>(() => {});

  useEffect(() => {
    let timer = 0;
    let cancelled = false;
    async function poll() {
      window.clearTimeout(timer);
      let next: SemanticStatus["state"] = "idle";
      try {
        const value = await getSemanticStatus();
        next = value.state;
        if (!cancelled) setStatus(value);
      } catch {
        // Keep the last known status; try again later.
      }
      if (!cancelled) timer = window.setTimeout(poll, next === "ready" ? 30000 : next === "unavailable" ? 10000 : 700);
    }
    poke.current = () => void poll();
    void poll();
    return () => { cancelled = true; window.clearTimeout(timer); };
  }, []);

  /** Check again now, for example right after asking the model to start. */
  const refresh = useCallback(() => poke.current(), []);
  return { ...status, refresh };
}
