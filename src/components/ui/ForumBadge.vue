<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 吧标识：带描边框的吧头像 + 吧名。信息流卡片右上角（sm）和帖子页头（md）共用。
   头像地址为空或加载失败时退回首字占位，不留裂图。点击行为由使用方挂在根元素上。 */
import { computed, type PropType } from 'vue'
import { forumLabel } from '../../lib/format.ts'
import Avatar from './Avatar.vue'
import Icon from './Icon.vue'
import type { ForumRef } from '../../stores/library.ts'

const props = defineProps({
  forum: { type: Object as PropType<ForumRef>, required: true },
  /** sm：卡片右上角；md：帖子页头。 */
  size: { type: String, default: 'sm' }, // sm | md
  /** 右侧带一个箭头，表示可以点进吧。 */
  arrow: { type: Boolean, default: false }
})

const label = computed(() => forumLabel(props.forum.name))
const iconSize = computed(() => (props.size === 'md' ? 24 : 20))
const iconRadius = computed(() => (props.size === 'md' ? 7 : 6))
</script>

<template>
  <a class="forum-badge" :class="size" :title="t(`进入 ${label}`, `Open ${label}`)">
    <Avatar :src="forum.avatar" :name="forum.name" :size="iconSize" :radius="iconRadius" />
    <span class="fb-name">{{ label }}</span>
    <Icon v-if="arrow" class="fb-arrow" name="chevronRight" :size="13" />
  </a>
</template>

<style scoped>
.forum-badge {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  flex-shrink: 0;
  padding: 3px 9px 3px 3px;
  border-radius: 10px;
  /* 框：一点底色 + 发丝线描边，让吧头像从卡片里跳出来 */
  background: var(--bg-sunken-2);
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  color: var(--text-2);
  white-space: nowrap;
  cursor: pointer;
  transition:
    background var(--dur-1),
    box-shadow var(--dur-1),
    color var(--dur-1);
}
.forum-badge.md {
  gap: 8px;
  padding: 4px 8px 4px 4px;
  border-radius: 12px;
}
.forum-badge:hover {
  background: var(--bg-subtle-hover);
  box-shadow: inset 0 0 0 1px var(--accent-border);
  color: var(--text-1);
}
.fb-name {
  font-size: var(--fs-xs);
  font-weight: 600;
  line-height: 1;
}
.forum-badge.md .fb-name {
  font-size: var(--fs-sm);
}
.fb-arrow {
  color: var(--text-3);
}
</style>
