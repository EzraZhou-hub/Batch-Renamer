<script setup lang="ts">
import { ElButton, ElText } from "element-plus";
import { useRenamerStore } from "../stores/renamer";
import { useFilePick } from "../composables/useFilePick";

const store = useRenamerStore();
const { pickFiles, pickDirectory } = useFilePick();
</script>

<template>
  <div class="dropzone-slim">
    <div class="dropzone-slim__row">
      <ElText type="info" size="small">
        文件 {{ store.entries.length }} 项<span v-if="store.loading"> · 加载中…</span>
      </ElText>
      <div class="dropzone-slim__btns">
        <ElButton size="small" @click="pickFiles">文件</ElButton>
        <ElButton size="small" @click="pickDirectory">文件夹</ElButton>
        <ElButton
          v-if="store.entries.length > 0"
          size="small"
          text
          type="info"
          @click="store.clearEntries"
        >
          清空
        </ElButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
.dropzone-slim {
  padding-bottom: 12px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.dropzone-slim__row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.dropzone-slim__btns {
  display: flex;
  gap: 6px;
}
</style>
