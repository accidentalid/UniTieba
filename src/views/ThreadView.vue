<script setup>
import { ref, reactive, computed, onMounted, onBeforeUnmount, onActivated, onDeactivated, nextTick, watch } from 'vue'
import Icon from '../components/ui/Icon.vue'
import LevelBadge from '../components/ui/LevelBadge.vue'
import MediaGrid from '../components/post/MediaGrid.vue'
import FloorNav from '../components/thread/FloorNav.vue'
import ReplyComposer from '../components/thread/ReplyComposer.vue'
import { forum, thread, ts, recordHistory, toggleFavorite, toggleArchive, addReply } from '../stores/content.js'
import { settings } from '../stores/settings.js'
import { navigate } from '../stores/workspace.js'
import { openModal, openCtx } from '../stores/ui'
import { richText } from '../lib/assets.js'
import { CURRENT_USER } from '../lib/data.js'

const props = defineProps({ tabId: String, route: Object, pane: String, reload: Number })

const root = ref(null)
const composer = ref(null)
const t = computed(() => thread(props.route.threadId))
const f = computed(() => (t.value ? forum(t.value.forumId) : null))
const s = computed(() => (t.value ? ts(t.value.id) : null))

const opOnly = ref(settings.defaultOpOnly)
const reverse = ref(false)
const noImg = ref(false)
const narrative = ref(settings.subpostNarrative)
const expanded = ref({})
const liked = ref({})
const currentFloor = ref(1)
const currentKey = ref('') // key of the floor in view (see the `floors` list)

const floors = computed(() => {
  if (!t.value) return []
  let arr = t.value.floors
  if (opOnly.value) arr = arr.filter((x) => x.isOp)
  const mine = s.value.userReplies.map((r, i) => ({
    key: `me-${i}`,
    floor: null,
    mine: true,
    author: CURRENT_USER.name,
    avatar: CURRENT_USER.avatar,
    level: 9,
    isOp: false,
    time: r.time,
    ip: CURRENT_USER.ip,
    likes: 0,
    text: r.text,
    images: [],
    subposts: [],
    replyTo: r.replyTo
  }))
  arr = [...arr, ...mine]
  if (reverse.value) arr = [...arr].reverse()
  return arr.map((x) => ({ ...x, key: x.key || String(x.floor) }))
})
const numbered = computed(() => t.value.floors.map((x) => x.floor))

recordHistoryOnce()
function recordHistoryOnce() {
  if (t.value) recordHistory(t.value.id)
}

/* ---------- floor geometry + scroll spy (root = pane scroller) ---------- */
/* `geo` feeds the edge navigator: every floor's offset from the top of the
   content, plus the content height and the visible height of the pane. */
const geo = reactive({ tops: {}, contentH: 0, viewH: 0 })
let scroller = null
let spyTimer = 0
let contentObserver = null
let viewObserver = null

function measure() {
  if (!root.value || !scroller) return
  // viewport y of the content origin → offsets stay valid while scrolling
  const origin = scroller.getBoundingClientRect().top - scroller.scrollTop
  const tops = {}
  for (const el of root.value.querySelectorAll('.floor')) tops[el.id.slice(6)] = el.getBoundingClientRect().top - origin
  geo.tops = tops
  geo.contentH = scroller.scrollHeight
  geo.viewH = scroller.clientHeight
}

function runSpy() {
  if (!root.value || !scroller) return
  const base = scroller.getBoundingClientRect().top + 110
  const els = root.value.querySelectorAll('.floor')
  let cur = null
  for (const el of els) {
    if (el.getBoundingClientRect().top <= base) cur = el
    else break
  }
  // above the first floor (thread header in view) the first floor counts as current
  cur = cur || els[0]
  if (cur) {
    currentKey.value = cur.id.slice(6)
    if (cur.dataset.floor) currentFloor.value = Number(cur.dataset.floor)
  }
}
/* timer-throttled on purpose: animation frames stop when the window is hidden */
function onScroll() {
  if (spyTimer) return
  spyTimer = setTimeout(() => {
    spyTimer = 0
    runSpy()
  }, 16)
}

