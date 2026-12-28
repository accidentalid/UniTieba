<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import type { UpdateCheckResult } from '../../bindings'
import Icon from '../ui/Icon.vue'

defineProps<{ release: UpdateCheckResult; inline?: boolean }>()
defineEmits<{ dismiss: [] }>()
</script>

<template>
  <div class="update-head">
    <span class="update-symbol"><Icon name="arrowUp" :size="18" /></span>
    <div>
      <strong>{{ t('发现新版本', 'New version') }}</strong>
      <div class="update-sub">
        <span>{{ release.isPrerelease ? t('预览版', 'Preview') : t('正式版', 'Stable') }}</span><span
          :title="release.latestVersion ?? undefined"
          >{{ release.latestVersion }}</span
        >
      </div>
    </div>
    <button
      class="icon-btn update-x"
      type="button"
      :title="inline ? t('本次启动不再显示', 'Hide for this session') : t('收起', 'Collapse')"
      :aria-label="
        inline ? t('本次启动不再显示', 'Hide for this session') : t('收起更新提醒', 'Collapse update notice')
      "
      @click="$emit('dismiss')"
    >
      <Icon name="closeSm" :size="16" />
    </button>
  </div>
</template>
