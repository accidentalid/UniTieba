<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { computed } from 'vue'
import Icon from '../ui/Icon.vue'
import PaneHost from './PaneHost.vue'
import SplitDivider from './SplitDivider.vue'
import { ws, newTab } from '../../stores/workspace.ts'
import { BRAND } from '../../lib/brand.ts'

// every tab is closable; with none left the stage shows the idle splash
const hasTabs = computed(() => ws.tabs.length > 0)
</script>

<template>
  <main
    class="stage"
    :class="{ 'is-split': ws.split && hasTabs, 'is-empty': !hasTabs }"
    :style="{ '--ratio': ws.ratio }"
  >
    <template v-if="hasTabs">
      <PaneHost pane="left" />
      <SplitDivider />
      <PaneHost pane="right" class="pane-right" />
      <div v-if="ws.drag && !ws.split" class="drop-zone-side" data-pane-drop="right">
        {{ t('松开即在此处开启分屏', 'Drop here to split the view') }}
      </div>
    </template>
    <div v-else class="stage-empty">
      <Icon name="brandChat" :size="46" class="stage-empty-mark" />
      <h1 class="stage-empty-name">{{ BRAND.name }}</h1>
      <p class="stage-empty-slogan">{{ BRAND.slogan }}</p>
      <button
        class="btn btn-sm stage-empty-new"
        type="button"
        :title="t('新建标签页 (Ctrl+T)', 'New tab (Ctrl+T)')"
        @click="newTab()"
      >
        <Icon name="plus" :size="15" />{{ t('新建标签页', 'New tab') }}<span class="kbd">Ctrl T</span>
      </button>
    </div>
  </main>
</template>
