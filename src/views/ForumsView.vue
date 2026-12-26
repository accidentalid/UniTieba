<script setup lang="ts">
/* 贴吧页：我关注的吧、最近访问、吧热榜。关注的吧和签到状态来自登录态；游客只能看热榜。 */
import { computed, onMounted, ref, shallowRef, watch, type PropType } from 'vue'
import Icon from '../components/ui/Icon.vue'
import Avatar from '../components/ui/Avatar.vue'
import BackToTop from '../components/ui/BackToTop.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ForumCard from '../components/post/ForumCard.vue'
import { call, errorMessage } from '../lib/api'
import { commands, type BangForum } from '../bindings'
import { FORUM_BANG_TABS } from '../stores/explore'
import { library, recentForums, signAllWithToast, unsignedForums, type ForumRef } from '../stores/library'
import { session } from '../stores/session'
import { useConfirm } from '../composables/useConfirm'
import { navigate, type Pane, type Route } from '../stores/workspace.ts'
import { openModal } from '../stores/ui'
import { settings } from '../stores/settings.ts'

const props = defineProps({
  tabId: String,
  route: { type: Object as PropType<Route>, required: true },
  pane: String as PropType<Pane>,
  reload: Number
})

const viewOpts = [
  { value: 'grid', icon: 'grid', title: '网格' },
  { value: 'list', icon: 'list', title: '列表' }
]

const accountReady = computed(() => !!session.user && library.followed !== null && library.signed !== null)

/** 关注列表只有 fid，名字和头像从资料库里取。 */
const followed = computed<ForumRef[]>(() =>
  (library.followed ?? []).map((id) => library.forums.get(id) ?? { id, name: String(id), avatar: '' })
)

const unsigned = computed(() => unsignedForums.value)
const { confirming, run: runSignAll } = useConfirm(signAllWithToast)

const collapsed = computed({
  get: () => settings.recentForumsCollapsed,
  set: (value) => (settings.recentForumsCollapsed = value)
})

function login() {
  openModal('login')
}

/* ---------- 吧热榜（游客可读） ---------- */
const bangTab = ref<string>(FORUM_BANG_TABS[0].value)
const hot = shallowRef<BangForum[]>([])
const hotLoading = ref(false)
const hotError = ref('')

async function loadHot(): Promise<void> {
  if (hotLoading.value) return
  hotLoading.value = true
  hotError.value = ''
  try {
    hot.value = await call(commands.getForumBang(bangTab.value))
  } catch (err) {
    hotError.value = errorMessage(err)
  } finally {
    hotLoading.value = false
  }
}

watch(bangTab, () => void loadHot())
onMounted(() => void loadHot())
watch(
  () => props.reload,
  () => void loadHot()
)
</script>

<template>
  <div class="page">
    <div class="page-duo is-wide">
      <div class="page-col">
        <div class="pv-head">
          <div>
            <h1>贴吧</h1>
            <p v-if="session.user" class="pv-sub">
              已关注 {{ followed.length }} 个吧<template v-if="accountReady && unsigned.length">
                · 今日还有 {{ unsigned.length }} 个未签到</template
              >
            </p>
            <p v-else class="pv-sub">关注的吧、签到和等级都要登录后才能看</p>
          </div>
          <div class="pv-tools">
            <button
              v-if="accountReady && unsigned.length"
              class="btn btn-sm"
              :class="{ 'is-confirm': confirming }"
              type="button"
              :title="confirming ? undefined : '给全部关注的吧签到'"
              @click="runSignAll"
            >
              <Icon name="signIn" :size="15" />{{ confirming ? '确认给全部关注的吧签到？' : '一键签到' }}
            </button>
            <SegmentedControl v-model="settings.forumsViewMode" :options="viewOpts" />
          </div>
        </div>

        <template v-if="settings.showRecentForums && recentForums.length">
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
              :title="f.name"
              type="button"
              @click="navigate({ view: 'bar', forumId: f.id })"
            >
              <Avatar :src="f.avatar" :name="f.name" :size="20" :radius="6" />
              <span>{{ f.name }}</span>
            </button>
          </div>
        </template>

        <div class="sec-head">
          <h2>
            我的贴吧 <span class="count-pill">{{ followed.length }}</span>
          </h2>
        </div>
        <div v-if="!session.user" class="empty fv-note">
          <Icon name="user" :size="28" />
          <span>登录后显示关注的吧</span>
          <button class="btn btn-primary btn-sm" type="button" @click="login">登录</button>
        </div>
        <div v-else-if="library.followed === null" class="empty fv-note"><span class="spinner"></span>加载中…</div>
        <div v-else-if="!followed.length" class="empty fv-note">
          <Icon name="info" :size="28" />
          <span>还没有关注任何吧</span>
        </div>
        <div v-else :class="settings.forumsViewMode === 'grid' ? 'fgrid' : 'flist'">
          <ForumCard v-for="f in followed" :key="f.id" :forum="f" />
        </div>

        <div class="sec-head">
          <h2>吧热榜</h2>
          <SegmentedControl v-model="bangTab" :options="[...FORUM_BANG_TABS]" />
        </div>
        <div v-if="hotError" class="empty fv-note">
          <Icon name="info" :size="24" />
          <span>{{ hotError }}</span>
          <button class="btn btn-ghost btn-xs" type="button" @click="loadHot">重试</button>
        </div>
        <div v-else-if="hotLoading && !hot.length" class="empty fv-note"><span class="spinner"></span>加载中…</div>
        <div v-else :class="settings.forumsViewMode === 'grid' ? 'fgrid' : 'flist'">
          <ForumCard
            v-for="f in hot"
            :key="f.id"
            :forum="{ id: f.id, name: f.name, avatar: f.avatar }"
            :members="f.members"
          />
        </div>
      </div>
    </div>
    <BackToTop />
  </div>
</template>

<style scoped>
.pv-head,
.pv-tools,
.sec-head {
  flex-wrap: wrap;
}
.pv-tools {
  max-width: 100%;
}
.is-confirm {
  color: var(--hot);
}
.fv-note {
  padding: 28px 16px;
  gap: 10px;
  font-size: var(--fs-sm);
}
</style>
