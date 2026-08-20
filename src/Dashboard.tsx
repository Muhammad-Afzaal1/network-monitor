import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

interface UsageSummary {
  today_downloaded: number;
  today_uploaded: number;

  week_downloaded: number;
  week_uploaded: number;

  month_downloaded: number;
  month_uploaded: number;
}

export default function Dashboard() {
  const [usage, setUsage] = useState<UsageSummary | null>(null);

  useEffect(() => {
    async function loadInitialUsage() {
      const result = await invoke<UsageSummary>("get_usage_summary");

      setUsage(result);
    }

    loadInitialUsage();

    const unlisten = listen<UsageSummary>(
      "usage-updated",
      (event) => {
        setUsage(event.payload);
      }
    );

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  return (
    <div>
      <h2>Today</h2>

      <p>
        Downloaded: {usage?.today_downloaded ?? 0}
      </p>

      <p>
        Uploaded: {usage?.today_uploaded ?? 0}
      </p>

      <h2>This Week</h2>

      <p>
        Downloaded: {usage?.week_downloaded ?? 0}
      </p>

      <p>
        Uploaded: {usage?.week_uploaded ?? 0}
      </p>

      <h2>This Month</h2>

      <p>
        Downloaded: {usage?.month_downloaded ?? 0}
      </p>

      <p>
        Uploaded: {usage?.month_uploaded ?? 0}
      </p>
    </div>
  );
}