// Turning values into the words and numbers people read.

/** "C:\Users\Sam\Documents\House\a.docx" → "Documents › House" */
export function folderTrail(path: string) {
  const parts = path.split(/[\\/]+/).filter(Boolean).slice(0, -1);
  if (/^[a-z]:$/i.test(parts[0] ?? "") && parts[1]?.toLowerCase() === "users" && parts.length > 3) parts.splice(0, 3);
  return parts.length > 4 ? [parts[0], "…", ...parts.slice(-2)].join(" › ") : parts.join(" › ");
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 ** 2) return `${Math.round(bytes / 1024)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

/** Download sizes, in the decimal units of download pages: "542 MB", "1.2 GB" */
export function formatSize(bytes: number) {
  return bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`;
}

export function formatGiB(bytes: number): string {
  const gib = bytes / (1024 * 1024 * 1024);
  if (gib >= 10) return gib.toFixed(1) + " GB";
  return gib.toFixed(2) + " GB";
}

function formatTime(iso: string): string {
  if (!iso) return "—";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleTimeString([], {
    hour: "numeric",
    minute: "2-digit",
  });
}

/** Today: the time. Earlier: the date. */
export function formatWhen(iso: string): string {
  const d = new Date(iso);
  if (!iso || Number.isNaN(d.getTime())) return iso || "—";
  if (d.toDateString() === new Date().toDateString()) return formatTime(iso);
  return d.toLocaleDateString([], {
    day: "numeric", month: "short", year: d.getFullYear() === new Date().getFullYear() ? undefined : "numeric",
  });
}

const APP_NAMES: Record<string, string> = {
  winword: "Word", powerpnt: "PowerPoint", msedge: "Edge", explorer: "File Explorer", code: "VS Code", acrord32: "Acrobat Reader",
};

/** "WINWORD.EXE" → "Word", "chrome.exe" → "Chrome" */
export function appName(exe: string) {
  const name = exe.replace(/\.exe$/i, "");
  const known = APP_NAMES[name.toLowerCase()];
  if (known) return known;
  return name === name.toUpperCase() ? name.charAt(0) + name.slice(1).toLowerCase() : name.charAt(0).toUpperCase() + name.slice(1);
}
