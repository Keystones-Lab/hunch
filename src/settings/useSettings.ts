import { useCallback, useEffect, useState } from "react";
import * as api from "../api/commands";
import { onEvent } from "../api/events";
import type { IndexState, Settings } from "../api/types";

/** Hunch's indexing settings and whether indexing is running, paused or watching. */
export function useSettings() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [state, setState] = useState<IndexState>({ running: false, paused: false, watching: false });

  useEffect(() => {
    let cancelled = false;
    const offSettings = onEvent("settings-changed", setSettings);
    const offState = onEvent("index-state", setState);
    void Promise.all([offSettings, offState]).then(async () => {
      try {
        const [s, st] = await Promise.all([api.getSettings(), api.getIndexState()]);
        if (!cancelled) {
          setSettings(s);
          setState(st);
        }
      } catch (error) {
        console.error("Failed to read settings", error);
      }
    });
    return () => {
      cancelled = true;
      void offSettings.then(fn => fn());
      void offState.then(fn => fn());
    };
  }, []);

  const save = useCallback(async (next: Settings) => {
    setSettings(next);
    try {
      setSettings(await api.saveSettings(next));
    } catch (error) {
      console.error("Failed to save settings", error);
      setSettings(await api.getSettings());
    }
  }, []);

    const setPaused = useCallback(async (paused: boolean) => {
    setState(await api.setIndexPaused(paused));
  }, []);

  return { settings, state, save, setPaused };
}

export type SettingsApi = ReturnType<typeof useSettings>;
