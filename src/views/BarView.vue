<script setup lang="ts">
import { computed, onActivated, onMounted, ref, shallowRef, watch, type PropType } from 'vue'
import { t } from '../lib/i18n.ts'
import Icon from '../components/ui/Icon.vue'
import Avatar from '../components/ui/Avatar.vue'
import IconButton from '../components/ui/IconButton.vue'
import BackToTop from '../components/ui/BackToTop.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ThreadCard from '../components/post/ThreadCard.vue'
import BlockedThreads from '../components/post/BlockedThreads.vue'
import LoadMore from '../components/ui/LoadMore.vue'
import ForumInfo from './rails/ForumInfo.vue'
import SwitchForums from './rails/SwitchForums.vue'
import { call, errorMessage } from '../lib/api'
import { commands, type ForumDetail, type ThreadPage } from '../bindings'
import { usePaged } from '../composables/usePaged'
import { cardFromBrief, type ThreadCard as ThreadCardModel } from '../lib/models'
import { formatCount } from '../lib/format'
import {
  forumFreshAfter,
  forumOf,
  isFollowed,
  isSigned,
  isSigning,
  recordingOwner,
  setFollowed,
  signOne,
  touchForum
} from '../stores/library'
import { session } from '../stores/session'
import { activeRoute, otherPane, ws, openThreadCard, threadClick, type Pane, type Route } from '../stores/workspace.ts'
import { openCtx, openModal, toast } from '../stores/ui'
import { isThreadBlocked, settings } from '../stores/settings.ts'

type Sort = 'reply' | 'create' | 'hot' | 'good'
const SORTS = [
  { value: 'reply', label: t('最新回复', 'Latest replies') },
  { value: 'create', label: t('最新发帖', 'New threads') },
  { value: 'hot', label: t('热门', 'Trending') },
  { value: 'good', label: t('精品', 'Featured') }
]
const PAGE_SIZE = 30

const props = defineProps({
  tabId: String,
  route: { type: Object as PropType<Route>, required: true },
  pane: String as PropType<Pane>,
  reload: Number
})

const sort = ref<Sort>('reply')
const detail = shallowRef<ForumDetail | null>(null)
const detailError = ref('')
/** 列表接口按吧名取帖子；路由里只有 fid 时靠吧详情换算出吧名。 */
const name = ref('')

const fid = computed(() => detail.value?.fid ?? props.route.forumId)
const signed = computed(() => fid.value !== undefined && isSigned(fid.value))
const signing = computed(() => fid.value !== undefined && isSigning(fid.value))
const followed = computed(() => fid.value !== undefined && isFollowed(fid.value))

const styleOpts = [
  { value: 'card', icon: 'cards', title: t('卡片视图', 'Card view') },
  { value: 'divider', icon: 'dividerLines', title: t('分隔线列表视图', 'List view with dividers') }
]

const sortModel = computed({
  get: () => sort.value,
  set: async (value: string) => {
    sort.value = value === 'create' || value === 'hot' || value === 'good' ? value : 'reply'
    await reloadList()
  }
})

const {
  items,
  loading,
  error,
  hasMore,
  loaded,
  loadMore,
  reload: reloadList
} = usePaged<ThreadPage, ThreadCardModel, number>({
  head: () => 1,
  fetch: (page) =>
    // 精华不是排序而是筛选：按回复时间排，只取精华
    call(
      commands.getThreads(
        name.value,
        page,
        PAGE_SIZE,
        sort.value === 'hot' ? 'hot' : sort.value === 'create' ? 'create' : 'reply',
        sort.value === 'good'
      )
    ),
  next: (page, cursor) => (page.page.hasMore ? cursor + 1 : null),
  items: (page) =>
    page.threads.map((thread) =>
      cardFromBrief(thread, { id: page.forum.id, name: page.forum.name, avatar: detail.value?.avatar ?? '' })
    ),
  key: (item) => item.id
})

// 第 1 页里带置顶标志的帖子单独排在最前面；同时套用本地屏蔽关键词
const visible = computed(() => items.value.filter((card) => !isThreadBlocked(card.title, card.summary)))
const pinsOpen = ref(false)
const pinned = computed(() => visible.value.filter((card) => card.isTop))
const rules = computed(() => pinned.value.find((card) => /吧规|版规/.test(card.title)))
const readingId = computed(() => {
  if (!ws.split || !props.pane) return
  const route = activeRoute(otherPane(props.pane))
  return route?.view === 'thread' ? route.threadId : undefined
})
const rest = computed(() => visible.value.filter((card) => !card.isTop))

let run = 0
/** 列表上一次拉完的时间；吧里发了新帖后重新显示时据此判断要不要重拉。 */
let loadedAt = 0

