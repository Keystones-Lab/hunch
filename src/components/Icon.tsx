// Line icons for the app's own controls.
const PATHS = {
  search: "M10.8 17.6a6.8 6.8 0 1 0 0-13.6 6.8 6.8 0 0 0 0 13.6ZM20 20l-4.4-4.4",
  library: "M4 7a2 2 0 0 1 2-2h3.6l2 2.2H18a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z",
  activity: "M12 20.5a8.5 8.5 0 1 0 0-17 8.5 8.5 0 0 0 0 17ZM12 7.5V12l3 2",
  system: "M3.5 12.5h4l2.5-7 4 13 2.5-6h4",
  settings: "M4 7.5h9M17 7.5h3M4 16.5h3M11 16.5h9M15 10a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5ZM9 19a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z",
  help: "M12 20.5a8.5 8.5 0 1 0 0-17 8.5 8.5 0 0 0 0 17ZM9.6 9.6a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1.1.8-1.1 1.6M12 16.4v.1",
  close: "m7 7 10 10M17 7 7 17",
  refresh: "M19 12a7 7 0 1 1-2-5M19 4.5V8h-3.5",
  pause: "M9 6.5v11M15 6.5v11",
  play: "M8.5 6v12l9.5-6z",
} as const;

export type IconName = keyof typeof PATHS;

export function Icon({ name }: { name: IconName }) {
  return <svg className="icon" viewBox="0 0 24 24" aria-hidden><path d={PATHS[name]} /></svg>;
}
