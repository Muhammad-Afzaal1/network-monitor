
import { check } from "@tauri-apps/plugin-updater";

export async function checkForUpdates() {
  try {
    const update = await check();

    if (!update) {
      return null;
    }

    console.log(`Update available: ${update.version}`);

    return update;
  } catch (error) {
    console.error("Failed to check for updates:", error);
    return null;
  }
}