onMounted(() => {
  scroller = root.value.closest('.pane-scroll')
  if (!scroller) return
  scroller.addEventListener('scroll', onScroll, { passive: true })
  // images / fonts / resizing change the layout → re-measure
  contentObserver = new ResizeObserver(measure)
  contentObserver.observe(root.value)
  viewObserver = new ResizeObserver(measure)
  viewObserver.observe(scroller)
  measure()
  runSpy()
  if (props.route.floor) nextTick(() => jumpToFloor(props.route.floor))
})
onActivated(() => {
  measure()
  runSpy()
})
onDeactivated(() => {
  clearTimeout(spyTimer)
  spyTimer = 0
})
onBeforeUnmount(() => {
  scroller && scroller.removeEventListener('scroll', onScroll)
  contentObserver && contentObserver.disconnect()
  viewObserver && viewObserver.disconnect()
})

/* reordering or filtering the floors moves them without changing the height */
watch(floors, () => nextTick(measure))

function jumpTo(key) {
  if (!root.value) return
  const el = [...root.value.querySelectorAll('.floor')].find((x) => x.id === `floor-${key}`)
  if (!el) return
  el.scrollIntoView({ behavior: 'smooth', block: 'start' })
  el.classList.remove('is-target')
  void el.offsetWidth
  el.classList.add('is-target')
  currentKey.value = key
  if (el.dataset.floor) currentFloor.value = Number(el.dataset.floor)
}
function jumpToFloor(n) {
  const el = root.value && root.value.querySelector(`[data-floor="${n}"]`)
  if (el) jumpTo(el.id.slice(6))
}
function toTop() {
  scroller && scroller.scrollTo({ top: 0, behavior: 'smooth' })
}

watch(
  () => props.route.floor,
  (fl) => fl && nextTick(() => jumpToFloor(fl))
)

/* ---------- subposts ---------- */
function chainOf(fl) {
  const all = fl.subposts
  const ids = new Set(all.filter((x) => x.replyToId).map((x) => x.replyToId))
  return all.filter((x) => x.replyToId || ids.has(x.id))
}
function visibleSubs(fl) {
  if (expanded.value[fl.floor]) return fl.subposts
  if (narrative.value) {
    const c = chainOf(fl)
    if (c.length >= 2) return c
  }
  return fl.subposts.slice(0, 3)
}
function openSubs(fl, sp, forceNarrative) {
  openModal('subReply', {
    threadId: t.value.id,
    floor: fl.floor,
    narrative: forceNarrative || (narrative.value && chainOf(fl).length >= 2)
  })
}
function replyTo(fl) {
  composer.value && composer.value.focusWith(fl)
}
function like(fl) {
  const k = fl.key
  liked.value = { ...liked.value, [k]: !liked.value[k] }
}
function onSent() {
  // reveal the freshly added reply at the end of the thread
  nextTick(() => {
    const els = root.value.querySelectorAll('.floor')
    const last = els[els.length - 1]
    if (last) last.scrollIntoView({ behavior: 'smooth', block: 'center' })
  })
}
</script>

