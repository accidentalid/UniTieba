<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount, onActivated, onDeactivated, nextTick, watch } from 'vue'
import Icon from '../components/ui/Icon.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ToggleSwitch from '../components/ui/ToggleSwitch.vue'
import { settings, resetSettings } from '../stores/settings.js'
import { openModal, toast } from '../stores/ui'
import { content, archives, toggleArchive, clearHistory, toggleBlockKeyword } from '../stores/content.js'
import { ACCENT_PRESETS } from '../lib/data.js'

const props = defineProps<{
  tabId?: string
  route: { section?: string; [key: string]: unknown }
  pane?: string
}>()

const sections = [
  { id: 'appearance', label: '外观', icon: 'palette' },
  { id: 'browse', label: '浏览与互动', icon: 'sliders' },
  { id: 'block', label: '屏蔽规则', icon: 'shieldOff' },
  { id: 'storage', label: '存储与归档', icon: 'hardDrive' },
  { id: 'hotkeys', label: '快捷键', icon: 'keyboard' },
  { id: 'about', label: '关于', icon: 'info' }
]
const active = ref(props.route.section || 'appearance')
const root = ref<HTMLElement | null>(null)
let scroller: Element | null = null
let io: IntersectionObserver | null = null

function go(id: string) {
  active.value = id
  const el = root.value?.querySelector(`#set-${id}`)
  if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' })
}
function spy() {
  if (!root.value) return
  io = new IntersectionObserver(
    (entries) => {
      const visible = entries
        .filter((e) => e.isIntersecting)
        .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top)
      if (visible[0]) active.value = visible[0].target.id.replace('set-', '')
    },
    { root: scroller, rootMargin: '-10% 0px -70% 0px' }
  )
  for (const el of root.value.querySelectorAll('.set-sec')) io.observe(el)
}
onMounted(() => {
  scroller = root.value?.closest('.pane-scroll') ?? null
  spy()
  const id = props.route.section
  if (id) nextTick(() => go(id))
})
onActivated(() => {
  if (io) spy()
})
onDeactivated(() => {
  io?.disconnect()
})
onBeforeUnmount(() => {
  io?.disconnect()
})
watch(
  () => props.route.section,
  (id) => {
    if (id) go(id)
  }
)

const themeOpts = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'system', label: '跟随系统' }
]
const shellOpts = [
  { value: 'layered', label: '分层' },
  { value: 'flat', label: '一体' }
]
const feedOpts = [
  { value: 'card', icon: 'cards', label: '卡片' },
  { value: 'divider', icon: 'dividerLines', label: '分隔线' }
]
const widthOpts = [
  { value: 'compact', label: '紧凑' },
  { value: 'medium', label: '适中' },
  { value: 'wide', label: '宽松' }
]
const fontOpts = [
  { value: 'small', label: '小' },
  { value: 'medium', label: '中' },
  { value: 'large', label: '大' }
]
const gridOpts = [
  { value: 'grid', icon: 'grid', label: '网格' },
  { value: 'list', icon: 'list', label: '单列' }
]

const dark = computed(() => settings.theme === 'dark')
const kw = ref('')
function addKw() {
  toggleBlockKeyword(kw.value)
  kw.value = ''
}
function doReset() {
  resetSettings()
  toast('设置已恢复默认', { icon: 'reset' })
}
</script>

