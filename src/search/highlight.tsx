// Marking the words of a query in snippets and previews.
import type { ReactNode } from "react";

// Words too common to be worth marking.
const STOP_WORDS = new Set(
  "a about an and are as at be by do for from has have how i in is it its me my no not of on or our so that the this to was we what when where which who why with you your".split(" "),
);

/** The backend marks matched words as ⟦word⟧. */
export function highlightSnippet(snippet: string): ReactNode[] {
  return snippet.split(/⟦(.*?)⟧/s).map((part, i) =>
    i % 2 && !STOP_WORDS.has(part.toLowerCase())
      ? <mark key={i} className="hit-mark">{part}</mark>
      : <span key={i}>{part}</span>,
  );
}

export function highlightPreview(content: string, query: string): ReactNode {
  // Whole words only, in any script, so "art" does not light up "start".
  const tokens = (query.match(/[\p{L}\p{N}_]+/gu) ?? [])
    .filter(token => token.length >= 2 && !STOP_WORDS.has(token.toLowerCase()));
  if (tokens.length === 0) return content;
  const re = new RegExp(`(?<![\\p{L}\\p{N}_])(${tokens.join("|")})(?![\\p{L}\\p{N}_])`, "giu");
  return content.split(re).map((part, i) =>
    i % 2 ? <mark key={i} className="hit-mark">{part}</mark> : <span key={i}>{part}</span>,
  );
}
