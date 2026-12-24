import { useEffect, useState } from "react";
import { getRecentActivity } from "../api/commands";
import { onEvent } from "../api/events";
import type { ActivityEvent } from "../api/types";

/** The windows used recently, latest first, and the one in front now. */
export function useActivity() {
  const [activity, setActivity] = useState<ActivityEvent | null>(null);
  const [history, setHistory] = useState<ActivityEvent[]>([]);

  useEffect(() => {
    let cancelled = false;

    async function loadHistory() {
      try {
        const rows = await getRecentActivity();
        if (!cancelled) {
          setHistory(prev => {
            const known = new Set(prev.map(item => item.started_at));
            return [...prev, ...rows.filter(item => !known.has(item.started_at))].slice(0, 20);
          });
          setActivity((prev) => prev ?? rows[0] ?? null);
        }
      } catch (error) {
        console.error("Failed to load activity", error);
      }
    }

    const unlisten = onEvent("activity-changed", (event) => {
      if (cancelled) return;
      setActivity(event);
      setHistory((prev) => [event, ...prev].slice(0, 20));
    });
    // Subscribe first, so a change during the initial read cannot be missed.
    void unlisten.then(() => { if (!cancelled) void loadHistory(); });
    return () => {
      cancelled = true;
      void unlisten.then(stop => stop());
    };
  }, []);

  return { activity, history };
}

export type ActivityApi = ReturnType<typeof useActivity>;
