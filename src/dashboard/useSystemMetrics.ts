import { useEffect, useState } from "react";
import { getProcessesInfo, getSystemInfo } from "../api/commands";
import type { ProcessInfo, SystemInfo } from "../api/types";

/** Samples the machine every two seconds, only while someone is looking at it. */
export function useSystemMetrics(visible: boolean) {
  const [systemInfo, setSystemInfo] = useState<SystemInfo | null>(null);
  const [processInfo, setProcessInfo] = useState<ProcessInfo[]>([]);

  useEffect(() => {
    if (!visible) return;
    let cancelled = false;
    let sampling = false;
    async function refreshMetrics() {
      if (sampling || document.hidden) return;
      sampling = true;
      try {
        const [sys, procs] = await Promise.all([getSystemInfo(), getProcessesInfo()]);
        if (!cancelled) {
          setSystemInfo(sys);
          setProcessInfo(procs);
        }
      } catch (error) {
        console.error("Failed to refresh metrics", error);
      } finally {
        sampling = false;
      }
    }

    void refreshMetrics();
    const timer = window.setInterval(refreshMetrics, 2000);
    return () => { cancelled = true; window.clearInterval(timer); };
  }, [visible]);

  return { systemInfo, processInfo };
}

export type SystemMetrics = ReturnType<typeof useSystemMetrics>;
