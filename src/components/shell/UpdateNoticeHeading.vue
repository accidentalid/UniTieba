<script setup lang="ts">
import type { UpdateCheckResult } from '../../bindings'
import Icon from '../ui/Icon.vue'

defineProps<{ release: UpdateCheckResult; inline?: boolean }>()
defineEmits<{ dismiss: [] }>()
</script>

<template>
  <div class="update-head">
    <span class="update-symbol"><Icon name="arrowUp" :size="18" /></span>
    <div>
      <strong>发现新版本</strong>
      <div class="update-sub">
        <span>{{ release.isPrerelease ? '预览版' : '正式版' }}</span><span
          :title="release.latestVersion ?? undefined"
          >{{ release.latestVersion }}</span
        >
      </div>
    </div>
    <button
      class="icon-btn update-x"
      type="button"
      :title="inline ? '本次启动不再显示' : '收起'"
      :aria-label="inline ? '本次启动不再显示' : '收起更新提醒'"
      @click="$emit('dismiss')"
    >
      <Icon name="closeSm" :size="16" />
    </button>
  </div>
</template>
