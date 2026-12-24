import { useEffect, useState } from "react";
import { useAiSetup } from "../ai/useAiSetup";
import { useSemanticStatus } from "../ai/useSemanticStatus";
import { openPath, openSpotlight } from "../api/commands";
import { onEvent } from "../api/events";
import { Icon } from "../components/Icon";
import Onboarding from "../onboarding/Onboarding";
import { onboarding } from "../onboarding/onboarded";
import SettingsPanel from "../settings/SettingsPanel";
import { useAppInfo } from "../settings/useAppInfo";
import { useSettings } from "../settings/useSettings";
import "../styles/app.css";
import "../styles/onboarding.css";
import { ActivityPage } from "./ActivityPage";
import { LibraryPage } from "./LibraryPage";
import { SearchPage } from "./SearchPage";
import { Sidebar, type View } from "./Sidebar";
import { SystemPage } from "./SystemPage";
import { useActivity } from "./useActivity";
import { useDashboardSearch } from "./useDashboardSearch";
import { useIndex } from "./useIndex";
import { useSystemMetrics } from "./useSystemMetrics";

/** The main window. State lives in the hooks below, so it survives moving
 *  between pages; the pages only show it. */
export default function Dashboard() {
  const [view, setView] = useState<View>("search");
  const index = useIndex();
  const search = useDashboardSearch(index.revision);
  const activity = useActivity();
  const metrics = useSystemMetrics(view === "system");
  const semantic = useSemanticStatus();
  const setup = useAiSetup(semantic.refresh);
  const { info, setAutostart } = useAppInfo();
  const settings = useSettings();
  const [libraryFilter, setLibraryFilter] = useState("");
  const [openError, setOpenError] = useState<string | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [onboardingStep, setOnboardingStep] = useState<number | null>(() => (onboarding.done() ? null : 0));

  function closeOnboarding() {
    onboarding.finish();
    setOnboardingStep(null);
  }

  async function openFile(path: string, pageNumber?: number | null) {
    setOpenError(null);
    try {
      await openPath(path, pageNumber);
    } catch (error) {
      console.error("Open failed", error);
      setOpenError(`Could not open ${path.split(/[\\/]/).pop()}. It may have been moved or deleted.`);
    }
  }

  // The tray menu's Settings item.
  useEffect(() => {
    const unlisten = onEvent("open-settings", () => setShowSettings(true));
    return () => { void unlisten.then(stop => stop()); };
  }, []);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      const isMod = event.ctrlKey || event.metaKey;
      const kCombo = isMod && event.key.toLowerCase() === "k";
      const shiftSpace =
        isMod && event.shiftKey && event.code === "Space";
      if (kCombo || shiftSpace) {
        event.preventDefault();
        void openSpotlight();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  return (
    <div className="app">
      <Sidebar view={view} onNavigate={setView} index={index} settings={settings} semantic={semantic}
        onSettings={() => setShowSettings(true)} onGettingStarted={() => setOnboardingStep(0)} />

      <main className="main">
        {openError ? (
          <div className="toast" role="alert">
            {openError}
            <button type="button" className="icon-button" aria-label="Dismiss" onClick={() => setOpenError(null)}><Icon name="close" /></button>
          </div>
        ) : null}

        {view === "search" ? (
          <SearchPage search={search} index={index} roots={settings.settings?.roots ?? []} semantic={semantic} setup={setup}
            shortcut={info?.shortcut ?? null} onOpen={(path, page) => void openFile(path, page)} />
        ) : view === "library" ? (
          <LibraryPage documents={index.documents} total={index.total} hasMore={index.hasMore} showMore={index.showMore}
            filter={libraryFilter} setFilter={setLibraryFilter} onOpen={path => void openFile(path)} />
        ) : view === "activity" ? (
          <ActivityPage {...activity} />
        ) : (
          <SystemPage {...metrics} />
        )}
      </main>
      {showSettings ? (
        <SettingsPanel
          api={settings}
          status={semantic}
          setup={setup}
          info={info}
          setAutostart={setAutostart}
          onIndex={index.start}
          onClose={() => setShowSettings(false)}
        />
      ) : null}
      {onboardingStep !== null ? (
        <Onboarding
          settings={settings}
          initialStep={onboardingStep}
          documents={index.total}
          indexing={index.indexing}
          indexMessage={index.message}
          indexFraction={index.fraction}
          onIndex={index.start}
          status={semantic}
          setup={setup}
          info={info}
          setAutostart={setAutostart}
          onClose={closeOnboarding}
        />
      ) : null}
    </div>
  );
}
