<script setup lang="ts">
import { ElButton, ElText } from "element-plus";
import ParticleField from "./ParticleField.vue";
import { useFilePick } from "../composables/useFilePick";

defineProps<{ dragOver: boolean }>();
const { pickFiles, pickDirectory } = useFilePick();
</script>

<template>
  <div class="empty-hero">
    <ParticleField :active="true" />
    <div class="empty-hero__hint glass glass--strong" :class="{ 'drop-active': dragOver }">
      <ElText class="text-bright" style="font-size: 26px; font-weight: 700">
        批量重命名
      </ElText>
      <ElText type="info" style="font-size: 14px">
        拖放文件 / 文件夹到此处开始
      </ElText>
      <div class="empty-hero__btns">
        <ElButton type="primary" size="large" @click="pickFiles">选择文件</ElButton>
        <ElButton size="large" @click="pickDirectory">选择文件夹</ElButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
.empty-hero {
  position: relative;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}
.empty-hero__hint {
  position: relative;
  z-index: 2;
  padding: 40px 56px;
  display: flex;
  flex-direction: column;
  gap: 18px;
  align-items: center;
  text-align: center;
  transition: box-shadow 0.25s, border-color 0.25s, transform 0.25s;
}
.empty-hero__hint.drop-active {
  transform: scale(1.03);
}
.empty-hero__btns {
  display: flex;
  gap: 12px;
}
</style>
