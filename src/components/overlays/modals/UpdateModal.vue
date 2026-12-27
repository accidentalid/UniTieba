<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import type { UpdateCheckResult } from '../../../bindings'
import { openExternal } from '../../../lib/external'
import { closeModal } from '../../../stores/ui'
import { dismissUpdateNotice } from '../../../stores/updates'
import Icon from '../../ui/Icon.vue'
import IconButton from '../../ui/IconButton.vue'

const props = defineProps<{ release: UpdateCheckResult }>()
const dialog = ref<HTMLElement>()
onMounted(() => dialog.value?.focus())

// 发布说明分隔线下是各平台的安装步骤。只展示正文，远端内容按纯文本渲染。
const notes = computed(() =>
  (props.release.notes.split(/^---\s*$/m, 1)[0] ?? '')
    .replace(/^#{1,6} +/gm, '')
    .replace(/\*\*|\x60/g, '')
    .trim()
)

function later() {
  dismissUpdateNotice()
  closeModal()
}
</script>

<template>
  <section
    ref="dialog"
    class="update-dialog"
    role="dialog"
    aria-modal="true"
    aria-labelledby="new-version-title"
    tabindex="-1"
  >
    <div class="update-head">
      <span class="update-symbol"><Icon name="download" :size="19" /></span>
      <div>
        <strong id="new-version-title">UniTieba {{ release.latestVersion }}</strong>
        <div class="update-sub">{{ release.isPrerelease ? '预览版' : '正式版' }} · 更新内容</div>
      </div>
      <IconButton class="update-x" icon="closeSm" title="关闭更新详情" @click="closeModal()" />
    </div>
    <p>{{ notes || '请前往发布页查看本次更新内容。' }}</p>
    <button
      v-if="release.downloadUrl"
      class="btn btn-ghost btn-sm"
      type="button"
      @click="openExternal(release.releaseUrl)"
    >
      查看发布页<Icon name="popOut" :size="14" />
    </button>
    <footer>
      <button class="btn" type="button" @click="later">稍后再说</button>
      <button class="btn btn-primary" type="button" @click="openExternal(release.downloadUrl || release.releaseUrl)">
        <Icon :name="release.downloadUrl ? 'download' : 'popOut'" :size="15" />
        {{ release.downloadUrl ? '下载安装包' : '查看发布页' }}
      </button>
    </footer>
  </section>
</template>

<style scoped>
.update-dialog {
  padding: 23px;
  outline: none;
  overflow: auto;
}
.update-dialog p {
  margin: 16px 0 7px;
  line-height: 1.7;
  font-size: var(--fs-sm);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.update-dialog .update-head strong {
  font-size: var(--fs-lg);
}
.update-dialog footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 22px;
}
.update-dialog .update-symbol {
  width: 38px;
  height: 38px;
  border-radius: var(--radius-md);
}
.update-dialog .update-x {
  top: -10px;
  right: -10px;
}
</style>