/** 进页面 / 刷新：先取吧详情（头像、简介、关注数），再拉帖子列表。 */
async function reset(recordVisit = true): Promise<void> {
  const my = ++run
  const visitOwner = recordVisit ? recordingOwner.value : null
  detail.value = null
  detailError.value = ''
  name.value =
    props.route.forumName ?? (props.route.forumId !== undefined ? (forumOf(props.route.forumId)?.name ?? '') : '')
  try {
    const data = await call(commands.getForumDetail(name.value || null, props.route.forumId ?? null))
    if (my !== run) return
    detail.value = data
    name.value = data.fname
    touchForum({ id: data.fid, name: data.fname, avatar: data.avatar }, visitOwner)
  } catch (err) {
    if (my !== run) return
    detailError.value = errorMessage(err)
  }
  if (name.value) await reloadList()
  if (my === run) loadedAt = Date.now()
}

onMounted(() => void reset())
watch(
  () => props.reload,
  () => void reset()
)
watch(
  () => session.epoch,
  // 切换账号时也会刷新缓存页，不能把之前访问的吧记到新账号。
  () => void reset(false)
)
// 从刚发的新帖（或别的页）回到这个吧页：期间在这个吧发过新帖就重拉，让新帖出现在列表里
onActivated(() => {
  if (loadedAt && detail.value && forumFreshAfter(detail.value.fid, loadedAt)) void reset()
})

const state = computed(() => {
  if (!name.value) return detailError.value ? 'error' : 'loading'
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})
const failed = computed(() => detailError.value || error.value)

/** 签到 / 关注都要登录态：游客点过去直接弹登录框。 */
function needAccount(): boolean {
  if (session.user) return true
  openModal('login')
  return false
}