<template>
  <div ref="root" class="page">
    <div class="layout">
      <nav class="set-nav">
        <button
          v-for="s in sections"
          :key="s.id"
          class="set-nav-item"
          :class="{ 'is-on': active === s.id }"
          type="button"
          @click="go(s.id)"
        >
          <Icon :name="s.icon" :size="16" />{{ s.label }}
        </button>
      </nav>

      <div class="set-body">
        <div class="pv-head">
          <div>
            <h1>设置</h1>
            <p class="pv-sub">所有设置即时生效并保存在本地</p>
          </div>
        </div>

        <section :id="'set-appearance'" class="set-sec">
          <h2>外观</h2>
          <div class="set-group">
            <div class="set-row">
              <div class="grow"><b>主题</b><small>深色模式按官方规范降低了强调色饱和度</small></div>
              <SegmentedControl v-model="settings.theme" :options="themeOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>强调色</b><small>用于按钮、选中态与焦点指示；贴吧主题色只出现在吧头部的柔和底色上</small>
              </div>
              <div class="swatches">
                <button
                  v-for="p in ACCENT_PRESETS"
                  :key="p.id"
                  class="sw"
                  :class="{ 'is-on': settings.accentPreset === p.id }"
                  type="button"
                  :title="p.name"
                  :style="{ '--c': dark ? p.darkRgb : p.rgb }"
                  @click="settings.accentPreset = p.id"
                />
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>窗口材质</b
                ><small>分层：标题栏带浅灰材质、内容层为白色圆角面板；一体：全部同色，仅靠发丝线分隔</small>
              </div>
              <SegmentedControl v-model="settings.shell" :options="shellOpts" />
            </div>
            <div class="set-row">
              <div class="grow"><b>信息流样式</b><small>卡片带描边与间距；分隔线列表更紧凑、更像传统论坛</small></div>
              <SegmentedControl v-model="settings.feedStyle" :options="feedOpts" />
            </div>
            <div class="set-row">
              <div class="grow"><b>阅读宽度</b><small>帖子正文列的最大宽度，右侧辅助栏会随窗格宽度自动隐藏</small></div>
              <SegmentedControl v-model="settings.readingWidth" :options="widthOpts" />
            </div>
            <div class="set-row">
              <div class="grow"><b>字号</b><small>影响正文与标题的排版尺度</small></div>
              <SegmentedControl v-model="settings.fontSize" :options="fontOpts" />
            </div>
            <div class="set-row">
              <div class="grow"><b>侧栏显示集锦</b><small>在左侧导航栏中显示最近 4 个集锦</small></div>
              <ToggleSwitch v-model="settings.showNavCollections" />
            </div>
          </div>
        </section>

        <section id="set-browse" class="set-sec">
          <h2>浏览与互动</h2>
          <div class="set-group">
            <div class="set-row">
              <div class="grow"><b>显示用户 ID 与 IP 属地</b></div>
              <ToggleSwitch v-model="settings.showUserId" />
            </div>
            <div class="set-row">
              <div class="grow"><b>默认只看楼主</b><small>打开帖子时先只显示楼主楼层</small></div>
              <ToggleSwitch v-model="settings.defaultOpOnly" />
            </div>
            <div class="set-row">
              <div class="grow"><b>无图模式</b><small>省流量：不加载任何图片与头像</small></div>
              <ToggleSwitch v-model="settings.noImageMode" />
            </div>
            <div class="set-row">
              <div class="grow"><b>悬停预览大图</b><small>鼠标停在帖子上时浮层展示原图</small></div>
              <ToggleSwitch v-model="settings.hoverImagePreview" />
            </div>
            <div class="set-row">
              <div class="grow"><b>图片排列</b><small>网格：多图并排；单列：每张图独占一行</small></div>
              <SegmentedControl v-model="settings.imageGridMode" :options="gridOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>楼中楼叙事线</b><small>高亮楼中楼里互相回复的对话链，并提供「只看这条对话」</small>
              </div>
              <ToggleSwitch v-model="settings.subpostNarrative" />
            </div>
            <div class="set-row">
              <div class="grow"><b>允许回复</b><small>关闭后所有帖子隐藏回复框</small></div>
              <ToggleSwitch v-model="settings.enableReply" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>在新标签页打开帖子</b
                ><small>关闭时点击帖子在当前标签页内打开（可后退）；分屏时另一侧为阅读窗格则自动联动</small>
              </div>
              <ToggleSwitch v-model="settings.openThreadsInNewTab" />
            </div>
            <div class="set-row">
              <div class="grow"><b>无痕模式</b><small>不记录浏览历史</small></div>
              <ToggleSwitch v-model="settings.incognito" />
            </div>
            <div class="set-row">
              <div class="grow"><b>免打扰</b><small>不显示通知红点与横幅</small></div>
              <ToggleSwitch v-model="settings.dnd" />
            </div>
          </div>
        </section>

        <section id="set-block" class="set-sec">
          <h2>屏蔽规则</h2>
          <div class="set-group">
            <div class="set-row column">
              <div><b>屏蔽关键词</b><small>标题或正文包含这些词的帖子不会出现在信息流与搜索结果中</small></div>
              <div class="kw">
                <span v-for="k in content.blockKeywords" :key="k" class="chip kw-chip">
                  {{ k }}
                  <button class="kw-x" type="button" title="移除" @click="toggleBlockKeyword(k)">
                    <Icon name="closeSm" :size="12" />
                  </button>
                </span>
              </div>
              <form class="kw-form" @submit.prevent="addKw">
                <div class="input grow">
                  <Icon name="plus" :size="16" /><input v-model="kw" placeholder="添加关键词，回车确认" />
                </div>
                <button class="btn btn-sm" type="submit" :disabled="!kw.trim()">添加</button>
              </form>
            </div>
          </div>
        </section>

        <section id="set-storage" class="set-sec">
          <h2>存储与归档</h2>
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>离线归档</b><small>归档的帖子会缓存全部楼层与图片，共 {{ archives.length }} 篇</small>
              </div>
              <button class="btn btn-sm" type="button" @click="toast('缓存已清理（原型）', { icon: 'delete' })">
                清理缓存 128 MB
              </button>
            </div>
            <div v-for="a in archives" :key="a.thread.id" class="set-row">
              <div class="grow">
                <b class="ellipsis">{{ a.thread.title }}</b><small>{{ a.archivedAt }} · {{ a.size }}</small>
              </div>
              <button class="btn btn-xs" type="button" @click="toggleArchive(a.thread.id)">删除</button>
            </div>
            <div class="set-row">
              <div class="grow"><b>浏览历史</b><small>记录最近 50 篇看过的帖子，仅保存在本地</small></div>
              <button class="btn btn-sm" type="button" @click="clearHistory()">清空历史</button>
            </div>
          </div>
        </section>

        <section id="set-hotkeys" class="set-sec">
          <h2>快捷键</h2>
          <div class="set-group">
            <div class="set-row">
              <div class="grow"><b>键盘快捷键</b><small>标签页、分屏、导航与搜索的快捷键一览</small></div>
              <button class="btn btn-sm" type="button" @click="openModal('hotkeys')">
                <Icon name="keyboard" :size="15" />查看全部
              </button>
            </div>
            <div class="set-row">
              <div class="grow"><b>分屏</b></div>
              <span class="kbd">Ctrl</span><span class="kbd">\</span>
            </div>
            <div class="set-row">
              <div class="grow"><b>后退 / 前进</b></div>
              <span class="kbd">Alt</span><span class="kbd">←</span><span class="kbd">→</span>
            </div>
            <div class="set-row">
              <div class="grow"><b>聚焦搜索</b></div>
              <span class="kbd">Ctrl</span><span class="kbd">K</span>
            </div>
          </div>
        </section>

        <section id="set-about" class="set-sec">
          <h2>关于</h2>
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>贴吧桌面端 · 交互原型</b><small>v2.0.0 · Vue 3 + Vite，正式版计划使用 Tauri 2 封装</small>
              </div>
              <span class="badge badge-op">原型</span>
            </div>
            <div class="set-row">
              <div class="grow"><b>图标</b><small>Microsoft Fluent UI System Icons（官方图标集，零手绘）</small></div>
            </div>
            <div class="set-row">
              <div class="grow"><b>恢复默认设置</b><small>清除所有本地偏好（不包含收藏与归档）</small></div>
              <button class="btn btn-sm" type="button" @click="doReset">
                <Icon name="reset" :size="15" />恢复默认
              </button>
            </div>
          </div>
        </section>
      </div>
    </div>
  </div>
