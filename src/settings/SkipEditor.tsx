import { useState } from "react";
import type { Settings } from "../api/types";

/** The folders Hunch skips, with a box to add one. */
export function SkipEditor({ settings, save }: { settings: Settings; save: (s: Settings) => Promise<void> }) {
  const [draft, setDraft] = useState("");
  function add() {
    const value = draft.trim();
    if (!value || settings.excludes.some(e => e.toLowerCase() === value.toLowerCase())) return;
    void save({ ...settings, excludes: [...settings.excludes, value] });
    setDraft("");
  }
  return (
    <div className="skip-editor">
      <ul className="skip-list">
        {settings.excludes.map(name => (
          <li key={name}>
            <span>{name}</span>
            <button
              type="button"
              aria-label={`Read ${name} folders again`}
              onClick={() => void save({ ...settings, excludes: settings.excludes.filter(e => e !== name) })}
            >
              ×
            </button>
          </li>
        ))}
      </ul>
      <form className="skip-add" onSubmit={e => { e.preventDefault(); add(); }}>
        <input
          value={draft}
          onChange={e => setDraft(e.target.value)}
          placeholder="A folder name like node_modules, or a path like D:\Games"
          aria-label="Folder to skip"
        />
        <button type="submit" className="btn-ghost" disabled={!draft.trim()}>Skip it</button>
      </form>
    </div>
  );
}
