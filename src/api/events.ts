// Every event Rust sends to the UI. Nothing else in src/ calls `listen`.
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ActivityEvent, IndexDone, IndexProgress, IndexState, Settings, SpotlightShown } from "./types";

interface Events {
  /** Another window came to the front. */
  "activity-changed": ActivityEvent;
  /** A full index run moved on, up to about 8 times a second. */
  "index-progress": IndexProgress;
  /** A full index run ended. */
  "index-done": IndexDone;
  /** Indexing started, stopped, paused or resumed. */
  "index-state": IndexState;
  /** The folder watcher changed the index: [indexed, removed]. */
  "index-updated": [number, number];
  "settings-changed": Settings;
  /** The tray menu's Settings item. */
  "open-settings": null;
  "spotlight-shown": SpotlightShown;
}

/** Subscribe to an event. Resolves, once subscribed, to a function that stops it. */
export function onEvent<Name extends keyof Events>(name: Name, handler: (payload: Events[Name]) => void): Promise<UnlistenFn> {
  return listen<Events[Name]>(name, event => handler(event.payload));
}
