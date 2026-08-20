import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useMemo, useState } from "react";

interface UsageSummary {
  today_downloaded: number;
  today_uploaded: number;

  week_downloaded: number;
  week_uploaded: number;

  month_downloaded: number;
  month_uploaded: number;
}

interface DailyUsage {
  date: string;
  downloaded: number;
  uploaded: number;
  total: number;
}

const DAY_COUNT = 8; // today + previous 7 days

function humanBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / Math.pow(1024, i);
  return `${value.toFixed(value < 10 && i > 0 ? 1 : 0)} ${units[i]}`;
}

function toISODate(d: Date): string {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

function lastNDates(n: number): string[] {
  const now = new Date();
  const out: string[] = [];
  for (let i = n - 1; i >= 0; i--) {
    out.push(toISODate(new Date(now.getFullYear(), now.getMonth(), now.getDate() - i)));
  }
  return out;
}

function weekdayShort(iso: string): string {
  const names = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
  return names[new Date(`${iso}T00:00:00`).getDay()];
}

function Card({ label, value, tone }: { label: string; value: string; tone?: string }) {
  return (
    <div className={`card ${tone ?? ""}`}>
      <div className="card-label">{label}</div>
      <div className="card-value">{value}</div>
    </div>
  );
}

export default function Dashboard() {
  const [usage, setUsage] = useState<UsageSummary | null>(null);
  const [daily, setDaily] = useState<DailyUsage[]>([]);
  const [error, setError] = useState("");

  const refreshAll = useCallback(async () => {
    try {
      const [summary, dailyRows] = await Promise.all([
        invoke<UsageSummary>("get_usage_summary"),
        invoke<DailyUsage[]>("get_daily_usage", { days: DAY_COUNT }),
      ]);
      setUsage(summary);
      setDaily(dailyRows);
      setError("");
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refreshAll();

    const unlisten = listen<UsageSummary>("usage-updated", () => {
      void refreshAll();
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [refreshAll]);

  const dates = useMemo(() => lastNDates(DAY_COUNT), []);
  const dailyMap = useMemo(() => new Map(daily.map((d) => [d.date, d])), [daily]);
  const chartRows = useMemo(
    () =>
      dates.map((iso) => {
        const d = dailyMap.get(iso) ?? { date: iso, downloaded: 0, uploaded: 0, total: 0 };
        return { ...d, total: d.downloaded + d.uploaded };
      }),
    [dates, dailyMap]
  );
  const maxTotal = useMemo(() => Math.max(...chartRows.map((r) => r.total), 1), [chartRows]);

  const todayDownloaded = usage?.today_downloaded ?? 0;
  const todayUploaded = usage?.today_uploaded ?? 0;

  return (
    <div className="dashboard">
      <div className="row">
        <button onClick={() => void refreshAll()}>Refresh</button>
      </div>
      {error && <p className="error">{error}</p>}

      <h2>Today</h2>
      <div className="cards">
        <Card label="Downloaded" value={humanBytes(todayDownloaded)} tone="download" />
        <Card label="Uploaded" value={humanBytes(todayUploaded)} tone="upload" />
        <Card label="Total" value={humanBytes(todayDownloaded + todayUploaded)} tone="total" />
      </div>

      <h2>This Week</h2>
      <div className="chart-wrap">
        <div className="legend">
          <span className="legend-item"><span className="swatch down" />Downloaded</span>
          <span className="legend-item"><span className="swatch up" />Uploaded</span>
        </div>
        <div className="bars" role="img" aria-label="Daily usage for the last 8 days">
          {chartRows.map((row) => {
            const down = (row.downloaded / maxTotal) * 100;
            const up = (row.uploaded / maxTotal) * 100;
            const isToday = row.date === dates[dates.length - 1];
            return (
              <div className="bar-col" key={row.date}>
                <div
                  className="bar-stack"
                  title={`${row.date} — Down ${humanBytes(row.downloaded)}, Up ${humanBytes(row.uploaded)}`}
                >
                  {up > 0 && <div className="bar-up" style={{ height: `${up}%` }} />}
                  {down > 0 && <div className="bar-down" style={{ height: `${down}%` }} />}
                </div>
                <span className={`bar-day-label${isToday ? " today" : ""}`}>
                  {isToday ? "Today" : weekdayShort(row.date)}
                </span>
              </div>
            );
          })}
        </div>
      </div>

      <h2>This Month</h2>
      <div className="cards">
        <Card label="Downloaded" value={humanBytes(usage?.month_downloaded ?? 0)} tone="download" />
        <Card label="Uploaded" value={humanBytes(usage?.month_uploaded ?? 0)} tone="upload" />
        <Card
          label="Total"
          value={humanBytes((usage?.month_downloaded ?? 0) + (usage?.month_uploaded ?? 0))}
          tone="total"
        />
      </div>
    </div>
  );
}