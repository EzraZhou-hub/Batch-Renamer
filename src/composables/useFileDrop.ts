import { onMounted, onUnmounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useRenamerStore } from "../stores/renamer";

/**
 * 全局文件拖放：封装 Tauri 窗口的 `onDragDropEvent`。
 * 在任意视图（空状态 / 加载态）下挂载即可接收拖入的文件路径。
 */
export function useFileDrop() {
  const dragOver = ref(false);
  const store = useRenamerStore();
  let unlisten: (() => void) | null = null;

  onMounted(async () => {
    const win = getCurrentWindow();
    unlisten = await win.onDragDropEvent((event) => {
      if (event.payload.type === "enter") {
        dragOver.value = true;
      } else if (event.payload.type === "drop") {
        dragOver.value = false;
        void store.loadFiles(event.payload.paths);
      } else if (event.payload.type === "leave") {
        dragOver.value = false;
      }
    });
  });

  onUnmounted(() => {
    unlisten?.();
  });

  return { dragOver };
}
