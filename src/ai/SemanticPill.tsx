import type { SemanticStatus } from "../api/types";
import { needsSetup, semanticLabel, semanticTitle } from "./status";

/** Says whether results include AI meaning search. Clickable when there is something to do. */
export function SemanticPill({ status, onClick }: { status: SemanticStatus; onClick?: () => void }) {
  const actionable = onClick && (needsSetup(status) || status.state === "unavailable" || status.state === "loading");
  const className = `semantic-chip is-${status.state}${needsSetup(status) ? " is-setup" : ""}`;
  const body = (
    <>
      {semanticLabel(status)}
    </>
  );
  return actionable ? (
    <button type="button" className={className} title={semanticTitle(status)} onClick={onClick}>
      {body}
    </button>
  ) : (
    <span className={className} title={semanticTitle(status)} role="status">
      {body}
    </span>
  );
}
