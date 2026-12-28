<script setup lang="ts">
import { isChinese, t } from '../lib/i18n.ts'
import { ref, computed, watch } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import McpSettings from '../components/settings/McpSettings.vue'
import Icon from '../components/ui/Icon.vue'
import SegmentedControl from '../components/ui/SegmentedControl.vue'
import ToggleSwitch from '../components/ui/ToggleSwitch.vue'
import { ACCENT_PRESETS, isDark, resetSettings, settings, toggleBlockKeyword } from '../stores/settings.ts'
import {
  clearHistory,
  clearLegacyHistory,
  clearRecentForums,
  clearSearchHistory,
  hasLegacyHistory,
  history,
  migrateLegacyHistory,
  recentForums,
  searchHistory
} from '../stores/library.ts'
import { session } from '../stores/session.ts'
import { checkForUpdates, updateChecking, updateError, updateResult } from '../stores/updates.ts'
import { mcpConnection, refreshMcp } from '../stores/mcp.ts'
import { clearReplyDrafts, REPLY_DRAFT_LIMIT, replyDraftCount } from '../stores/replyDrafts.ts'
import { openModal, toast } from '../stores/ui'
import type { Pane, Route } from '../stores/workspace.ts'
import { call, errorMessage } from '../lib/api'
import { copyText, openExternal } from '../lib/external'
import {
  commands,
  type AppAboutMeta,
  type DiagnosticRecordBrief,
  type DiagnosticsSummary,
  type RecordKind
} from '../bindings'
import { useConfirm } from '../composables/useConfirm'

const props = defineProps<{
  tabId?: string
  route: Route
  pane?: Pane
}>()

const inTauri = isTauri()
const canUseMcp = computed(() => inTauri && !!session.user)
const sections = [
  { id: 'appearance', label: t('外观', 'Appearance'), icon: 'palette' },
  { id: 'browse', label: t('浏览与互动', 'Browsing & interaction'), icon: 'sliders' },
  { id: 'block', label: t('屏蔽规则', 'Filters'), icon: 'shieldOff' },
  { id: 'storage', label: t('存储与历史', 'Storage & history'), icon: 'hardDrive' },
  { id: 'lab', label: t('实验室', 'Labs'), icon: 'beaker' },
  { id: 'diagnostics', label: t('日志与诊断', 'Logs & diagnostics'), icon: 'bug' },
  { id: 'hotkeys', label: t('快捷键', 'Shortcuts'), icon: 'keyboard' },
  { id: 'about', label: t('关于', 'About'), icon: 'info' }
] as const

type SectionId = (typeof sections)[number]['id']

function validSection(value: string | undefined): value is SectionId {
  return sections.some((s) => s.id === value)
}

const active = ref<SectionId>(validSection(props.route.section) ? props.route.section : 'appearance')
const root = ref<HTMLElement | null>(null)
const mcpOpen = ref(false)

function go(id: SectionId, openMcp = false) {
  mcpOpen.value = id === 'lab' && openMcp && canUseMcp.value
  active.value = id
  const scroller = root.value?.closest('.pane-scroll')
  if (scroller) scroller.scrollTop = 0
}

watch(
  () => props.route.section,
  (id) => {
    if (validSection(id)) go(id)
  }
)

watch(
  [active, () => session.epoch],
  ([section]) => {
    if (section !== 'lab') return
    if (canUseMcp.value) void refreshMcp()
    else if (mcpOpen.value) go('lab')
  },
  { immediate: true }
)

const activeMeta = computed(() => sections.find((s) => s.id === active.value) ?? sections[0])

const themeOpts = [
  { value: 'light', label: t('浅色', 'Light') },
  { value: 'dark', label: t('深色', 'Dark') },
  { value: 'system', label: t('跟随系统', 'System') }
]
const shellOpts = [
  { value: 'layered', label: t('分层', 'Layered') },
  { value: 'flat', label: t('一体', 'Flat') }
]
const feedOpts = [
  { value: 'card', icon: 'cards', label: t('卡片', 'Cards') },
  { value: 'divider', icon: 'dividerLines', label: t('分隔线', 'Dividers') }
]
const paperOpts = [
  { value: 'default', label: t('默认', 'Default') },
  { value: 'warm', label: t('暖纸', 'Warm') },
  { value: 'gray', label: t('柔和灰', 'Soft gray') },
  { value: 'night', label: t('深夜', 'Night') }
] as const
const leadingOpts = [
  { value: 'tight', label: t('紧凑', 'Compact') },
  { value: 'normal', label: t('标准', 'Normal') },
  { value: 'loose', label: t('宽松', 'Loose') }
]
const widthOpts = [
  { value: 'compact', label: t('紧凑', 'Compact') },
  { value: 'medium', label: t('适中', 'Medium') },
  { value: 'wide', label: t('宽松', 'Wide') }
]
const fontOpts = [
  { value: 'small', label: t('小', 'Small') },
  { value: 'medium', label: t('中', 'Medium') },
  { value: 'large', label: t('大', 'Large') }
]
const gridOpts = [
  { value: 'grid', icon: 'grid', label: t('网格', 'Grid') },
  { value: 'list', icon: 'list', label: t('单列', 'List') }
]
const threadOpenOpts = [
  { value: 'current', label: t('当前页', 'Current tab') },
  { value: 'tab', label: t('新标签页', 'New tab') },
  { value: 'split', label: t('分屏', 'Split view') }
]
const threadOpenHints = {
  current: t(
    '在当前标签页打开。已分屏且另一侧正在看帖时，更新另一侧。',
    'Open in this tab. In split view, reuse the other pane if it already shows a thread.'
  ),
  tab: t('保留原页面，在新标签页打开帖子或个人中心里的贴吧。', 'Open threads and forums from profiles in a new tab.'),
  split: t(
    '保留当前列表，在另一侧打开帖子或个人中心里的贴吧。',
    'Keep the current list and open threads or forums from profiles in the other pane.'
  )
}
const updateChannelOpts = [
  { value: 'stable', label: t('正式版', 'Stable') },
  { value: 'prerelease', label: t('预览版', 'Preview') }
]

