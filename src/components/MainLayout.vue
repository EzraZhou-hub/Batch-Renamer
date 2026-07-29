<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ElButton, ElDrawer, ElCard, ElEmpty, ElTag, ElText, ElMessage, ElMessageBox } from "element-plus";
import { useRenamerStore } from "../stores/renamer";
import { useFileDrop } from "../composables/useFileDrop";
import DropZone from "./DropZone.vue";
import RulePanel from "./RulePanel.vue";
import PreviewTable from "./PreviewTable.vue";
import EmptyHero from "./EmptyHero.vue";

const store = useRenamerStore();
const { dragOver } = useFileDrop();

const executing = ref(false);
const historyShow = ref(false);
const isEmpty = computed(() => store.entries.length === 0);

onMounted(() => {
  void store.loadHistory();
});

function formatTime(ts: number): string {
  return new Date(ts * 1000).toLocaleString();
}

async function onExecute() {
  if (store.plans.length === 0) return;
  executing.value = true;
  try {
    const res = await store.executeRename();
    if (res.failed > 0) {
      ElMessage.warning(`完成：成功 ${res.success}，失败 ${res.failed}（含冲突/非法项）`);
    } else {
      ElMessage.success(`完成：成功 ${res.success} 项`);
    }
  } catch (e) {
    ElMessage.error(`执行失败：${e}`);
  } finally {
    executing.value = false;
  }
}

async function openHistory() {
  historyShow.value = true;
  await store.loadHistory();
}

async function onUndo(txId: string) {
  try {
    const res = await store.undoTx(txId);
    ElMessage.success(`撤销完成：成功 ${res.success}，失败 ${res.failed}`);
  } catch (e) {
    ElMessage.error(`撤销失败：${e}`);
  }
}

async function onDelete(txId: string) {
  try {
    await ElMessageBox.confirm(
      "删除后将无法通过该记录撤销对应的重命名，确定删除？",
      "删除历史记录",
      { confirmButtonText: "删除", cancelButtonText: "取消", type: "warning" },
    );
  } catch {
    return; // 用户取消
  }
  try {
    await store.deleteTx(txId);
    ElMessage.success("已删除该历史记录");
  } catch (e) {
    ElMessage.error(`删除失败：${e}`);
  }
}
</script>

<template>
  <div class="layout">
    <header class="header glass">
      <ElText class="text-bright" style="font-size: 16px; font-weight: 600">
        批量重命名 · Batch Renamer
      </ElText>
      <div class="header__btns">
        <ElButton
          type="primary"
          :loading="executing"
          :disabled="store.plans.length === 0"
          @click="onExecute"
        >
          执行重命名
        </ElButton>
        <ElButton @click="openHistory">撤销历史</ElButton>
      </div>
    </header>

    <main class="content">
      <Transition name="fade" mode="out-in">
        <EmptyHero v-if="isEmpty" key="empty" :drag-over="dragOver" />
        <div v-else key="loaded" class="content__row">
          <div class="content__left glass">
            <DropZone />
            <RulePanel />
          </div>
          <div class="content__right glass">
            <PreviewTable />
          </div>
        </div>
      </Transition>
    </main>
  </div>

  <ElDrawer v-model="historyShow" title="撤销历史" direction="rtl" size="420px">
    <div class="history-list">
      <ElCard v-for="tx in store.history" :key="tx.id" shadow="never" class="history-card">
        <div class="history-card__row">
          <div>
            <ElText type="info" size="small">{{ formatTime(tx.timestamp) }}</ElText>
            <div>
              <ElText>文件 {{ tx.mapping.length }} 项 · 规则 {{ tx.rules.length }} 条</ElText>
            </div>
          </div>
          <div class="history-card__right">
            <ElTag v-if="tx.undone" size="small" effect="plain" type="info">已撤销</ElTag>
            <ElTag v-else size="small" effect="plain">已执行</ElTag>
            <ElButton size="small" :disabled="tx.undone" @click="onUndo(tx.id)">撤销</ElButton>
            <ElButton size="small" text type="info" @click="onDelete(tx.id)">删除</ElButton>
          </div>
        </div>
      </ElCard>
      <ElEmpty v-if="store.history.length === 0" description="暂无历史记录" />
    </div>
  </ElDrawer>
</template>

<style scoped>
.layout {
  height: 100vh;
  display: flex;
  flex-direction: column;
}
.header {
  height: 56px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 16px;
  border-radius: 0;
}
.header__btns {
  display: flex;
  gap: 8px;
}
.content {
  flex: 1;
  min-height: 0;
  padding: 12px;
  box-sizing: border-box;
}
.content__row {
  height: 100%;
  display: flex;
  gap: 12px;
}
.content__left {
  width: 400px;
  flex-shrink: 0;
  overflow-y: auto;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  box-sizing: border-box;
}
.content__right {
  flex: 1;
  min-width: 0;
  overflow: auto;
  padding: 12px;
  box-sizing: border-box;
}

.history-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.history-card__row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.history-card__right {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

/* 空状态 <-> 加载态 过渡 */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
