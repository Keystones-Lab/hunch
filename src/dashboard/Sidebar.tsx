import { SemanticPill } from "../ai/SemanticPill";
import type { SemanticStatus } from "../api/types";
import { Icon, type IconName } from "../components/Icon";
import type { SettingsApi } from "../settings/useSettings";
import type { IndexApi } from "./useIndex";

export type View = "search" | "library" | "activity" | "system";

const VIEWS: { id: View; label: string; icon: IconName }[] = [
  { id: "search", label: "Search", icon: "search" },
  { id: "library", label: "Library", icon: "library" },
  { id: "activity", label: "Activity", icon: "activity" },
  { id: "system", label: "System", icon: "system" },
];

interface Props {
  view: View;
  onNavigate: (view: View) => void;
  index: IndexApi;
  settings: SettingsApi;
  semantic: SemanticStatus;
  onSettings: () => void;
  onGettingStarted: () => void;
}

/** Navigation, and what the index is doing. */
export function Sidebar({ view, onNavigate, index, settings, semantic, onSettings, onGettingStarted }: Props) {
  const roots = settings.settings?.roots ?? [];
  const paused = settings.state.paused;
  const indexStatus = paused
    ? "Paused"
    : index.indexing
      ? index.fraction != null ? `Reading files, ${Math.round(index.fraction * 100)}%` : "Reading files…"
      : settings.state.watching ? "Up to date" : "Ready";

  return (
    <aside className="sidebar">
      <div className="brand">
        <img src="/hunch.svg" alt="" width={22} height={22} />
        <h1>Hunch</h1>
      </div>
      <nav className="nav" aria-label="Main">
        {VIEWS.map(({ id, label, icon }) => (
          <button key={id} type="button" aria-current={view === id ? "page" : undefined}
            className={view === id ? "nav-item is-active" : "nav-item"} onClick={() => onNavigate(id)}>
            <Icon name={icon} />{label}
          </button>
        ))}
      </nav>

      <div className="sidebar-foot">
        {semantic.state !== "ready" ? <SemanticPill status={semantic} onClick={() => onSettings()} /> : null}
        <button type="button" className="nav-item" onClick={() => onGettingStarted()}><Icon name="help" />Getting started</button>
        <button type="button" className="nav-item" onClick={() => onSettings()}><Icon name="settings" />Settings</button>
      </div>

      <section className="index-status" aria-label="Index">
        <div className="index-status-text">
          <strong>{indexStatus}</strong>
          <span title={index.progress?.current_path || index.message || undefined}>
            {index.message ?? `${index.total.toLocaleString()} ${index.total === 1 ? "file" : "files"}, ${roots.length} ${roots.length === 1 ? "folder" : "folders"}`}
          </span>
        </div>
        <button type="button" className="icon-button"
          title={paused ? "Resume indexing" : index.indexing ? "Pause indexing" : "Check for new and changed files"}
          aria-label={paused ? "Resume indexing" : index.indexing ? "Pause indexing" : "Update index"}
          onClick={() => { if (paused || index.indexing) void settings.setPaused(!paused); else void index.start(); }}>
          <Icon name={paused ? "play" : index.indexing ? "pause" : "refresh"} />
        </button>
        {index.indexing ? (
          <div className={index.fraction != null ? "progress" : "progress is-indeterminate"} role="progressbar"
            aria-label="Indexing" aria-valuemin={0} aria-valuemax={100}
            aria-valuenow={index.fraction != null ? Math.round(index.fraction * 100) : undefined}>
            <span style={index.fraction != null ? { width: `${index.fraction * 100}%` } : undefined} />
          </div>
        ) : null}
      </section>
    </aside>
  );
}