async function sign() {
  if (!needAccount() || fid.value === undefined || !detail.value) return
  try {
    await signOne(fid.value, detail.value.fname)
    toast(t(`${detail.value.fname} 签到成功`, `Checked in to ${detail.value.fname}`), { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function toggleFollow() {
  if (!needAccount() || !detail.value) return
  const on = !isFollowed(detail.value.fid)
  try {
    await setFollowed({ id: detail.value.fid, name: detail.value.fname, avatar: detail.value.avatar }, on)
    toast(
      on
        ? t(`已关注 ${detail.value.fname}`, `Now following ${detail.value.fname}`)
        : t(`已取消关注 ${detail.value.fname}`, `Unfollowed ${detail.value.fname}`),
      {
        icon: on ? 'checkCircle' : 'info'
      }
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

function more(e: MouseEvent) {
  if (fid.value !== undefined) openCtx('forum', e, { id: fid.value })
}

/** 发新帖：游客先登录。 */
function createThread() {
  if (!needAccount() || !detail.value) return
  openModal('newThread', { forumId: detail.value.fid, forumName: detail.value.fname })
}
</script>

<template>
  <div class="bar" :style="{ '--frgb': 'var(--accent-rgb)' }">
    <div class="bar-hero">
      <div class="page-duo" :class="{ 'has-rail': !settings.rightRailCollapsed }">
        <div class="page-col bar-id">
          <Avatar v-if="detail" class="bar-avatar" :src="detail.avatar" :name="detail.fname" :size="76" :radius="20" />
          <div class="grow">
            <h1>{{ name || t('贴吧', 'Forum') }}</h1>
            <p v-if="detail" class="bar-slogan">{{ detail.slogan || detail.category }}</p>
            <p v-if="detail" class="bar-stats num">
              {{ formatCount(detail.memberNum) }} {{ t('关注', detail.memberNum === 1 ? 'follower' : 'followers') }} ·
              {{ formatCount(detail.postNum) }} {{ t('帖子', detail.postNum === 1 ? 'post' : 'posts') }}
            </p>
          </div>
          <div v-if="detail" class="bar-cta">
            <button
              v-if="settings.labPosting"
              class="btn btn-primary"
              type="button"
              :title="t('在这个吧发新帖', 'Start a thread in this forum')"
              @click="createThread"
            >
              <Icon name="edit" :size="16" />{{ t('发帖', 'Post') }}
            </button>
            <button
              v-if="followed"
              class="btn"
              :class="{ 'btn-success': signed }"
              type="button"
              :disabled="signed || signing"
              @click="sign"
            >
              <Icon :name="signed ? 'checkCircle' : 'signIn'" :size="16" />{{
                signed ? t('今日已签到', 'Checked in') : t('签到', 'Check in')
              }}
            </button>
            <button class="btn" type="button" @click="toggleFollow">
              <Icon :name="followed ? 'check' : 'plus'" :size="16" />{{
                followed ? t('已关注', 'Following') : t('关注', 'Follow')
              }}
            </button>
            <IconButton icon="more" :title="t('更多', 'More')" @click="more" />
          </div>
        </div>
        <aside v-if="!settings.rightRailCollapsed" class="rail-col" />
      </div>
    </div>

    <div class="page">
      <div class="page-duo" :class="{ 'has-rail': !settings.rightRailCollapsed }">
        <div class="page-col">
          <div class="sticky-bar bar-tools">
            <SegmentedControl v-model="sortModel" :options="SORTS" />
            <span class="spacer" />
            <div class="pv-tools">
              <IconButton
                icon="refresh"
                :title="t('刷新帖子列表', 'Refresh threads')"
                :class="{ spin: loading }"
                @click="reset()"
              />
              <SegmentedControl v-model="settings.feedStyle" :options="styleOpts" />
              <IconButton
                class="rail-toggle"
                :icon="settings.rightRailCollapsed ? 'sideOpen' : 'sideClose'"
                :title="
                  settings.rightRailCollapsed
                    ? t('展开右侧栏', 'Show right sidebar')
                    : t('收起右侧栏', 'Hide right sidebar')
                "
                @click="settings.rightRailCollapsed = !settings.rightRailCollapsed"
              />
            </div>
          </div>

          <div v-if="pinned.length > 1" class="pin-tools">
            <button type="button" class="btn btn-sm btn-ghost" :aria-expanded="pinsOpen" @click="pinsOpen = !pinsOpen">
              <Icon name="pinFilled" :size="14" />{{ t('置顶', 'Pinned') }} {{ pinned.length
              }}<Icon :name="pinsOpen ? 'chevronUp' : 'chevronDown'" :size="14" />
            </button>
            <button
              v-if="rules && !pinsOpen"
              type="button"
              class="rule-link"
              :title="rules.title"
              @click="openThreadCard(rules, threadClick($event))"
            >
              {{ rules.title }}
            </button>
          </div>
          <div v-if="pinned.length === 1 || (pinned.length && pinsOpen)" class="pinned">
            <ThreadCard
              v-for="card in pinned"
              :key="card.id"
              :card="card"
              :class="{ 'reading-now': card.id === readingId }"
              :layout="settings.feedStyle"
              :show-forum="false"
              pinned
            />
          </div>
          <div v-if="rest.length" class="sec-head">
            <h2>
              {{
                sort === 'hot'
                  ? t('热门帖子', 'Trending threads')
                  : sort === 'good'
                    ? t('精品帖子', 'Featured threads')
                    : sort === 'create'
                      ? t('最新发帖', 'New threads')
                      : t('最新回复', 'Latest replies')
              }}
            </h2>
          </div>
          <ThreadCard
            v-for="card in rest"
            :key="card.id"
            :card="card"
            :class="{ 'reading-now': card.id === readingId }"
            :layout="settings.feedStyle"
            :show-forum="false"
          />

          <BlockedThreads
            v-if="items.length && !visible.length && !error && !loading"
            :count="items.length"
            :has-more="hasMore"
            @more="loadMore"
          />
          <LoadMore v-else-if="items.length" :state="state" @more="loadMore" @retry="reset()">
            <template #error>{{ error }}</template>
          </LoadMore>
          <div v-else-if="state === 'loading'" class="empty bar-state">
            <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
          </div>
          <div v-else-if="state === 'error'" class="empty bar-state">
            <Icon name="info" :size="28" />
            <b>{{ t('加载失败', 'Could not load') }}</b>
            <span>{{ failed }}</span>
            <button class="btn" type="button" @click="reset()">{{ t('重试', 'Retry') }}</button>
          </div>
          <div v-else-if="detail" class="empty bar-state">
            <Icon name="comment" :size="28" />
            <span>{{ t('这里还没有帖子', 'No threads yet') }}</span>
          </div>
        </div>

        <aside v-if="!settings.rightRailCollapsed" class="rail-col">
          <ForumInfo v-if="detail" :forum="detail" />
          <SwitchForums />
        </aside>
      </div>
      <BackToTop />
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
.bar-id > .bar-avatar {
  box-shadow: var(--shadow-md);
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
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}
.bar-tools {
  flex-wrap: wrap;
}
.bar-tools > .seg {
  max-width: 100%;
  overflow-x: auto;
}
.pin-tools {
  display: flex;
  align-items: center;
  gap: 8px;
}
.rule-link {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--accent);
  font-size: var(--fs-sm);
}
.reading-now {
  background: var(--accent-soft);
  box-shadow: inset 3px 0 var(--accent);
}
.pinned {
  margin-bottom: 4px;
  border-bottom: 1px solid var(--stroke);
}
.bar-state {
  min-height: 260px;
  gap: 10px;
  font-size: var(--fs-sm);
}
.bar-state b {
  font-size: var(--fs-md);
  color: var(--text-1);
}
.bar-state span:not(.spinner) {
  color: var(--text-3);
}
@container pane (max-width: 640px) {
  .bar-hero {
    padding-inline: var(--pane-pad);
  }
  .bar-id {
    flex-wrap: wrap;
  }
  .bar-id > .bar-avatar {
    width: 56px !important;
    height: 56px !important;
    border-radius: 16px !important;
  }
  .bar-id h1 {
    font-size: var(--fs-xl);
  }
  .bar-cta {
    width: 100%;
  }
}
</style>