const dark = computed(() => isDark())
const kw = ref('')
function addKw() {
  toggleBlockKeyword(kw.value)
  kw.value = ''
}
const clearVisits = useConfirm(async () => {
  clearHistory()
  toast(t('浏览历史已清空', 'Browsing history cleared'), { icon: 'delete' })
})
function onClearSearchHistory() {
  clearSearchHistory()
  toast(t('搜索历史已清空', 'Search history cleared'), { icon: 'delete' })
}
function onClearRecentForums() {
  clearRecentForums()
  toast(t('最近逛过的吧已清空', 'Recent forums cleared'), { icon: 'delete' })
}
const historyOwner = computed(() => session.user?.name || t('游客', 'Guest'))
const migrateOld = useConfirm(async () => {
  toast(
    migrateLegacyHistory()
      ? t('旧版记录已迁入', 'History imported')
      : t('迁入未完成，请检查本地存储后重试', 'Import failed. Check your local storage and try again.')
  )
})
const clearOld = useConfirm(async () => {
  toast(
    clearLegacyHistory()
      ? t('已清除旧版记录', 'Old history cleared')
      : t('旧版记录未能清除', 'Could not clear old history')
  )
})
const clearDrafts = useConfirm(async () => {
  clearReplyDrafts()
})
watch([() => session.epoch, () => settings.incognito], () => {
  migrateOld.confirming.value = false
  clearOld.confirming.value = false
  clearDrafts.confirming.value = false
})
function doReset() {
  resetSettings()
  toast(t('设置已恢复默认', 'Default settings restored'), { icon: 'reset' })
}

/* ---------- 日志与诊断 ---------- */
const diagLoading = ref(false)
const diagExporting = ref(false)
const diagSwitchingDir = ref(false)
const diagSummary = ref<DiagnosticsSummary | null>(null)
const diagRecords = ref<DiagnosticRecordBrief[]>([])
const expandedKey = ref<string | null>(null)
const recordBodies = ref<Record<string, string>>({})
const recordLoading = ref<Record<string, boolean>>({})

