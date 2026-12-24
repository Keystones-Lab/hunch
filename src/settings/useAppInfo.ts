import { useCallback, useEffect, useState } from "react";
import * as api from "../api/commands";
import type { AppInfo } from "../api/types";

/** Version, shortcuts and start at sign-in. */
export function useAppInfo() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const reload = useCallback(async () => {
    try {
      setInfo(await api.getAppInfo());
    } catch (error) {
      console.error("Failed to read app info", error);
    }
  }, []);
  useEffect(() => { void reload(); }, [reload]);

  const setAutostart = useCallback(async (enabled: boolean) => {
    try {
      const actual = await api.setAutostart(enabled);
      setInfo(prev => (prev ? { ...prev, autostart: actual } : prev));
    } catch (error) {
      console.error("Failed to change start at sign-in", error);
    }
  }, []);

  return { info, reload, setAutostart };
}
