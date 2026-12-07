<script setup>
import { computed, watch } from 'vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import IconButton from '../components/ui/IconButton.vue'
import PostCard from '../components/post/PostCard.vue'
import HotTopics from './rails/HotTopics.vue'
import RecentForums from './rails/RecentForums.vue'
import HotBoard from './rails/HotBoard.vue'
import { navigate } from '../stores/workspace.js'
import { feed, refreshFeed } from '../stores/content.js'
import { settings } from '../stores/settings.js'
import { HOME_CHANNELS } from '../lib/data.js'

const props = defineProps({ tabId: String, route: Object, pane: String, reload: Number })

const channel = computed({
  get: () => props.route.channel || 'following',
  set: (v) => navigate({ ...props.route, channel: v }, { tabId: props.tabId, replace: true })
})
const list = computed(() => feed(channel.value))
watch(
  () => props.reload,
  () => refreshFeed()
)

const styleOpts = [
  { value: 'card', icon: 'cards', title: '卡片视图' },
  { value: 'divider', icon: 'dividerLines', title: '分隔线列表视图' }
]
</script>

<template>
  <div class="page">
    <div class="page-duo" :class="{ 'has-rail': !settings.rightRailCollapsed }">
      <div class="page-col">
        <div class="pv-head home-head">
          <SegmentedControl v-model="channel" :options="HOME_CHANNELS" />
          <div class="pv-tools">
            <SegmentedControl v-model="settings.feedStyle" :options="styleOpts" />
            <IconButton
              :icon="settings.rightRailCollapsed ? 'sideOpen' : 'sideClose'"
              :title="settings.rightRailCollapsed ? '展开右侧栏' : '收起右侧栏'"
              @click="settings.rightRailCollapsed = !settings.rightRailCollapsed"
            />
          </div>
        </div>
        <PostCard v-for="t in list" :key="t.id" :thread="t" :layout="settings.feedStyle" />
        <div class="end">— 已经到底啦 —</div>
      </div>
      <aside v-if="!settings.rightRailCollapsed" class="rail-col">
        <RecentForums />
        <HotTopics />
        <HotBoard />
      </aside>
    </div>
  </div>
</template>

<style scoped>
.home-head {
  align-items: center;
  padding-bottom: 14px;
}
.end {
  text-align: center;
  color: var(--text-4);
  font-size: var(--fs-xs);
  padding: 28px 0;
}
</style>
