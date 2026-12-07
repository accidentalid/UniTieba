<script setup>
import { computed } from 'vue'
import Icon from '../../ui/Icon.vue'
import { thread, forum } from '../../../stores/content.js'
import { toast } from '../../../stores/ui'

const props = defineProps({ threadId: { type: String, required: true } })
const t = computed(() => thread(props.threadId))
const f = computed(() => (t.value ? forum(t.value.forumId) : null))
const link = computed(() => (t.value ? `https://tieba.baidu.com/p/${t.value.id.replace('t-', 'abc')}` : ''))
</script>

<template>
  <div v-if="t" class="modal-body">
    <div class="card" :style="{ '--frgb': f.accentRgb }">
      <div class="card-top">
        <img :src="f.avatar" alt="" style="width: 28px; height: 28px; border-radius: 8px" />
        <span>{{ f.displayName }}</span>
        <span class="grow" />
        <span class="card-brand"><Icon name="brandChat" :size="14" />贴吧桌面端</span>
      </div>
      <h3>{{ t.title }}</h3>
      <p>{{ t.excerpt }}</p>
      <div class="card-foot">
        <span class="num">{{ t.author }} · {{ t.replyCount }} 回复 · {{ t.views }} 浏览</span>
        <span class="qr" title="二维码（原型占位）"><Icon name="link" :size="18" /></span>
      </div>
    </div>
    <div class="acts">
      <button class="btn" type="button" @click="toast('链接已复制', { icon: 'copy' })">
        <Icon name="link" :size="16" />复制链接
      </button>
      <button class="btn" type="button" @click="toast('图片已保存（原型）', { icon: 'download' })">
        <Icon name="download" :size="16" />保存分享图
      </button>
    </div>
    <div class="link selectable">{{ link }}</div>
  </div>
</template>

<style scoped>
.card {
  padding: 18px 20px 14px;
  border-radius: var(--radius-lg);
  background: linear-gradient(150deg, rgba(var(--frgb), 0.14), rgba(var(--frgb), 0.03) 60%), var(--bg-sunken);
}
.card-top {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: var(--fs-xs);
  font-weight: 600;
  color: var(--text-2);
}
.grow {
  flex: 1;
}
.card-brand {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  color: var(--accent);
}
h3 {
  margin-top: 12px;
  font-size: var(--fs-lg);
  line-height: 1.45;
}
p {
  margin-top: 6px;
  font-size: var(--fs-sm);
  color: var(--text-2);
  line-height: 1.6;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.card-foot {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  margin-top: 14px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.qr {
  width: 36px;
  height: 36px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  background: var(--bg-surface);
  color: var(--text-3);
}
.acts {
  display: flex;
  gap: 8px;
  margin-top: 14px;
}
.link {
  margin-top: 10px;
  font-family: var(--font-mono);
  font-size: var(--fs-xs);
  color: var(--text-3);
  padding: 8px 10px;
  border-radius: var(--radius-sm);
  background: var(--bg-sunken);
}
</style>
