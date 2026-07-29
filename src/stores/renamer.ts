import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useDebounceFn } from "@vueuse/core";
import type {
  ExecuteResult,
  FileEntry,
  FilePlan,
  Rule,
  TransactionLog,
} from "../types";

/**
 * 重命名全局状态。
 *
 * - `entries`: 原始文件；`rules`: 规则链；`plans`: 当前预览结果（缓存）。
 * - 监听 `rules`（深度）与 `entries`（引用）变化，防抖 300ms 后重新预览。
 */
export const useRenamerStore = defineStore("renamer", () => {
  const entries = ref<FileEntry[]>([]);
  const rules = ref<Rule[]>([]);
  const plans = ref<FilePlan[]>([]);
  const loading = ref(false);
  const history = ref<TransactionLog[]>([]);

  /** 调用后端预览命令，刷新 `plans`。失败时保留旧预览并向上抛出。 */
  async function generatePreview() {
    if (entries.value.length === 0) {
      plans.value = [];
      return;
    }
    try {
      plans.value = await invoke<FilePlan[]>("preview", {
        entries: entries.value,
        rules: rules.value,
      });
    } catch (e) {
      console.error("预览失败:", e);
      throw e;
    }
  }

  // 防抖 300ms 触发预览
  const debouncedPreview = useDebounceFn(generatePreview, 300);

  // 规则深度变化 / 文件列表替换均触发预览
  watch(rules, () => debouncedPreview(), { deep: true });
  watch(entries, () => debouncedPreview());

  /** 加载文件（去重由后端处理），完成后自动触发预览。 */
  async function loadFiles(paths: string[]) {
    if (paths.length === 0) return;
    loading.value = true;
    try {
      entries.value = await invoke<FileEntry[]>("load_files", { paths });
    } finally {
      loading.value = false;
    }
  }

  /** 执行重命名；成功后清空已重命名文件并刷新历史。 */
  async function executeRename() {
    const result = await invoke<ExecuteResult>("execute", {
      plans: plans.value,
      rules: rules.value,
    });
    // 文件已重命名，旧路径失效，清空避免误操作
    entries.value = [];
    plans.value = [];
    await loadHistory();
    return result;
  }

  /** 读取历史事务日志。 */
  async function loadHistory() {
    history.value = await invoke<TransactionLog[]>("load_history");
  }

  /** 撤销指定事务，刷新历史与预览。 */
  async function undoTx(txId: string) {
    const result = await invoke<ExecuteResult>("undo", { tx_id: txId });
    await loadHistory();
    if (entries.value.length > 0) {
      await generatePreview();
    }
    return result;
  }

  /** 删除指定事务的历史日志记录（仅删除日志，不影响已重命名的实际文件）。 */
  async function deleteTx(txId: string) {
    await invoke("delete_history", { tx_id: txId });
    await loadHistory();
  }

  function addRule(rule: Rule) {
    rules.value.push(rule);
  }

  function removeRule(index: number) {
    rules.value.splice(index, 1);
  }

  function moveRule(from: number, to: number) {
    if (from < 0 || from >= rules.value.length) return;
    if (to < 0 || to >= rules.value.length) return;
    const [item] = rules.value.splice(from, 1);
    rules.value.splice(to, 0, item);
  }

  function clearEntries() {
    entries.value = [];
    plans.value = [];
  }

  return {
    entries,
    rules,
    plans,
    loading,
    history,
    loadFiles,
    generatePreview,
    executeRename,
    loadHistory,
    undoTx,
    deleteTx,
    addRule,
    removeRule,
    moveRule,
    clearEntries,
  };
});
