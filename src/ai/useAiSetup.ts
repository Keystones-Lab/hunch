import { useCallback } from "react";
import { cancelAiSetup, setupAi } from "../api/commands";

/** Turns on AI search: downloads the model once, then loads it. Progress comes
 *  from the semantic status, which polls while the download runs. */
export function useAiSetup(refresh: () => void) {
  const start = useCallback(async () => {
    try {
      await setupAi();
    } finally {
      refresh();
    }
  }, [refresh]);
  const cancel = useCallback(async () => {
    await cancelAiSetup();
    refresh();
  }, [refresh]);
  return { start, cancel };
}

export type AiSetup = ReturnType<typeof useAiSetup>;
