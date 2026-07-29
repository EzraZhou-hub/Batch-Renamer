import { open } from "@tauri-apps/plugin-dialog";
import { useRenamerStore } from "../stores/renamer";

/** 文件 / 文件夹选择（通过 Tauri dialog）。空状态主视觉与侧栏共用。 */
export function useFilePick() {
  const store = useRenamerStore();

  async function pickFiles() {
    const selected = await open({ multiple: true });
    if (selected) void store.loadFiles(selected);
  }

  async function pickDirectory() {
    const selected = await open({ directory: true, multiple: true });
    if (selected) void store.loadFiles(selected);
  }

  return { pickFiles, pickDirectory };
}
