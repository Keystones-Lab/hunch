import { useEffect, useState } from "react";
import AiSearchCard from "../ai/AiSearchCard";
import type { AiSetup } from "../ai/useAiSetup";
import { onEvent } from "../api/events";
import type { AppInfo, SemanticStatus } from "../api/types";
import { FolderEditor } from "../settings/FolderEditor";
import type { SettingsApi } from "../settings/useSettings";

function Keys({ keys, size = "md" }: { keys: string[]; size?: "md" | "lg" }) {
  return (
    <span className={`keys keys-${size}`}>
      {keys.map((key, i) => (
        <span key={key} className="keys-item">
          {i > 0 ? <span className="keys-plus" aria-hidden>+</span> : null}
          <kbd>{key}</kbd>
        </span>
      ))}
    </span>
  );
}

interface Props {
  initialStep?: number;
  documents: number;
  indexing: boolean;
  indexMessage: string | null;
  indexFraction: number | null;
  onIndex: () => void;
  status: SemanticStatus & { refresh: () => void };
  setup: AiSetup;
  settings: SettingsApi;
  info: AppInfo | null;
  setAutostart: (enabled: boolean) => Promise<void>;
  onClose: () => void;
}

const STEP_COUNT = 4;

export default function Onboarding(props: Props) {
  const { settings, documents, indexing, indexMessage, indexFraction, onIndex, status, setup, info, setAutostart, onClose } = props;
  const [step, setStep] = useState(props.initialStep ?? 0);
  const [autostart, setAutostartChoice] = useState(true);
  const [triedShortcut, setTriedShortcut] = useState(false);
  const shortcut = info?.shortcut ?? null;
  const pasteShortcut = info?.paste_shortcut ?? null;

  useEffect(() => {
    if (step !== 3) return;
    const unlisten = onEvent("spotlight-shown", () => setTriedShortcut(true));
    return () => { void unlisten.then(fn => fn()); };
  }, [step]);

  async function startIndexing() {
    await setAutostart(autostart);
    if (!indexing) onIndex();
    setStep(2);
  }

  return (
    <div className="onboarding" role="dialog" aria-modal="true" aria-labelledby="onboarding-title">
      <div className="onboarding-card">
        <div className="onboarding-top">
          <span className="onboarding-step">Step {step + 1} of {STEP_COUNT}</span>
          {step < 3 ? (
            <button type="button" className="onboarding-skip" onClick={onClose}>Skip setup</button>
          ) : null}
        </div>

        {step === 0 ? (
          <section className="onboarding-body is-welcome">
            <img src="/hunch.svg" alt="" width={44} height={44} className="onboarding-mark" />
            <h2 id="onboarding-title">Welcome to Hunch</h2>
            <p className="onboarding-lead">
              Hunch finds files by what is in them, so you do not need to remember the name.
            </p>
            <ul className="onboarding-points">
              <li><strong>Describe it</strong> "how do I fix a leaking sink" finds the note about a dripping tap.</li>
              <li><strong>Or type exact words</strong> Invoice numbers, error codes and names match character for character.</li>
              <li><strong>It stays on this PC</strong> There is no account, and your files are never uploaded.</li>
            </ul>
            <div className="onboarding-actions">
              <button type="button" className="btn-primary btn-large" onClick={() => setStep(1)}>Get started</button>
            </div>
          </section>
        ) : null}

        {step === 1 ? (
          <section className="onboarding-body">
            <h2 id="onboarding-title">Hunch will read these folders</h2>
            <p className="onboarding-lead">
              It reads the text, pages and slides inside your files, and the words in screenshots and scans,
              to build a private index on this PC. Your files are never moved or changed. After that, Hunch
              watches these folders and keeps up as you add and edit files.
            </p>
            <FolderEditor api={settings} />
            <label className="onboarding-check">
              <input type="checkbox" checked={autostart} onChange={e => setAutostartChoice(e.target.checked)} />
              <span>
                <strong>Start Hunch when I sign in</strong>
                <span>It waits in the notification area, so search is ready the moment you need it.</span>
              </span>
            </label>
            <div className="onboarding-actions">
              <button type="button" className="btn-ghost" onClick={() => setStep(0)}>Back</button>
              <button type="button" className="btn-primary btn-large" onClick={() => void startIndexing()}>
                {documents > 0 ? "Update and continue" : "Start indexing"}
              </button>
            </div>
          </section>
        ) : null}

        {step === 2 ? (
          <section className="onboarding-body">
            <h2 id="onboarding-title">Search by meaning</h2>
            <p className="onboarding-lead">
              Keyword search is ready now. AI search adds understanding: it finds files that talk
              about the same thing in different words, and looks inside photos and recordings.
            </p>
            <AiSearchCard status={status} setup={setup} />
            <div className="onboarding-index">
              <span className={indexing ? "onboarding-dot is-live" : "onboarding-dot"} aria-hidden />
              <span className="onboarding-index-text">
                {indexing ? indexMessage ?? "Reading your files…" : documents > 0 ? `${documents.toLocaleString()} files indexed` : "Indexing will start in a moment"}
              </span>
              {indexing && indexFraction != null ? (
                <span className="onboarding-index-pct">{Math.round(indexFraction * 100)}%</span>
              ) : null}
            </div>
            <div className="onboarding-actions">
              <button type="button" className="btn-ghost" onClick={() => setStep(1)}>Back</button>
              <button type="button" className="btn-primary btn-large" onClick={() => setStep(3)}>
                {status.state === "ready" || status.state === "loading" ? "Continue" : "Continue without AI"}
              </button>
            </div>
          </section>
        ) : null}

        {step === 3 ? (
          <section className="onboarding-body is-shortcut">
            <h2 id="onboarding-title">{triedShortcut ? "That's it." : "Open Hunch from any app"}</h2>
            {shortcut ? (
              <>
                <div className={triedShortcut ? "onboarding-keys is-done" : "onboarding-keys"}>
                  <Keys keys={shortcut} size="lg" />
                </div>
                <p className="onboarding-lead">
                  {triedShortcut
                    ? "Type what you remember, use the arrow keys to pick a result, and press Enter to open it. Esc closes the search."
                    : "Try it now. The search bar opens on top of whatever you are doing, even when Hunch is minimized."}
                </p>
                {pasteShortcut ? (
                  <p className="onboarding-lead">
                    Typing in ChatGPT, Claude or an email? Press <Keys keys={pasteShortcut} /> there instead, find what you need, and Enter pastes it where you were typing.
                  </p>
                ) : null}
              </>
            ) : (
              <p className="onboarding-lead">
                Another app is using Hunch's shortcuts, so open search from the dashboard instead.
              </p>
            )}
            <div className="onboarding-actions">
              <button type="button" className="btn-ghost" onClick={() => setStep(2)}>Back</button>
              <button type="button" className="btn-primary btn-large" onClick={onClose}>
                {triedShortcut || !shortcut ? "Start using Hunch" : "Skip, I'll try it later"}
              </button>
            </div>
          </section>
        ) : null}
      </div>
    </div>
  );
}
