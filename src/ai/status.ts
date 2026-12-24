// What the AI search status means, in words.
import type { SemanticStatus } from "../api/types";

export function needsSetup(status: SemanticStatus) {
  return status.state === "unavailable" && status.code === "setup";
}

export function isDownloading(status: SemanticStatus) {
  return status.state === "loading" && status.downloaded != null;
}

export function semanticLabel(status: SemanticStatus) {
  switch (status.state) {
    case "ready":
      return "AI search on";
    case "loading":
      return status.progress != null
        ? `${status.stage ?? "Loading"} ${Math.round(status.progress * 100)}%`
        : "Starting AI search…";
    case "unavailable":
      return needsSetup(status) ? "Turn on AI search" : "Keyword search only";
    default:
      return "Keyword search";
  }
}

export function semanticTitle(status: SemanticStatus) {
  switch (status.state) {
    case "ready":
      return "EmbeddingGemma 2 runs on this PC. Results combine meaning and exact keywords.";
    case "loading":
      return `${status.stage ?? "EmbeddingGemma is starting"}. Keyword results are shown until it is ready.`;
    case "unavailable":
      return needsSetup(status)
        ? "AI search is off. Click to turn it on. Keyword search works in the meantime."
        : `AI search is off: ${status.message ?? "the model could not start"}. Keyword search still works.`;
    default:
      return "Keyword search is on.";
  }
}