<template>
  <div v-if="t && f" ref="root" class="page thread" :style="{ '--frgb': f.accentRgb }">
    <FloorNav
      v-model:op-only="opOnly"
      v-model:reverse="reverse"
      v-model:no-img="noImg"
      :items="floors"
      :geo="geo"
      :current="currentKey"
      :forum="f"
      :total="t.replyCount"
      @jump="(it) => jumpTo(it.key)"
      @top="toTop"
    />
    <div class="page-duo">
      <div class="page-col">
        <a class="th-forum" title="进入贴吧" @click="navigate({ view: 'bar', forumId: f.id })">
          <img :src="f.avatar" alt="" />{{ f.displayName }}<Icon name="chevronRight" :size="13" />
        </a>
        <h1 class="th-title selectable"><span v-if="t.isGood" class="badge badge-good">精</span>{{ t.title }}</h1>
        <div class="th-meta">
          <img class="avatar" :src="t.authorAvatar" alt="" style="width: 40px; height: 40px" />
          <div class="grow">
            <div class="th-author">{{ t.author }} <LevelBadge :level="t.authorLevel" :show-title="false" /></div>
            <div class="th-sub">
              {{ t.time }}<template v-if="settings.showUserId"> · IP {{ t.ip }}</template> ·
              <span class="num">{{ t.views }}</span> 浏览 · <span class="num">{{ t.replyCount }}</span> 回复
            </div>
          </div>
          <button
            class="icon-btn"
            :class="{ 'is-active': s.favoriteAt }"
            type="button"
            :title="s.favoriteAt ? '取消收藏' : '收藏'"
            @click="toggleFavorite(t.id)"
          >
            <Icon :name="s.favoriteAt ? 'favoriteFilled' : 'favorite'" :size="18" />
          </button>
          <button
            class="icon-btn"
            :class="{ 'is-active': s.archivedAt }"
            type="button"
            :title="s.archivedAt ? '删除离线归档' : '离线归档'"
            @click="toggleArchive(t.id)"
          >
            <Icon name="archive" :size="18" />
          </button>
          <button class="icon-btn" type="button" title="分享" @click="openModal('share', { threadId: t.id })">
            <Icon name="share" :size="18" />
          </button>
          <button class="icon-btn" type="button" title="更多" @click="openCtx('thread', $event, { id: t.id })">
            <Icon name="more" :size="18" />
          </button>
        </div>

        <div class="sticky-bar th-tools">
          <button class="chip th-chip" :class="{ 'is-on': opOnly }" type="button" @click="opOnly = !opOnly">
            <Icon name="user" :size="14" />只看楼主
          </button>
          <button class="chip th-chip" :class="{ 'is-on': reverse }" type="button" @click="reverse = !reverse">
            <Icon :name="reverse ? 'sortUp' : 'sortDown'" :size="14" />{{ reverse ? '倒序' : '正序' }}
          </button>
          <button class="chip th-chip" :class="{ 'is-on': noImg }" type="button" @click="noImg = !noImg">
            <Icon name="imageOff" :size="14" />无图
          </button>
          <button
            class="chip th-chip"
            :class="{ 'is-on': narrative }"
            type="button"
            title="高亮楼中楼里的对话叙事线"
            @click="narrative = !narrative"
          >
            <Icon name="spark" :size="14" />叙事线
          </button>
          <span class="spacer" />
          <span class="th-progress num">#{{ currentFloor }} / {{ numbered.length }}</span>
        </div>

        <article
          v-for="fl in floors"
          :id="`floor-${fl.key}`"
          :key="fl.key"
          :data-floor="fl.floor || null"
          class="floor"
          :class="{ 'is-op': fl.isOp, 'is-me': fl.mine }"
        >
          <div class="fl-avatar"><img :src="fl.avatar" alt="" /></div>
          <div class="fl-body">
            <header class="fl-head">
              <span class="fl-author" :class="{ op: fl.isOp }">{{ fl.author }}</span>
              <LevelBadge :level="fl.level" :show-title="false" />
              <span v-if="fl.isOp" class="badge badge-op">楼主</span>
              <span v-if="fl.mine" class="badge badge-new">我</span>
              <span class="fl-num num">#{{ fl.mine ? '新' : fl.floor }}</span>
            </header>
            <div class="fl-sub">
              {{ fl.time }}<template v-if="settings.showUserId"> · IP {{ fl.ip }}</template>
            </div>
            <div v-if="fl.replyTo" class="fl-replyto">
              回复 <b>@{{ fl.replyTo }}</b>
            </div>
            <div class="fl-text selectable" v-html="richText(fl.text)" />
            <MediaGrid v-if="!noImg" class="fl-media" :images="fl.images" />

            <div v-if="fl.subposts.length" class="fl-subposts">
              <button
                v-for="sp in visibleSubs(fl)"
                :key="sp.id"
                class="sp"
                :class="{ 'is-chain': narrative && sp.replyToId }"
                type="button"
                @click="openSubs(fl, sp)"
              >
                <img :src="sp.avatar" alt="" />
                <span class="selectable">
                  <b :class="{ op: sp.isOp }">{{ sp.author }}</b>
                  <span v-if="sp.replyToAuthor" class="to">
                    回复 <b>{{ sp.replyToAuthor }}</b></span
                  >
                  ：{{ sp.text }}
                </span>
              </button>
              <div class="sp-foot">
                <button
                  v-if="fl.subposts.length > 3 && !expanded[fl.floor]"
                  class="sp-more"
                  type="button"
                  @click="expanded[fl.floor] = true"
                >
                  <Icon name="messageThread" :size="14" />展开全部 {{ fl.subposts.length }} 条回复
                </button>
                <button
                  v-if="narrative && chainOf(fl).length >= 2 && !expanded[fl.floor]"
                  class="sp-more"
                  type="button"
                  @click="openSubs(fl, null, true)"
                >
                  <Icon name="spark" :size="14" />只看这条对话
                </button>
              </div>
            </div>

            <footer class="fl-actions">
              <button class="fl-act" :class="{ 'is-on': liked[fl.key] }" type="button" @click="like(fl)">
                <Icon :name="liked[fl.key] ? 'thumbFilled' : 'thumb'" :size="14" /><span class="num">{{
                  fl.likes + (liked[fl.key] ? 1 : 0)
                }}</span>
              </button>
              <button class="fl-act" type="button" @click="replyTo(fl)"><Icon name="reply" :size="14" />回复</button>
              <button v-if="fl.subposts.length" class="fl-act" type="button" @click="openSubs(fl, null)">
                <Icon name="subposts" :size="14" /><span class="num">{{ fl.subposts.length }}</span>
              </button>
            </footer>
          </div>
        </article>

        <div class="th-end">— 已经到底了 —</div>
        <ReplyComposer v-if="settings.enableReply" ref="composer" :thread-id="t.id" :forum="f" @sent="onSent" />
        <div v-else class="th-closed"><Icon name="prohibited" :size="16" />楼主已关闭回复</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* the top spacing lives on the content column, not on the root, so the sticky
   floor navigator sits exactly at the top edge of the pane at any scroll position */
