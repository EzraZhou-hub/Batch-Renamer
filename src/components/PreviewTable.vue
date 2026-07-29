<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { ElTable, ElTableColumn, ElTag, ElText, ElPagination } from "element-plus";
import { useRenamerStore } from "../stores/renamer";

const store = useRenamerStore();
const currentPage = ref(1);
const pageSize = 50;

const pagedPlans = computed(() => {
  const start = (currentPage.value - 1) * pageSize;
  return store.plans.slice(start, start + pageSize);
});

const summary = computed(() => {
  const total = store.plans.length;
  const abnormal = store.plans.filter((p) => p.conflict || !p.valid).length;
  return { total, ok: total - abnormal, abnormal };
});

// 文件列表变化时回到第一页
watch(
  () => store.plans.length,
  () => {
    currentPage.value = 1;
  },
);

// EP 表格行类型为 DefaultRow，此处按 any 访问动态字段。
function statusOf(row: any): { text: string; cls: string } {
  if (!row.valid) return { text: "⚠ 非法字符", cls: "tag-warn" };
  if (row.conflict) return { text: "⚠ 冲突", cls: "tag-warn" };
  return { text: "正常", cls: "tag-ok" };
}
</script>

<template>
  <div class="preview-table">
    <div class="preview-table__header">
      <ElText class="text-bright" style="font-weight: 600">预览</ElText>
      <ElText type="info" size="small">
        共 {{ summary.total }} 项 · 正常 {{ summary.ok }} · 异常 {{ summary.abnormal }}
      </ElText>
    </div>

    <ElTable :data="pagedPlans" size="small" :max-height="420" style="width: 100%">
      <ElTableColumn label="原文件名" min-width="180">
        <template #default="{ row }">
          <span :title="row.entry.path">{{ row.entry.name }}</span>
        </template>
      </ElTableColumn>
      <ElTableColumn label="新文件名" min-width="180">
        <template #default="{ row }">
          <span style="font-weight: 600">{{ row.new_name }}</span>
        </template>
      </ElTableColumn>
      <ElTableColumn label="状态" width="120">
        <template #default="{ row }">
          <ElTag effect="plain" size="small" :class="statusOf(row).cls">
            {{ statusOf(row).text }}
          </ElTag>
        </template>
      </ElTableColumn>
    </ElTable>

    <div v-if="store.plans.length > pageSize" class="preview-table__footer">
      <ElPagination
        v-model:current-page="currentPage"
        :page-size="pageSize"
        :total="store.plans.length"
        layout="prev, pager, next"
        small
        background
      />
    </div>
  </div>
</template>

<style scoped>
.preview-table {
  display: flex;
  flex-direction: column;
  gap: 8px;
  height: 100%;
}
.preview-table__header {
  display: flex;
  align-items: center;
  gap: 12px;
}
.preview-table__footer {
  display: flex;
  justify-content: flex-end;
  padding-top: 4px;
}
</style>
