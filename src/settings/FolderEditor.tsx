import { pickFolder } from "../api/commands";
import type { SettingsApi } from "./useSettings";

function sameFolder(a: string, b: string) {
  return a.replace(/[\\/]+$/, "").toLowerCase() === b.replace(/[\\/]+$/, "").toLowerCase();
}

/** The folders Hunch reads, with Add and Remove. */
export function FolderEditor({ api }: { api: SettingsApi }) {
  const { settings, save } = api;
  if (!settings) return <p className="settings-muted">Reading your settings…</p>;

  async function add() {
    if (!settings) return;
    const folder = await pickFolder();
    if (folder && !settings.roots.some(root => sameFolder(root, folder))) {
      await save({ ...settings, roots: [...settings.roots, folder] });
    }
  }

  return (
    <div className="folder-editor">
      {settings.roots.length === 0 ? (
        <p className="settings-muted">No folders yet. Add one so Hunch has something to read.</p>
      ) : (
        <ul className="folder-list">
          {settings.roots.map(root => (
            <li key={root}>
              <span className="folder-path" title={root}>{root}</span>
              <button
                type="button"
                className="folder-remove"
                aria-label={`Stop reading ${root}`}
                title="Stop reading this folder and forget its files"
                onClick={() => void save({ ...settings, roots: settings.roots.filter(r => r !== root) })}
              >
                Remove
              </button>
            </li>
          ))}
        </ul>
      )}
      <button type="button" className="btn-ghost folder-add" onClick={() => void add()}>
        + Add a folder or drive
      </button>
    </div>
  );
}
