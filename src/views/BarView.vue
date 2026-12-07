<script setup>
import { computed, ref, onMounted } from 'vue'
import Icon from '../components/ui/Icon.vue'
import LevelBadge from '../components/ui/LevelBadge.vue'
import IconButton from '../components/ui/IconButton.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import PostCard from '../components/post/PostCard.vue'
import ForumInfo from './rails/ForumInfo.vue'
import ForumRules from './rails/ForumRules.vue'
import SwitchForums from './rails/SwitchForums.vue'
import { forum, forumState, threadsOf, signForum, followForum, touchForum } from '../stores/content.js'
import { settings } from '../stores/settings.js'
import { navigate } from '../stores/workspace.js'
import { openModal, openCtx } from '../stores/ui'

const props = defineProps({ tabId: String, route: Object, pane: String })
const f = computed(() => forum(props.route.forumId))
const st = computed(() => forumState(props.route.forumId))
const sort = ref('latest')

const pinned = computed(() => threadsOf(f.value.id).filter((t) => t.isPinned))
const list = computed(() => {
  const arr = threadsOf(f.value.id, { includePinned: false })
  return sort.value === 'hot' ? [...arr].sort((a, b) => b.likes - a.likes) : arr
})

const styleOpts = [
  { value: 'card', icon: 'cards', title: '卡片视图' },
  { value: 'divider', icon: 'dividerLines', title: '分隔线列表视图' }
]

onMounted(() => f.value && touchForum(f.value.id))
</script>

<template>
  <div v-if="f" class="bar" :style="{ '--frgb': f.accentRgb }">
    <div class="bar-hero">
      <div class="page-duo" :class="{ 'has-rail': !settings.rightRailCollapsed }">
        <div class="page-col bar-id">
          <img :src="f.avatar" alt="" draggable="false" />
          <div class="grow">
            <h1>{{ f.displayName }} <LevelBadge :level="f.level" :title="f.title" /></h1>
            <p class="bar-slogan">{{ f.slogan }}</p>
            <p class="bar-stats num">{{ f.members }} 关注 · {{ f.postTotal }} 帖子</p>
          </div>
          <div class="bar-cta">
            <button
              class="btn"
              :class="st.signed && 'btn-success'"
              type="button"
              :disabled="st.signed || st.signing"
              @click="signForum(f.id)"
            >
              <Icon :name="st.signed ? 'checkCircle' : 'signIn'" :size="16" />{{ st.signed ? '今日已签到' : '签到' }}
            </button>
            <button
              class="btn"
              :class="st.followed ? '' : 'btn-primary'"
              type="button"
              @click="followForum(f.id, !st.followed)"
            >
              <Icon :name="st.followed ? 'check' : 'plus'" :size="16" />{{ st.followed ? '已关注' : '关注' }}
            </button>
            <IconButton icon="more" title="更多" @click="openCtx('forum', $event, { id: f.id })" />
          </div>
        </div>
        <aside v-if="!settings.rightRailCollapsed" class="rail-col" />
      </div>
    </div>

    <div class="page">
      <div class="page-duo" :class="{ 'has-rail': !settings.rightRailCollapsed }">
        <div class="page-col">
          <div class="sticky-bar">
            <SegmentedControl
              v-model="sort"
              :options="[
                { value: 'latest', label: '最新' },
                { value: 'hot', label: '热门' }
              ]"
            />
            <span class="spacer" />
            <SegmentedControl v-model="settings.feedStyle" :options="styleOpts" />
            <IconButton
              :icon="settings.rightRailCollapsed ? 'sideOpen' : 'sideClose'"
              :title="settings.rightRailCollapsed ? '展开右侧栏' : '收起右侧栏'"
              @click="settings.rightRailCollapsed = !settings.rightRailCollapsed"
            />
          </div>

          <div v-if="pinned.length" class="pinned">
            <PostCard v-for="t in pinned" :key="t.id" :thread="t" layout="divider" :show-forum="false" pinned />
          </div>
          <div class="sec-head">
            <h2>{{ sort === 'hot' ? '热门帖子' : '最新帖子' }}</h2>
            <span class="muted">{{ list.length }} 篇</span>
          </div>
          <PostCard v-for="t in list" :key="t.id" :thread="t" :layout="settings.feedStyle" :show-forum="false" />
          <div class="end">— 已经到底啦 —</div>
        </div>

        <aside v-if="!settings.rightRailCollapsed" class="rail-col">
          <ForumInfo :forum="f" />
          <ForumRules :forum="f" />
          <SwitchForums />
        </aside>
      </div>
    </div>
  </div>
</template>

<style scoped>
.bar-hero {
  padding: 26px 0 14px;
  background: linear-gradient(180deg, rgba(var(--frgb), 0.17), rgba(var(--frgb), 0));
}
.bar-id {
  display: flex;
  align-items: center;
  gap: 16px;
}
.bar-id > img {
  width: 76px;
  height: 76px;
  border-radius: 20px;
  box-shadow: var(--shadow-md);
  flex-shrink: 0;
}
.grow {
  flex: 1;
  min-width: 0;
}
.bar-id h1 {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 26px;
  font-weight: 700;
  letter-spacing: -0.01em;
  flex-wrap: wrap;
}
.bar-slogan {
  margin-top: 4px;
  font-size: var(--fs-sm);
  color: var(--text-2);
}
.bar-stats {
  margin-top: 6px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.bar-cta {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}
.pinned {
  margin-bottom: 4px;
  border-bottom: 1px solid var(--stroke);
}
.end {
  text-align: center;
  color: var(--text-4);
  font-size: var(--fs-xs);
  padding: 28px 0;
}
@container pane (max-width: 640px) {
  .bar-id {
    flex-wrap: wrap;
  }
  .bar-id > img {
    width: 56px;
    height: 56px;
    border-radius: 16px;
  }
  .bar-id h1 {
    font-size: var(--fs-xl);
  }
  .bar-cta {
    width: 100%;
  }
}
</style>