const clearRecConfirm = useConfirm(async () => {
  try {
    await call(commands.clearDiagnosticRecords())
    expandedKey.value = null
    recordBodies.value = {}
    await loadDiagnostics()
    toast(t('崩溃与异常记录已清空', 'Crash and error reports cleared'), { icon: 'delete' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
})

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

function recordKey(r: Pick<DiagnosticRecordBrief, 'kind' | 'id'>): string {
  return `${r.kind}:${r.id}`
}

async function loadDiagnostics(): Promise<void> {
  if (!inTauri || diagLoading.value) return
  diagLoading.value = true
  try {
    const [summary, records] = await Promise.all([
      call(commands.getDiagnosticsSummary()),
      call(commands.listDiagnosticRecords())
    ])
    diagSummary.value = summary
    diagRecords.value = records
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    diagLoading.value = false
  }
}

/* ---------- 关于与检查更新 ---------- */
const FALLBACK_REPO_URL = 'https://github.com/accidentalid/UniTieba'
const aboutMeta = ref<AppAboutMeta | null>(null)
const repoUrl = computed(() => aboutMeta.value?.repoUrl || FALLBACK_REPO_URL)
const releasesUrl = computed(() => aboutMeta.value?.releasesUrl || `${FALLBACK_REPO_URL}/releases`)
const updateDateText = computed(() => {
  const raw = updateResult.value?.publishedAt
  if (!raw) return ''
  const d = new Date(raw)
  return Number.isNaN(d.getTime()) ? raw : d.toLocaleDateString(t('zh-CN', 'en'))
})

watch(
  active,
  (sec) => {
    if (sec === 'diagnostics' && inTauri) void loadDiagnostics()
    if (sec === 'about') void loadAboutMeta()
  },
  { immediate: true }
)

async function loadAboutMeta(): Promise<void> {
  if (aboutMeta.value) return
  try {
    aboutMeta.value = await call(commands.getAppAboutMeta())
  } catch {
    /* 浏览器调试或未注册命令时使用兜底元数据 */
  }
}

async function copyRepoUrl(): Promise<void> {
  const ok = await copyText(repoUrl.value)
  toast(ok ? t('已复制项目地址', 'Project URL copied') : t('复制失败', 'Could not copy'), {
    icon: ok ? 'copy' : 'info'
  })
}

function openRepo(): void {
  openExternal(repoUrl.value)
}

function openUpdateDownload(): void {
  if (updateResult.value?.downloadUrl) openExternal(updateResult.value.downloadUrl)
}

function openUpdateRelease(): void {
  openExternal(updateResult.value?.releaseUrl || releasesUrl.value)
}

async function toggleRecord(rec: DiagnosticRecordBrief): Promise<void> {
  const k = recordKey(rec)
  if (expandedKey.value === k) {
    expandedKey.value = null
    return
  }
  expandedKey.value = k
  if (recordBodies.value[k] !== undefined || recordLoading.value[k]) return
  recordLoading.value[k] = true
  try {
    recordBodies.value[k] = await call(commands.readDiagnosticRecord(rec.kind as RecordKind, rec.id))
  } catch (err) {
    recordBodies.value[k] = t(`读取失败: ${errorMessage(err)}`, `Could not load report: ${errorMessage(err)}`)
  } finally {
    recordLoading.value[k] = false
  }
}

async function copyRecord(rec: DiagnosticRecordBrief): Promise<void> {
  const k = recordKey(rec)
  let body = recordBodies.value[k]
  if (body === undefined) {
    try {
      body = await call(commands.readDiagnosticRecord(rec.kind as RecordKind, rec.id))
      recordBodies.value[k] = body
    } catch (err) {
      toast(errorMessage(err), { icon: 'info' })
      return
    }
  }
  const ok = await copyText(body)
  toast(ok ? t('已复制诊断详情', 'Diagnostic details copied') : t('复制失败', 'Could not copy'), {
    icon: ok ? 'copy' : 'info'
  })
}

async function onOpenLogDir(): Promise<void> {
  try {
    await call(commands.openLogDir())
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function onChooseLogDir(): Promise<void> {
  if (diagSwitchingDir.value) return
  diagSwitchingDir.value = true
  try {
    const nextSummary = await call(commands.chooseLogDir())
    if (!nextSummary) return
    diagSummary.value = nextSummary
    expandedKey.value = null
    recordBodies.value = {}
    diagRecords.value = await call(commands.listDiagnosticRecords())
    toast(t(`日志目录已更改为：${nextSummary.logDir}`, `Log folder changed to ${nextSummary.logDir}`), {
      icon: 'checkCircle',
      duration: 4000
    })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  } finally {
    diagSwitchingDir.value = false
  }
}

async function onResetLogDir(): Promise<void> {
  if (diagSwitchingDir.value) return
  diagSwitchingDir.value = true
  try {
    const nextSummary = await call(commands.resetLogDir())
    diagSummary.value = nextSummary
    expandedKey.value = null
    recordBodies.value = {}
    diagRecords.value = await call(commands.listDiagnosticRecords())
    toast(t('已恢复默认日志目录', 'Default log folder restored'), { icon: 'reset' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    diagSwitchingDir.value = false
  }
}

async function onExportBundle(): Promise<void> {
  if (diagExporting.value) return
  diagExporting.value = true
  try {
    const outPath = await call(commands.exportLogsBundle())
    toast(t(`已导出诊断包：${outPath}`, `Diagnostics exported to ${outPath}`), { icon: 'checkCircle', duration: 4000 })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    diagExporting.value = false
  }
}
</script>

<template>
  <div ref="root" class="page">
    <div class="layout">
      <nav class="set-nav" :aria-label="t('设置分类', 'Settings categories')">
        <button
          v-for="s in sections"
          :key="s.id"
          class="set-nav-item"
          :class="{ 'is-on': active === s.id }"
          type="button"
          @click="go(s.id)"
        >
          <Icon :name="s.icon" :size="16" />
          <span class="grow">{{ s.label }}</span>
          <span v-if="isChinese && s.id === 'lab'" class="set-nav-tag">Lab</span>
          <span
            v-else-if="s.id === 'diagnostics' && diagSummary && diagSummary.crashCount + diagSummary.errorCount > 0"
            class="set-nav-badge num"
          >
            {{ diagSummary.crashCount + diagSummary.errorCount }}
          </span>
        </button>
      </nav>

      <div class="set-body">
        <div class="pv-head">
          <div>
            <h1 v-if="mcpOpen" class="mcp-heading">
              MCP <span class="set-nav-tag">{{ t('实验性', 'Experimental') }}</span>
            </h1>
            <h1 v-else>{{ activeMeta.label }}</h1>
            <p v-if="mcpOpen" class="pv-sub">
              {{
                t('允许本机 AI 客户端搜索和阅读公开帖子', 'Allow local AI clients to search and read public threads')
              }}
            </p>
            <p v-else-if="active === 'lab'" class="pv-sub">
              {{ t('设置 · 修改即时生效', 'Changes take effect immediately') }}
            </p>
            <p v-else class="pv-sub">
              {{ t('设置 · 所有修改即时生效并保存在本地', 'Changes take effect immediately and are saved locally') }}
            </p>
          </div>
          <button v-if="mcpOpen" class="btn btn-sm" type="button" @click="go('lab')">
            {{ t('返回实验室', 'Back to Labs') }}
          </button>
        </div>

        <!-- 外观 -->
        <section v-if="active === 'appearance'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>{{ t('主题', 'Theme') }}</b><small>{{
                  t('跟随系统时，窗口和强调色会一起切换', 'System mode adjusts the window and accent color together.')
                }}</small>
              </div>
              <SegmentedControl v-model="settings.theme" :options="themeOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('强调色', 'Accent color') }}</b><small>{{
                  t(
                    '用于按钮、选中态与焦点指示；贴吧主题色只出现在吧头部的柔和底色上',
                    'Used for buttons, selections and focus indicators. Forum colors only tint the header.'
                  )
                }}</small>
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
                <b>{{ t('窗口材质', 'Window style') }}</b><small>{{
                  t(
                    '分层：标题栏带浅灰材质、内容层为白色圆角面板；一体：全部同色，仅靠发丝线分隔',
                    'Layered uses a tinted title bar and rounded panels. Flat uses one background with thin dividers.'
                  )
                }}</small>
              </div>
              <SegmentedControl v-model="settings.shell" :options="shellOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('信息流样式', 'Feed style') }}</b><small>{{
                  t(
                    '卡片带描边与间距；分隔线列表更紧凑、更像传统论坛',
                    'Cards have borders and spacing. Dividers fit more threads on screen.'
                  )
                }}</small>
              </div>
              <SegmentedControl v-model="settings.feedStyle" :options="feedOpts" />
            </div>
          </div>
          <h3 class="paper-title">{{ t('阅读排版', 'Reading layout') }}</h3>
          <div class="set-group">
            <div class="set-row paper-row">
              <div class="grow">
                <b>{{ t('阅读底色', 'Page color') }}</b><small>{{
                  t(
                    '帖子页随主题切换明暗，「深夜」始终为深色',
                    'Thread pages follow the theme. Night always uses a dark background.'
                  )
                }}</small>
              </div>
              <div class="papers">
                <button
                  v-for="p in paperOpts"
                  :key="p.value"
                  type="button"
                  :aria-pressed="settings.paper === p.value"
                  :data-color="p.value"
                  @click="settings.paper = p.value"
                >
                  <span />{{ p.label }}
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('阅读宽度', 'Reading width') }}</b><small>{{
                  t(
                    '帖子正文列的最大宽度，右侧辅助栏会随窗格宽度自动隐藏',
                    'Limit the text width. The sidebar hides in narrow panes.'
                  )
                }}</small>
              </div>
              <SegmentedControl v-model="settings.readingWidth" :options="widthOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('字号', 'Text size') }}</b><small>{{
                  t('影响正文与标题的排版尺度', 'Adjust titles and body text.')
                }}</small>
              </div>
              <SegmentedControl v-model="settings.fontSize" :options="fontOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('正文行距', 'Line spacing') }}</b><small>{{
                  t('调整帖子与楼层正文的行间距', 'Adjust line spacing in threads and replies.')
                }}</small>
              </div>
              <SegmentedControl v-model="settings.leading" :options="leadingOpts" />
            </div>
            <article class="reading-paper paper-preview">
              <div>
                <span
                  >{{ t('阅读预览 ·', 'Preview ·') }}
                  {{ settings.readingWidth === 'compact' ? 640 : settings.readingWidth === 'wide' ? 860 : 720 }}
                  px</span
                >
                <h4>{{ t('沿着海边慢慢走', 'A walk by the sea') }}</h4>
                <p>
                  {{
                    t(
                      '傍晚的风从码头吹过来，渔船陆续靠岸。沿着旧灯塔旁的石阶走下去，正好能看见落日映在潮水里。',
                      'The evening breeze drifted in from the pier as the boats returned. From the stone steps by the old lighthouse, I could see the sunset reflected in the tide.'
                    )
                  }}
                </p>
              </div>
            </article>
          </div>
        </section>

        <!-- 浏览与互动 -->
        <section v-else-if="active === 'browse'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>{{ t('显示用户 ID 与 IP 属地', 'Show user IDs and IP regions') }}</b>
              </div>
              <ToggleSwitch v-model="settings.showUserId" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('默认只看楼主', 'Only show the original poster by default') }}</b><small>{{
                  t('打开帖子时先只显示楼主楼层', 'Hide other replies when opening a thread.')
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.defaultOpOnly" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('无图模式', 'Data saver') }}</b><small>{{
                  t('省流量：不加载列表缩略图与悬停预览', 'Skip thumbnails and hover previews in lists.')
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.noImageMode" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('悬停预览大图', 'Preview images on hover') }}</b><small>{{
                  t('鼠标停在帖子上时浮层展示原图', 'Hover over a thread to see the full image.')
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.hoverImagePreview" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('图片排列', 'Image layout') }}</b><small>{{
                  t('网格：多图并排；单列：每张图独占一行', 'Show images side by side or one per row.')
                }}</small>
              </div>
              <SegmentedControl v-model="settings.imageGridMode" :options="gridOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('楼中楼叙事线', 'Conversation highlights') }}</b><small>{{
                  t(
                    '高亮楼中楼里互相回复的对话链，并提供「只看这条对话」',
                    'Highlight related replies and let you focus on one conversation.'
                  )
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.subpostNarrative" />
            </div>
            <div class="set-row thread-open">
              <div class="grow">
                <b>{{ t('帖子打开方式', 'Open threads in') }}</b>
                <small>{{ threadOpenHints[settings.threadOpenMode] }}</small>
              </div>
              <SegmentedControl
                v-model="settings.threadOpenMode"
                :options="threadOpenOpts"
                :aria-label="t('帖子打开方式', 'Open threads in')"
              />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('搜索时识别剪贴板链接', 'Detect clipboard links in search') }}</b><small>{{
                  t(
                    '主动打开搜索时读取一次文本，用贴吧链接中的帖子编号、回复编号或页码查询预览。关闭后仍可手动粘贴。',
                    'Read the clipboard once when you open search. Use thread IDs, reply IDs or page numbers in Tieba links to fetch previews. You can still paste manually when this is off.'
                  )
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.clipboardLinks" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('无痕模式', 'Private browsing') }}</b><small>{{
                  t(
                    '不记录浏览的帖子、吧和搜索词，保留已有历史',
                    'Stop saving visited threads, forums and searches. Keep existing history.'
                  )
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.incognito" />
            </div>
          </div>
        </section>

        <!-- 屏蔽规则 -->
        <section v-else-if="active === 'block'" class="set-sec">
          <div class="set-group">
            <div class="set-row column">
              <div>
                <b>{{ t('屏蔽关键词', 'Blocked keywords') }}</b><small>{{
                  t(
                    '标题或摘要包含这些词的帖子不会出现在首页、吧内列表与搜索结果中',
                    'Hide threads with these words in the title or summary from Home, forums and search results.'
                  )
                }}</small>
              </div>
              <div v-if="settings.blockKeywords.length" class="kw">
                <span v-for="k in settings.blockKeywords" :key="k" class="chip kw-chip">
                  {{ k }}
                  <button class="kw-x" type="button" :title="t('移除', 'Remove')" @click="toggleBlockKeyword(k)">
                    <Icon name="closeSm" :size="12" />
                  </button>
                </span>
              </div>
              <form class="kw-form" @submit.prevent="addKw">
                <div class="input grow">
                  <Icon name="plus" :size="16" /><input
                    v-model="kw"
                    :placeholder="t('添加关键词，回车确认', 'Enter a keyword and press Enter')"
                  />
                </div>
                <button class="btn btn-sm" type="submit" :disabled="!kw.trim()">{{ t('添加', 'Add') }}</button>
              </form>
            </div>
          </div>
        </section>

        <!-- 存储与历史 -->
        <section v-else-if="active === 'storage'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>{{ t('本地记录', 'Local history') }} · {{ historyOwner }}</b
                ><small>{{
                  t(
                    '不同账号和游客的浏览、搜索及最近访问记录分开保存。',
                    'Browsing history, searches and recent forums are stored separately for each account and for guests.'
                  )
                }}</small>
              </div>
            </div>
            <div v-if="hasLegacyHistory && session.ready" class="set-row column">
              <div>
                <b>{{ t('旧版记录', 'Old history') }}</b><small>{{
                  t(
                    '旧版记录未区分账号。确认属于你后可迁入当前记录，按下方数量上限合并。迁入成功后移除旧版副本。',
                    'Older versions shared history across accounts. If these records are yours, you can import them up to the limits below. A successful import removes the old copy.'
                  )
                }}</small>
              </div>
              <div>
                <button class="btn btn-sm" type="button" :disabled="settings.incognito" @click="migrateOld.run()">
                  {{
                    migrateOld.confirming.value ? t('确认迁入', 'Confirm import') : t('迁入当前记录', 'Import history')
                  }}
                </button>
                <button class="btn btn-sm" type="button" @click="clearOld.run()">
                  {{
                    clearOld.confirming.value
                      ? t('确认清除旧版记录', 'Confirm deletion')
                      : t('清除旧版记录', 'Clear old history')
                  }}
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('浏览历史', 'Browsing history') }}</b><small>{{
                  t(
                    `当前共 ${history.length} 篇，最多保留 200 篇，仅保存在本机`,
                    `${history.length} of 200 threads · Stored locally`
                  )
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!history.length" @click="clearVisits.run">
                {{
                  clearVisits.confirming.value ? t('确认清空历史？', 'Clear history?') : t('清空历史', 'Clear history')
                }}
              </button>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('搜索历史', 'Search history') }}</b><small>{{
                  t(
                    `当前共 ${searchHistory.length} 条，最多保留 8 条，仅保存在本机`,
                    `${searchHistory.length} of 8 searches · Stored locally`
                  )
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!searchHistory.length" @click="onClearSearchHistory">
                {{ t('清空搜索历史', 'Clear searches') }}
              </button>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('最近逛过的吧', 'Recent forums') }}</b><small>{{
                  t(`当前共 ${recentForums.length} 个，最多保留 12 个`, `${recentForums.length} of 12 forums`)
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!recentForums.length" @click="onClearRecentForums">
                {{ t('清空最近访问', 'Clear recent forums') }}
              </button>
            </div>
            <div v-if="session.user" class="set-row">
              <div class="grow">
                <b>{{
                  settings.incognito ? t('无痕回复草稿', 'Private reply drafts') : t('回复草稿', 'Reply drafts')
                }}</b>
                <small>{{
                  t(
                    `共 ${replyDraftCount} 条，最多保留 ${REPLY_DRAFT_LIMIT} 条文字。${settings.incognito ? '仅在本次会话内可用' : '仅保存在本机'}，不含图片。`,
                    `${replyDraftCount} of ${REPLY_DRAFT_LIMIT} text drafts · ${settings.incognito ? 'This session only' : 'Stored locally'} · No images`
                  )
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!replyDraftCount" @click="clearDrafts.run()">
                {{ clearDrafts.confirming.value ? t('确认清空', 'Confirm') : t('清空草稿', 'Clear drafts') }}
              </button>
            </div>
          </div>
        </section>

        <!-- 实验室 -->
        <McpSettings v-else-if="mcpOpen && canUseMcp" />
        <section v-else-if="active === 'lab'" class="set-sec">
          <div class="lab-banner">
            <Icon name="beaker" :size="18" />
            <div class="grow">
              <b>{{ t('实验性功能默认关闭', 'Experimental features are off by default') }}</b>
              <small>{{
                t(
                  '这些功能仍在测试中，可以按需开启。发帖和回复可能触发贴吧的账号验证。',
                  'These features are still in testing. Tieba may ask you to verify your account when posting or replying.'
                )
              }}</small>
            </div>
          </div>
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>{{ t('发帖与回帖功能', 'Posting and replies') }}</b>
                <small>{{
                  t(
                    '在吧页发新帖，在帖子和楼中楼中回复。支持原图上传、分区选择和声明设置。',
                    'Start threads in forums and reply to threads or comments. You can upload original images, choose a section and add a disclosure.'
                  )
                }}</small>
              </div>
              <ToggleSwitch v-model="settings.labPosting" />
            </div>
            <div v-if="canUseMcp" class="set-row">
              <div class="grow">
                <b
                  >{{ t('MCP 只读服务', 'Read-only MCP service')
                  }}{{ mcpConnection ? t(' · 运行中', ' · Running') : '' }}</b
                >
                <small>{{
                  t(
                    '允许本机 AI 客户端搜帖、读取楼层和楼中楼。仅本次开启。',
                    'Let local AI clients search threads and read replies, including nested replies, for this session only.'
                  )
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" @click="go('lab', true)">
                {{ t('连接设置', 'Connection settings') }}
              </button>
            </div>
          </div>
        </section>

        <!-- 日志与诊断 -->
        <section v-else-if="active === 'diagnostics'" class="set-sec">
          <div v-if="!inTauri" class="set-group">
            <div class="empty diag-empty">
              <Icon name="bug" :size="28" />
              <b>{{ t('仅桌面客户端运行时可用', 'Available in the desktop app') }}</b>
              <span>{{
                t(
                  '当前处于浏览器预览环境，日志采集与崩溃打包由桌面客户端本地进程提供。',
                  'You are using a browser preview. The desktop app collects logs and exports crash reports locally.'
                )
              }}</span>
            </div>
          </div>

          <template v-else>
            <div class="set-group diag-summary">
              <div class="set-row">
                <div class="grow">
                  <b>{{ t('运行状态与日志目录', 'Status and log folder') }}</b>
                  <small v-if="diagSummary">
                    v{{ diagSummary.version }} ({{ diagSummary.buildType }}) · {{ diagSummary.os }}/{{
                      diagSummary.arch
                    }}
                    · {{ t('当前日志', 'Current log') }} {{ formatBytes(diagSummary.runtimeLogBytes)
                    }}<template v-if="diagSummary.isCustomLogDir"> · {{ t('自定义路径', 'Custom folder') }}</template>
                  </small>
                  <small v-if="diagSummary" class="diag-path selectable">{{ diagSummary.logDir }}</small>
                </div>
                <div class="diag-actions">
                  <button class="btn btn-sm" type="button" :disabled="diagLoading" @click="loadDiagnostics">
                    <Icon name="refresh" :size="14" />{{ t('刷新', 'Refresh') }}
                  </button>
                  <button class="btn btn-sm" type="button" :disabled="diagSwitchingDir" @click="onChooseLogDir">
                    <Icon name="edit" :size="14" />{{ t('更改目录', 'Change folder') }}
                  </button>
                  <button
                    v-if="diagSummary?.isCustomLogDir"
                    class="btn btn-sm"
                    type="button"
                    :disabled="diagSwitchingDir"
                    @click="onResetLogDir"
                  >
                    <Icon name="reset" :size="14" />{{ t('恢复默认', 'Reset') }}
                  </button>
                  <button class="btn btn-sm" type="button" @click="onOpenLogDir">
                    <Icon name="folderOpen" :size="14" />{{ t('打开目录', 'Open folder') }}
                  </button>
                  <button
                    class="btn btn-primary btn-sm"
                    type="button"
                    :disabled="diagExporting"
                    @click="onExportBundle"
                  >
                    <Icon name="export" :size="14" />{{
                      diagExporting ? t('打包中…', 'Exporting…') : t('导出诊断包', 'Export diagnostics')
                    }}
                  </button>
                </div>
              </div>
            </div>

            <div class="diag-sec-head">
              <h2>{{ t('崩溃与非预期异常记录', 'Crashes and unexpected errors') }}</h2>
              <span class="muted num"
                >{{ diagRecords.length }} {{ t('条（已自动脱敏）', '(automatically redacted)') }}</span
              >
              <span class="grow" />
              <button
                v-if="diagRecords.length"
                class="btn btn-ghost btn-xs"
                :class="{ 'is-danger': clearRecConfirm.confirming.value }"
                type="button"
                @click="clearRecConfirm.run()"
              >
                <Icon name="delete" :size="13" />{{
                  clearRecConfirm.confirming.value
                    ? t('再点一次清空', 'Click again to clear')
                    : t('清空记录', 'Clear reports')
                }}
              </button>
            </div>
            <div class="set-group">
              <div v-if="!diagRecords.length" class="diag-none">
                {{ t('暂无崩溃或非预期异常记录', 'No crashes or unexpected errors') }}
              </div>
              <div v-for="rec in diagRecords" :key="recordKey(rec)" class="diag-rec">
                <div class="diag-rec-head" role="button" tabindex="0" @click="toggleRecord(rec)">
                  <span class="badge" :class="rec.kind === 'crash' ? 'badge-crash' : 'badge-err'">
                    {{ rec.kind === 'crash' ? t('崩溃', 'Crash') : t('异常', 'Error') }}
                  </span>
                  <div class="grow">
                    <div class="diag-rec-title">{{ rec.title }}</div>
                    <div class="diag-rec-meta num">
                      {{ rec.category }} · {{ t('最近', 'Last seen') }} {{ rec.lastTime
                      }}<template v-if="rec.count > 1">
                        · {{ t(`共 ${rec.count} 次`, `${rec.count} occurrences`) }}</template
                      >
                    </div>
                  </div>
                  <button class="btn btn-ghost btn-xs" type="button" @click.stop="copyRecord(rec)">
                    <Icon name="copy" :size="13" />{{ t('复制', 'Copy') }}
                  </button>
                  <Icon
                    :name="expandedKey === recordKey(rec) ? 'chevronDown' : 'chevronRight'"
                    :size="14"
                    class="muted"
                  />
                </div>
                <pre v-if="expandedKey === recordKey(rec)" class="diag-pre selectable">{{
                  recordLoading[recordKey(rec)] ? t('读取中…', 'Loading…') : (recordBodies[recordKey(rec)] ?? '')
                }}</pre>
              </div>
            </div>
          </template>
        </section>

        <!-- 快捷键 -->
        <section v-else-if="active === 'hotkeys'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>{{ t('键盘快捷键', 'Keyboard shortcuts') }}</b><small>{{
                  t('标签页、分屏、导航与搜索的快捷键一览', 'Shortcuts for tabs, split view, navigation and search.')
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" @click="openModal('hotkeys')">
                <Icon name="keyboard" :size="15" />{{ t('查看全部', 'View all') }}
              </button>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('分屏', 'Split view') }}</b>
              </div>
              <span class="kbd">Ctrl</span><span class="kbd">\</span>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('后退 / 前进', 'Back / Forward') }}</b>
              </div>
              <span class="kbd">Alt</span><span class="kbd">←</span><span class="kbd">→</span>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('聚焦搜索', 'Focus search') }}</b>
              </div>
              <span class="kbd">Ctrl</span><span class="kbd">K</span>
            </div>
          </div>
        </section>

        <!-- 关于 -->
        <section v-else-if="active === 'about'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>UniTieba</b>
                <small
                  ><template v-if="aboutMeta">{{ aboutMeta.version }} · </template>Tauri 2 + Vue 3 · GPL-3.0
                  {{ t('开源协议', 'license') }}</small
                >
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('项目地址', 'Project URL') }}</b>
                <small class="about-url">{{ repoUrl }}</small>
              </div>
              <div class="about-actions">
                <button class="btn btn-sm" type="button" @click="copyRepoUrl">
                  <Icon name="copy" :size="15" />{{ t('复制链接', 'Copy link') }}
                </button>
                <button class="btn btn-sm" type="button" @click="openRepo">
                  <Icon name="popOut" :size="15" />{{ t('GitHub 仓库', 'GitHub repository') }}
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('更新通道', 'Update channel') }}</b>
                <small>{{
                  t(
                    '正式版只提示稳定更新，预览版还会提示 Beta 等测试版本。',
                    'Stable shows only stable releases. Preview also includes beta versions and other test builds.'
                  )
                }}</small>
              </div>
              <SegmentedControl v-model="settings.updateChannel" :options="updateChannelOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('启动时检查更新', 'Check for updates at startup') }}</b>
                <small>{{
                  t(
                    '启动时访问 GitHub，有新版本就在侧栏提醒。关闭后仍可手动检查。',
                    'Check GitHub at startup and show new releases in the sidebar. You can always check manually.'
                  )
                }}</small>
              </div>
              <ToggleSwitch
                v-model="settings.checkUpdatesOnStartup"
                :aria-label="t('启动时检查更新', 'Check for updates at startup')"
              />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('检查更新', 'Check for updates') }}</b>
                <small v-if="updateError" class="about-err">{{ updateError }}</small>
                <small v-else-if="updateResult?.hasUpdate">
                  {{
                    updateResult.isPrerelease
                      ? t('发现新预览版：', 'New preview available: ')
                      : t('发现新版本：', 'New version available: ')
                  }}{{ updateResult.latestVersion }}
                </small>
                <small v-else-if="updateResult && updateResult.latestVersion">
                  {{ t('当前通道暂无更新 · 最新', 'Up to date · Latest ')
                  }}{{ updateResult.isPrerelease ? t('预览版', 'Preview') : t('正式版', 'Stable') }}
                  {{ updateResult.latestVersion }}
                </small>
                <small v-else-if="updateResult && settings.updateChannel === 'stable'">
                  {{
                    updateResult.latestPrereleaseVersion
                      ? t(
                          `暂无正式版发布，最新预览版为 ${updateResult.latestPrereleaseVersion}`,
                          `No stable release yet. Latest preview: ${updateResult.latestPrereleaseVersion}`
                        )
                      : t('暂无正式版发布', 'No stable releases yet')
                  }}
                </small>
                <small v-else-if="updateResult">{{ t('暂无可用更新', 'No updates available') }}</small>
                <small v-else>{{
                  t('从 GitHub Releases 检查最新安装包', 'Check GitHub Releases for the latest installer.')
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="updateChecking" @click="checkForUpdates">
                <span v-if="updateChecking" class="spinner about-spin"></span>
                <Icon v-else name="refresh" :size="15" />
                {{ updateChecking ? t('检查中…', 'Checking…') : t('检查更新', 'Check for updates') }}
              </button>
            </div>
            <div v-if="updateResult?.hasUpdate" class="about-update-card">
              <div class="about-update-head">
                <div class="about-update-title">
                  <b>{{ updateResult.releaseName || updateResult.latestVersion }}</b>
                  <span class="badge" :class="updateResult.isPrerelease ? 'badge-pre' : 'badge-stable'">
                    {{ updateResult.isPrerelease ? 'Pre-release' : t('正式版', 'Stable') }}
                  </span>
                </div>
                <small v-if="updateDateText">{{ updateDateText }}</small>
              </div>
              <pre v-if="updateResult.notes" class="about-update-notes">{{ updateResult.notes }}</pre>
              <div class="about-update-actions">
                <button
                  v-if="updateResult.downloadUrl"
                  class="btn btn-primary btn-sm"
                  type="button"
                  @click="openUpdateDownload"
                >
                  <Icon name="download" :size="15" />{{ t('下载安装包', 'Download installer') }}
                </button>
                <button class="btn btn-sm" type="button" @click="openUpdateRelease">
                  <Icon name="popOut" :size="15" />{{ t('查看 Release 页面', 'View release') }}
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('图标', 'Icons') }}</b><small>Microsoft Fluent UI System Icons</small>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>{{ t('恢复默认设置', 'Restore defaults') }}</b><small>{{
                  t('清除所有本地偏好与屏蔽词', 'Reset all preferences and remove blocked keywords.')
                }}</small>
              </div>
              <button class="btn btn-sm" type="button" @click="doReset">
                <Icon name="reset" :size="15" />{{ t('恢复默认', 'Reset') }}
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
  grid-template-columns: 180px minmax(0, 1fr);
  gap: 32px;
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
  height: 36px;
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
.set-nav-tag {
  padding: 1px 6px;
  border-radius: var(--radius-pill);
  background: var(--bg-subtle);
  color: var(--text-3);
  font-size: 10px;
  font-weight: 600;
}
.set-nav-item.is-on .set-nav-tag {
  background: var(--bg-surface);
  color: var(--accent);
}
.set-nav-badge {
  min-width: 18px;
  height: 18px;
  padding: 0 5px;
  border-radius: var(--radius-pill);
  background: var(--hot);
  color: #fff;
  font-size: 11px;
  font-weight: 700;
  line-height: 18px;
  text-align: center;
}
.set-body {
  min-width: 0;
  padding-bottom: 40px;
}
.set-body .pv-head {
  padding-top: 0;
  padding-bottom: 14px;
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
.muted {
  color: var(--text-3);
  font-size: var(--fs-xs);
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
.mcp-heading {
  display: flex;
  align-items: center;
  gap: 8px;
}
.mcp-heading .set-nav-tag {
  background: var(--accent-soft);
  color: var(--accent);
  font-size: var(--fs-xs);
}
.lab-banner {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  margin-bottom: 12px;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  box-shadow: 0 0 0 1px var(--stroke);
  color: var(--accent);
}
.lab-banner b {
  display: block;
  font-size: var(--fs-sm);
  color: var(--text-1);
}
.lab-banner small {
  display: block;
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
  line-height: 1.5;
}
.diag-empty {
  min-height: 200px;
}
.diag-path {
  font-family: var(--font-mono);
  word-break: break-all;
}
.diag-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  flex-shrink: 0;
}
.diag-sec-head {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 20px 0 8px;
}
.diag-sec-head h2 {
  font-size: var(--fs-md);
  font-weight: 600;
}
.diag-none {
  padding: 18px 0;
  text-align: center;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.diag-rec {
  border-top: 1px solid var(--stroke);
}
.diag-rec:first-child {
  border-top: 0;
}
.diag-rec-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 11px 0;
  cursor: pointer;
}
.diag-rec-title {
  font-size: var(--fs-sm);
  font-weight: 500;
  color: var(--text-1);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.diag-rec-meta {
  font-size: var(--fs-2xs);
  color: var(--text-3);
  margin-top: 2px;
}
.badge-crash {
  background: rgba(209, 52, 56, 0.14);
  color: #d13438;
}
.badge-err {
  background: rgba(190, 108, 10, 0.14);
  color: #be6c0a;
}
.diag-pre {
  margin: 0 0 12px;
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--bg-sunken);
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 1.55;
  color: var(--text-2);
  white-space: pre-wrap;
  word-break: break-word;
  max-height: 260px;
  overflow: auto;
}
.is-danger {
  color: #d13438;
}
.about-url {
  font-family: var(--font-mono);
  word-break: break-all;
}
.about-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  flex-shrink: 0;
}
.about-err {
  color: #d13438 !important;
}
.about-spin {
  width: 14px;
  height: 14px;
}
.about-update-card {
  margin: 4px 16px 14px;
  padding: 12px 14px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  border: 1px solid var(--stroke);
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.about-update-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.about-update-head small {
  color: var(--text-3);
  font-size: var(--fs-xs);
}
.about-update-title {
  display: flex;
  align-items: center;
  gap: 8px;
}
.badge-pre {
  background: rgba(190, 108, 10, 0.14);
  color: #be6c0a;
}
.badge-stable {
  background: rgba(16, 124, 16, 0.14);
  color: #107c10;
}
.about-update-notes {
  margin: 0;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
  background: var(--bg-surface);
  font-family: inherit;
  font-size: var(--fs-xs);
  line-height: 1.55;
  color: var(--text-2);
  white-space: pre-wrap;
  word-break: break-word;
  max-height: 180px;
  overflow: auto;
}
.about-update-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.paper-title {
  font-size: var(--fs-md);
  margin: var(--space-xl) 0 var(--space-md);
}
.papers {
  display: flex;
  gap: var(--space-xs);
  flex-wrap: wrap;
}
.papers button {
  font-size: var(--fs-xs);
  border-radius: var(--radius-sm);
  padding: var(--space-xs) var(--space-sm);
  display: grid;
  gap: var(--space-xs);
  justify-items: center;
  color: var(--text-2);
}
.papers button:hover {
  background: var(--bg-subtle);
}
.papers button[aria-pressed='true'] {
  box-shadow: inset 0 0 0 1px var(--accent);
  background: var(--accent-soft);
  color: var(--text-1);
}
.papers span {
  width: 34px;
  height: 22px;
  border-radius: var(--radius-xs);
  background: var(--bg-canvas);
  box-shadow: inset 0 0 0 1px var(--stroke-strong);
}
.papers [data-color='warm'] span {
  background: var(--paper-warm);
}
.papers [data-color='gray'] span {
  background: var(--paper-gray);
}
.papers [data-color='night'] span {
  background: var(--paper-night);
}
.paper-preview {
  padding: var(--space-lg);
  margin: 0 0 var(--space-md);
  border: 1px solid var(--stroke);
  border-radius: var(--radius-md);
}
.paper-preview > div {
  max-width: min(var(--reading-width), var(--paper-width));
  margin: auto;
}
.paper-preview span {
  color: var(--text-3);
  font-size: var(--fs-xs);
}
.paper-preview h4 {
  font-size: var(--fs-lg);
  margin: var(--space-xs) 0;
}
.paper-preview p {
  font-size: var(--fs-body);
  line-height: var(--lh-body);
}
@container pane (max-width: 580px) {
  .set-row > .grow {
    flex-basis: 100%;
  }
  .set-row {
    gap: var(--space-sm);
  }
  .set-group {
    padding-inline: var(--space-md);
    min-width: 0;
  }
  .set-row :deep(.seg-btn) {
    padding-inline: var(--space-sm);
  }
  .set-row :deep(.seg) {
    max-width: 100%;
  }
  .swatches {
    flex-wrap: wrap;
    max-width: 100%;
  }

  .thread-open {
    flex-direction: column;
    align-items: flex-start;
  }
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
  .set-nav:lang(en) {
    flex-wrap: wrap;
  }
  .set-nav-item:lang(en) {
    height: 32px;
    gap: var(--space-sm);
    padding-inline: var(--space-sm);
  }
  .set-row {
    flex-wrap: wrap;
  }
}
</style>