.thread .page-duo {
  padding-top: 42px;
}
.th-forum {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-sm);
  font-weight: 600;
  color: var(--text-2);
  padding: 4px 10px 4px 4px;
  border-radius: var(--radius-pill);
  cursor: pointer;
  margin-left: -4px;
}
.th-forum img {
  width: 20px;
  height: 20px;
  border-radius: 6px;
}
.th-forum:hover {
  background: var(--bg-subtle);
  color: var(--text-1);
}
.th-title {
  margin-top: 10px;
  font-family: var(--font-display);
  font-size: var(--fs-2xl);
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: -0.01em;
}
.th-title .badge {
  margin-right: 8px;
  vertical-align: 5px;
}
.th-meta {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 14px;
}
.grow {
  flex: 1;
  min-width: 0;
}
.th-author {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-sm);
  font-weight: 600;
}
.th-sub {
  margin-top: 1px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.th-tools {
  margin-top: 14px;
  gap: 6px;
}
.th-chip {
  height: 28px;
  background: transparent;
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
  font-size: var(--fs-xs);
}
.th-chip:hover {
  background: var(--bg-subtle);
  color: var(--text-1);
}
.th-chip.is-on {
  background: var(--accent-soft);
  color: var(--accent);
  box-shadow: inset 0 0 0 1px var(--accent-border);
}
.th-progress {
  font-size: var(--fs-xs);
  color: var(--text-3);
  white-space: nowrap;
  flex-shrink: 0;
}
.th-tools {
  flex-wrap: wrap;
}
.fl-body {
  min-width: 0;
}
.fl-replyto {
  margin-top: 6px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.fl-replyto b {
  color: var(--text-2);
  font-weight: 500;
}
.sp-foot {
  display: flex;
  gap: 4px;
  flex-wrap: wrap;
}
.th-end {
  text-align: center;
  color: var(--text-4);
  font-size: var(--fs-xs);
  padding: 20px 0 6px;
}
.th-closed {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 14px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  color: var(--text-3);
  font-size: var(--fs-sm);
}
</style>
