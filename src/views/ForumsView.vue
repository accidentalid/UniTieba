<script setup>
import { computed } from 'vue'
import Icon from '../components/ui/Icon.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ForumCard from '../components/post/ForumCard.vue'
import { FORUMS } from '../lib/data.js'
import { content, unsignedCount, signAll, recentForums } from '../stores/content.js'
import { settings } from '../stores/settings.js'
import { navigate } from '../stores/workspace.js'

defineProps({ tabId: String, route: Object, pane: String })

const viewOpts = [
  { value: 'grid', icon: 'grid', title: '网格' },
  { value: 'list', icon: 'list', title: '列表' }
]
const followed = computed(() => FORUMS.filter((f) => content.forums[f.id].followed))
const collapsed = computed({
  get: () => settings.recentForumsCollapsed,
  set: (v) => (settings.recentForumsCollapsed = v)
})
</script>

<template>
  <div class="page">
    <div class="page-duo">
      <div class="page-col">
        <div class="pv-head">
          <div>
            <h1>贴吧</h1>
            <p class="pv-sub">已关注 {{ followed.length }} 个吧 · 今日还有 {{ unsignedCount }} 个未签到</p>
          </div>
          <div class="pv-tools">
            <button v-if="unsignedCount" class="btn btn-sm" type="button" @click="signAll()">
              <Icon name="signIn" :size="15" />一键签到
            </button>
            <SegmentedControl v-model="settings.forumsViewMode" :options="viewOpts" />
          </div>
        </div>

        <template v-if="settings.showRecentForums">
          <div class="sec-head">
            <h2>最近访问</h2>
            <button
              class="icon-btn icon-btn-sm"
              type="button"
              :title="collapsed ? '展开' : '收起'"
              @click="collapsed = !collapsed"
            >
              <Icon :name="collapsed ? 'chevronDown' : 'chevronUp'" :size="16" />
            </button>
          </div>
          <div v-if="!collapsed" class="recent-strip">
            <button
              v-for="f in recentForums"
              :key="f.id"
              class="recent-item"
              type="button"
              @click="navigate({ view: 'bar', forumId: f.id })"
            >
              <img :src="f.avatar" alt="" draggable="false" />
              <span>{{ f.displayName }}</span>
            </button>
          </div>
        </template>

        <div class="sec-head">
          <h2>
            我的贴吧 <span class="count-pill">{{ followed.length }}</span>
          </h2>
        </div>
        <div :class="settings.forumsViewMode === 'grid' ? 'fgrid' : 'flist'">
          <ForumCard v-for="f in followed" :key="f.id" :forum="f" />
        </div>

        <div class="sec-head">
          <h2>全部贴吧</h2>
          <span class="muted">按热度排序</span>
        </div>
        <div :class="settings.forumsViewMode === 'grid' ? 'fgrid' : 'flist'">
          <ForumCard v-for="f in FORUMS" :key="f.id" :forum="f" />
        </div>
      </div>
    </div>
  </div>
</template>