</template>

<style scoped>
.layout {
  display: grid;
  grid-template-columns: 168px minmax(0, 1fr);
  gap: 36px;
  padding-top: 24px;
  align-items: start;
}
.set-nav {
  position: sticky;
  top: 16px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.set-nav-item {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 34px;
  padding: 0 10px;
  border-radius: var(--radius-sm);
  font-size: var(--fs-sm);
  color: var(--text-2);
  text-align: left;
}
.set-nav-item:hover {
  background: var(--bg-subtle-hover);
  color: var(--text-1);
}
.set-nav-item.is-on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}
.set-body {
  min-width: 0;
  padding-bottom: 40px;
}
.set-body .pv-head {
  padding-top: 0;
  padding-bottom: 6px;
}
.set-sec {
  scroll-margin-top: 12px;
}
.set-sec h2 {
  margin: 18px 0 8px;
  font-size: var(--fs-md);
  font-weight: 600;
}
.set-group {
  padding: 4px 18px;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  box-shadow: 0 0 0 1px var(--stroke);
}
.set-row {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 13px 0;
  border-top: 1px solid var(--stroke);
}
.set-row:first-child {
  border-top: 0;
}
.set-row.column {
  flex-direction: column;
  align-items: stretch;
  gap: 10px;
}
.set-row b {
  display: block;
  font-size: var(--fs-sm);
  font-weight: 600;
}
.set-row small {
  display: block;
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
  line-height: 1.5;
}
.grow {
  flex: 1;
  min-width: 0;
}
.ellipsis {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.swatches {
  display: flex;
  gap: 8px;
  flex-shrink: 0;
}
.sw {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: rgb(var(--c));
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.08);
  transition:
    transform var(--dur-1),
    box-shadow var(--dur-1);
}
.sw:hover {
  transform: scale(1.08);
}
.sw.is-on {
  box-shadow:
    0 0 0 2px var(--bg-surface),
    0 0 0 4px rgb(var(--c));
}
.kw {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.kw-chip {
  height: 26px;
  gap: 4px;
}
.kw-x {
  display: grid;
  place-items: center;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  color: var(--text-3);
}
.kw-x:hover {
  background: var(--bg-active);
  color: var(--text-1);
}
.kw-form {
  display: flex;
  gap: 8px;
}
@container pane (max-width: 760px) {
  .layout {
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  .set-nav {
    position: static;
    flex-direction: row;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .set-nav-item {
    flex-shrink: 0;
  }
  .set-row {
    flex-wrap: wrap;
  }
}
</style>
