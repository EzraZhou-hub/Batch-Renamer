<script setup lang="ts">
import { ElConfigProvider } from "element-plus";
import zhCn from "element-plus/es/locale/lang/zh-cn";
import MainLayout from "./components/MainLayout.vue";
</script>

<template>
  <ElConfigProvider :locale="zhCn">
    <div class="aurora-bg" />
    <div class="app-shell">
      <MainLayout />
    </div>
  </ElConfigProvider>
</template>
