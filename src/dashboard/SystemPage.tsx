import { formatBytes, formatGiB } from "../lib/format";
import type { SystemMetrics } from "./useSystemMetrics";

function percent(used: number, total: number): number {
  if (!total) return 0;
  return Math.min(100, (used / total) * 100);
}

function loadTone(value: number): "ok" | "warn" | "crit" {
  if (value >= 90) return "crit";
  if (value >= 80) return "warn";
  return "ok";
}

function Meter({
  label,
  valueLabel,
  value,
}: {
  label: string;
  valueLabel: string;
  value: number;
}) {
  const clamped = Math.min(Math.max(value, 0), 100);
  return (
    <div className="meter">
      <div className="meter-top">
        <span className="meter-label">{label}</span>
        <span className={`meter-value tone-${loadTone(clamped)}`}>{valueLabel}</span>
      </div>
      <div className="meter-track" aria-hidden>
        <div
          className={`meter-fill tone-${loadTone(clamped)}`}
          style={{ width: `${clamped}%` }}
        />
      </div>
    </div>
  );
}

export function SystemPage({ systemInfo, processInfo }: SystemMetrics) {
  const cpu = systemInfo?.cpu_percent ?? 0;
  const ramPct = systemInfo
    ? percent(systemInfo.used_memory, systemInfo.total_memory)
    : 0;
  const diskPct = systemInfo
    ? percent(systemInfo.used_disk, systemInfo.total_disk)
    : 0;

  return (
    <section className="page">
      <header className="page-head"><div><h2>System</h2><p>Updated every two seconds</p></div></header>
      <div className="meters">
        <Meter label="CPU" valueLabel={systemInfo ? `${cpu.toFixed(0)}%` : "—"} value={cpu} />
        <Meter label="Memory" valueLabel={systemInfo ? `${formatGiB(systemInfo.used_memory)} of ${formatGiB(systemInfo.total_memory)}` : "—"} value={ramPct} />
        <Meter label="Disk C:" valueLabel={systemInfo ? `${formatGiB(systemInfo.used_disk)} of ${formatGiB(systemInfo.total_disk)}` : "—"} value={diskPct} />
      </div>
      <div className="table-wrap">
        <table>
          <thead><tr><th>Process</th><th className="col-num">PID</th><th className="col-num">Memory</th><th className="col-num">CPU</th><th className="col-bar" aria-label="CPU share" /></tr></thead>
          <tbody>
            {processInfo.length === 0 ? <tr><td colSpan={5} className="table-empty">Collecting samples…</td></tr> : processInfo.map(item => {
              const share = Math.min(item.cpu_usage, 100);
              return (
                <tr key={item.process_id}>
                  <td className="cell-name" title={item.process_name}>{item.process_name}</td>
                  <td className="col-num">{item.process_id}</td>
                  <td className="col-num">{formatBytes(item.memory_used)}</td>
                  <td className={`col-num tone-${loadTone(share)}`}>{item.cpu_usage.toFixed(1)}%</td>
                  <td className="col-bar"><div className="meter-track"><div className={`meter-fill tone-${loadTone(share)}`} style={{ width: `${share}%` }} /></div></td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </section>
  );
}
