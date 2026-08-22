import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  BarElement,
  Tooltip,
  Legend,
  type ChartOptions,
} from "chart.js";
import { Bar } from "react-chartjs-2";
import { useCallback, useEffect, useMemo, useState } from "react";

ChartJS.register(CategoryScale, LinearScale, BarElement, Tooltip, Legend);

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

interface SpeedInfo {
  download_speed: number;
  upload_speed: number;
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

function shortDate(iso: string): string {
  const d = new Date(`${iso}T00:00:00`);
  return `${d.getMonth() + 1}/${d.getDate()}`;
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
  const [speed, setSpeed] = useState<SpeedInfo>({ download_speed: 0, upload_speed: 0 });

  useEffect(() => {
    const un = listen<SpeedInfo>("speed-update", (e) => {
      setSpeed(e.payload);
    });
    return () => {
      un.then((fn) => fn());
    };
  }, []);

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
  const chartData = useMemo(
    () => ({
      labels: chartRows.map((r) => shortDate(r.date)),
      datasets: [
        {
          label: "Downloaded",
          data: chartRows.map((r) => r.downloaded),
          backgroundColor: "#396cd8",
          borderRadius: 4,
          borderSkipped: false,
        },
        {
          label: "Uploaded",
          data: chartRows.map((r) => r.uploaded),
          backgroundColor: "#7c3aed",
          borderRadius: 4,
          borderSkipped: false,
        },
      ],
    }),
    [chartRows]
  );

  const chartOptions = useMemo<ChartOptions<"bar">>(
    () => ({
      responsive: true,
      maintainAspectRatio: false,
      interaction: { mode: "index", intersect: false },
      plugins: {
        legend: { position: "top" },
        tooltip: {
          callbacks: {
            title: (items) => {
              const idx = items[0]?.dataIndex ?? 0;
              return chartRows[idx]?.date ?? "";
            },
            label: (item) =>
              `${item.dataset.label}: ${humanBytes(item.parsed.y ?? 0)}`,
            footer: (items) => {
              const total = items.reduce((sum, item) => sum + (item.parsed.y ?? 0), 0);
              return `Total: ${humanBytes(total)}`;
            },
          },
        },
      },
      scales: {
        x: {
          stacked: true,
          grid: { display: false },
        },
        y: {
          stacked: true,
          beginAtZero: true,
          ticks: { callback: (value) => humanBytes(Number(value)) },
        },
      },
    }),
    [chartRows]
  );

  const todayDownloaded = usage?.today_downloaded ?? 0;
  const todayUploaded = usage?.today_uploaded ?? 0;

  return (
    <div className="dashboard">
      <div className="row">
        <h2>Live Speed</h2>
      </div>
      <div className="row">
        <Card label="↓ Download" value={`${humanBytes(speed.download_speed)}/s`} tone="download" />
        <Card label="↑ Upload" value={`${humanBytes(speed.upload_speed)}/s`} tone="upload" />
      </div>

      <div className="row">
        <h2>Today</h2>
      </div>
      {error && <p className="error">{error}</p>}
      <div className="row">
        <Card label="Downloaded" value={humanBytes(todayDownloaded)} tone="download" />
        <Card label="Uploaded" value={humanBytes(todayUploaded)} tone="upload" />
        <Card label="Total" value={humanBytes(todayDownloaded + todayUploaded)} tone="total" />
      </div>

      <h2>This Week</h2>
      <div className="chart-wrap">
        <div className="chart-canvas">
          <Bar data={chartData} options={chartOptions} />
        </div>
        <p className="chart-note">
          Daily usage for the last 8 days. Hover a bar to see the total for that day.
        </p>
      </div>

      <h2>This Month</h2>
      <div className="row">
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