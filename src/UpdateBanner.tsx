import { useEffect, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

function humanBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / Math.pow(1024, i);
  return `${value.toFixed(value < 10 && i > 0 ? 1 : 0)} ${units[i]}`;
}

// The total download size isn't on the `Update` object directly; it lives in
// the parsed `latest.json` under `platforms[<target>].size`.
function extractSize(rawJson: Record<string, unknown>): number {
  const platforms = rawJson["platforms"];
  if (platforms && typeof platforms === "object") {
    let max = 0;
    for (const value of Object.values(platforms as Record<string, unknown>)) {
      if (value && typeof value === "object" && typeof (value as { size?: unknown }).size === "number") {
        max = Math.max(max, (value as { size: number }).size);
      }
    }
    if (max > 0) return max;
  }
  return 0;
}

type Phase = "idle" | "downloading" | "installing";

export default function UpdateBanner() {
  const [update, setUpdate] = useState<Update | null>(null);
  const [phase, setPhase] = useState<Phase>("idle");
  const [downloaded, setDownloaded] = useState(0);
  const [total, setTotal] = useState(0);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;

    const look = () => {
      check()
        .then((u) => {
          if (active && u) {
            setUpdate(u);
            setTotal(extractSize(u.rawJson));
          }
        })
        .catch(() => {
          /* offline or no update available — ignore */
        });
    };

    look();
    // Re-check periodically in case a new release drops while the app is open.
    const timer = window.setInterval(look, 60 * 60 * 1000);

    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);

  if (!update) return null;

  const onUpdate = async () => {
    setError("");
    setPhase("downloading");
    setDownloaded(0);
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          if (event.data.contentLength) setTotal(event.data.contentLength);
        } else if (event.event === "Progress") {
          setDownloaded((d) => d + event.data.chunkLength);
        }
      });
      setPhase("installing");
      await relaunch();
    } catch (e) {
      setPhase("idle");
      setError(String(e));
    }
  };

  const pct = total > 0 ? Math.min(100, (downloaded / total) * 100) : 0;
  const sizeLabel = total > 0 ? humanBytes(total) : "unknown size";

  return (
    <div className="update-banner" role="alert">
      <div className="update-info">
        <span className="update-title">Update available</span>
        <span className="update-meta">
          v{update.version} · {sizeLabel}
          {phase === "downloading" && ` · ${humanBytes(downloaded)} / ${sizeLabel}`}
          {phase === "installing" && " · installing…"}
        </span>
        {error && <span className="update-error">Update failed: {error}</span>}
        {phase === "downloading" && (
          <div className="update-progress">
            <div className="update-progress-bar" style={{ width: `${pct}%` }} />
          </div>
        )}
      </div>
      <button className="update-btn" onClick={onUpdate} disabled={phase !== "idle"}>
        {phase === "idle"
          ? "Update now"
          : phase === "downloading"
            ? "Downloading…"
            : "Installing…"}
      </button>
    </div>
  );
}
