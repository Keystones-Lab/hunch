import { appName, formatWhen } from "../lib/format";
import type { ActivityApi } from "./useActivity";

export function ActivityPage({ activity, history }: ActivityApi) {
  return (
    <section className="page">
      <header className="page-head"><div><h2>Activity</h2><p>Windows you used recently. Kept on this PC.</p></div></header>
      <div className="table-wrap">
        <table>
          <thead><tr><th className="col-app">App</th><th>Window</th><th className="col-date">Opened</th></tr></thead>
          <tbody>
            {history.length === 0 ? (
              <tr><td colSpan={3} className="table-empty">Switch to another app and it shows up here.</td></tr>
            ) : history.map((item, index) => (
              <tr key={`${item.started_at}-${index}`}>
                <td className="cell-name" title={item.path || item.application}>{appName(item.application)}</td>
                <td title={item.window_title}>{item.window_title || "Untitled window"}</td>
                <td className="col-date" title={new Date(item.started_at).toLocaleString()}>
                  {index === 0 && activity?.started_at === item.started_at ? "Now" : formatWhen(item.started_at)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
