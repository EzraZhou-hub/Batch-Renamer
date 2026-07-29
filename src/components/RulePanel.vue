<script setup lang="ts">
import { ElCard, ElSelect, ElOption, ElInput, ElInputNumber, ElButton, ElText, ElEmpty } from "element-plus";
import { useRenamerStore } from "../stores/renamer";
import type { Rule, RuleType } from "../types";

const store = useRenamerStore();

const typeOptions: Array<{ label: string; value: RuleType }> = [
  { label: "替换 Replace", value: "Replace" },
  { label: "追加日期 AddDate", value: "AddDate" },
  { label: "序号 Sequence", value: "Sequence" },
  { label: "正则 Regex", value: "Regex" },
  { label: "删除字符 RemoveChars", value: "RemoveChars" },
];

const positionOptions = [
  { label: "前缀 prefix", value: "prefix" },
  { label: "后缀 suffix", value: "suffix" },
];

function defaultRule(type: RuleType): Rule {
  switch (type) {
    case "Replace":
      return { type: "Replace", params: { from: "", to: "" } };
    case "AddDate":
      return { type: "AddDate", params: { position: "prefix", format: "%Y%m%d" } };
    case "Sequence":
      return { type: "Sequence", params: { start: 1, width: 3, step: 1 } };
    case "Regex":
      return { type: "Regex", params: { pattern: "", template: "" } };
    case "RemoveChars":
      return { type: "RemoveChars", params: { chars: "" } };
  }
}

function changeType(index: number, type: RuleType) {
  store.rules[index] = defaultRule(type);
}

function addRule() {
  store.addRule(defaultRule("Replace"));
}
</script>

<template>
  <div class="rule-panel">
    <div class="rule-panel__header">
      <ElText class="text-bright" style="font-weight: 600">规则链</ElText>
      <ElButton size="small" type="primary" @click="addRule">+ 添加规则</ElButton>
    </div>

    <ElEmpty v-if="store.rules.length === 0" description="暂无规则，点击「添加规则」" :image-size="60" />

    <div v-else class="rule-panel__list">
      <ElCard v-for="(rule, index) in store.rules" :key="index" shadow="hover" class="rule-card">
        <div class="rule-card__row">
          <ElText type="info" size="small" style="min-width: 22px">{{ index + 1 }}.</ElText>

          <ElSelect
            :model-value="rule.type"
            style="width: 200px"
            @update:model-value="(v) => { if (typeof v === 'string') changeType(index, v as RuleType) }"
          >
            <ElOption v-for="o in typeOptions" :key="o.value" :label="o.label" :value="o.value" />
          </ElSelect>

          <!-- Replace -->
          <template v-if="rule.type === 'Replace'">
            <ElInput
              :model-value="rule.params.from"
              placeholder="查找"
              style="width: 120px"
              @update:model-value="(v) => (rule.params.from = String(v))"
            />
            <ElText type="info">→</ElText>
            <ElInput
              :model-value="rule.params.to"
              placeholder="替换为"
              style="width: 120px"
              @update:model-value="(v) => (rule.params.to = String(v))"
            />
          </template>

          <!-- AddDate -->
          <template v-else-if="rule.type === 'AddDate'">
            <ElSelect
              :model-value="rule.params.position"
              style="width: 130px"
              @update:model-value="(v) => { if (v === 'prefix' || v === 'suffix') rule.params.position = v }"
            >
              <ElOption v-for="o in positionOptions" :key="o.value" :label="o.label" :value="o.value" />
            </ElSelect>
            <ElInput
              :model-value="rule.params.format"
              placeholder="格式 如 %Y%m%d"
              style="width: 160px"
              @update:model-value="(v) => (rule.params.format = String(v))"
            />
          </template>

          <!-- Sequence -->
          <template v-else-if="rule.type === 'Sequence'">
            <ElText type="info">起</ElText>
            <ElInputNumber
              :model-value="rule.params.start"
              :controls="false"
              :min="0"
              style="width: 84px"
              @update:model-value="(v) => (rule.params.start = v ?? 0)"
            />
            <ElText type="info">步长</ElText>
            <ElInputNumber
              :model-value="rule.params.step"
              :controls="false"
              :min="1"
              style="width: 84px"
              @update:model-value="(v) => (rule.params.step = v ?? 1)"
            />
            <ElText type="info">位数</ElText>
            <ElInputNumber
              :model-value="rule.params.width"
              :controls="false"
              :min="1"
              style="width: 84px"
              @update:model-value="(v) => (rule.params.width = v ?? 1)"
            />
          </template>

          <!-- Regex -->
          <template v-else-if="rule.type === 'Regex'">
            <ElInput
              :model-value="rule.params.pattern"
              placeholder="正则 pattern"
              style="width: 150px"
              @update:model-value="(v) => (rule.params.pattern = String(v))"
            />
            <ElText type="info">→</ElText>
            <ElInput
              :model-value="rule.params.template"
              placeholder="模板 $1"
              style="width: 150px"
              @update:model-value="(v) => (rule.params.template = String(v))"
            />
          </template>

          <!-- RemoveChars -->
          <template v-else-if="rule.type === 'RemoveChars'">
            <ElInput
              :model-value="rule.params.chars"
              placeholder="要删除的字符"
              style="width: 200px"
              @update:model-value="(v) => (rule.params.chars = String(v))"
            />
          </template>

          <div class="rule-card__actions">
            <ElButton size="small" text :disabled="index === 0" @click="store.moveRule(index, index - 1)">↑</ElButton>
            <ElButton size="small" text :disabled="index === store.rules.length - 1" @click="store.moveRule(index, index + 1)">↓</ElButton>
            <ElButton size="small" text type="info" @click="store.removeRule(index)">✕</ElButton>
          </div>
        </div>
      </ElCard>
    </div>
  </div>
</template>

<style scoped>
.rule-panel__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 10px;
}
.rule-panel__list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.rule-card__row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}
.rule-card__actions {
  margin-left: auto;
  display: flex;
  gap: 2px;
}
</style>
