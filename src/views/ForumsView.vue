<script setup lang="ts">
/* 贴吧页：我关注的吧、最近访问、吧热榜。关注的吧和签到状态来自登录态；游客只能看热榜。 */
import { computed, onMounted, ref, shallowRef, watch, type PropType } from 'vue'
import { t } from '../lib/i18n.ts'
import Icon from '../components/ui/Icon.vue'
import Avatar from '../components/ui/Avatar.vue'
import BackToTop from '../components/ui/BackToTop.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ForumCard from '../components/post/ForumCard.vue'
import { call, errorMessage } from '../lib/api'
import { commands, type BangForum } from '../bindings'
import { FORUM_BANG_TABS } from '../stores/explore'
import {
  library,
  recentForums,
  followedForums as followed,
  forumStatusReady,
  signAllWithToast,
  unsignedForums as unsigned
} from '../stores/library.ts'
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
  { value: 'grid', icon: 'grid', title: t('网格', 'Grid') },
  { value: 'list', icon: 'list', title: t('列表', 'List') }
]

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
            <h1>{{ t('贴吧', 'Forums') }}</h1>
            <p v-if="session.user" class="pv-sub">
              {{
                t(
                  `已关注 ${followed.length} 个吧`,
                  `Following ${followed.length} ${followed.length === 1 ? 'forum' : 'forums'}`
                )
              }}<template v-if="forumStatusReady && unsigned.length">
                · {{ t(`今日还有 ${unsigned.length} 个未签到`, `${unsigned.length} left to check in today`) }}</template
              >
            </p>
            <p v-else class="pv-sub">
              {{ t('关注的吧、签到和等级都要登录后才能看', 'Log in to see your forums, check-ins and levels.') }}
            </p>
          </div>
          <div class="pv-tools">
            <button
              v-if="forumStatusReady && unsigned.length"
              class="btn btn-sm"
              :class="{ 'is-confirm': confirming }"
              type="button"
              :title="confirming ? undefined : t('给全部关注的吧签到', 'Check in to all followed forums')"
              @click="runSignAll"
            >
              <Icon name="signIn" :size="15" />{{
                confirming
                  ? t('确认给全部关注的吧签到？', 'Check in to all followed forums?')
                  : t('一键签到', 'Check in to all')
              }}
            </button>
            <SegmentedControl v-model="settings.forumsViewMode" :options="viewOpts" />
          </div>
        </div>

        <template v-if="settings.showRecentForums && recentForums.length">
          <div class="sec-head">
            <h2>{{ t('最近访问', 'Recently visited') }}</h2>
            <button
              class="icon-btn icon-btn-sm"
              type="button"
              :title="collapsed ? t('展开', 'Expand') : t('收起', 'Collapse')"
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
            {{ t('我的贴吧', 'My forums') }} <span class="count-pill">{{ followed.length }}</span>
          </h2>
        </div>
        <div v-if="!session.user" class="empty fv-note">
          <Icon name="user" :size="28" />
          <span>{{ t('登录后显示关注的吧', 'Log in to see the forums you follow.') }}</span>
          <button class="btn btn-primary btn-sm" type="button" @click="login">{{ t('登录', 'Log in') }}</button>
        </div>
        <div v-else-if="library.followed === null" class="empty fv-note">
          <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
        </div>
        <div v-else-if="!followed.length" class="empty fv-note">
          <Icon name="info" :size="28" />
          <span>{{ t('还没有关注任何吧', 'You haven’t followed any forums yet.') }}</span>
        </div>
        <div v-else :class="settings.forumsViewMode === 'grid' ? 'fgrid' : 'flist'">
          <ForumCard v-for="f in followed" :key="f.id" :forum="f" />
        </div>

        <div class="sec-head">
          <h2>{{ t('吧热榜', 'Top forums') }}</h2>
          <SegmentedControl v-model="bangTab" :options="[...FORUM_BANG_TABS]" />
        </div>
        <div v-if="hotError" class="empty fv-note">
          <Icon name="info" :size="24" />
          <span>{{ hotError }}</span>
          <button class="btn btn-ghost btn-xs" type="button" @click="loadHot">{{ t('重试', 'Retry') }}</button>
        </div>
        <div v-else-if="hotLoading && !hot.length" class="empty fv-note">
          <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
        </div>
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
