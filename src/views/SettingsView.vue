<script setup lang="ts">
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
  type RecordKind,
  type UpdateCheckResult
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
  { id: 'appearance', label: '外观', icon: 'palette' },
  { id: 'browse', label: '浏览与互动', icon: 'sliders' },
  { id: 'block', label: '屏蔽规则', icon: 'shieldOff' },
  { id: 'storage', label: '存储与历史', icon: 'hardDrive' },
  { id: 'lab', label: '实验室', icon: 'beaker' },
  { id: 'diagnostics', label: '日志与诊断', icon: 'bug' },
  { id: 'hotkeys', label: '快捷键', icon: 'keyboard' },
  { id: 'about', label: '关于', icon: 'info' }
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
const paperOpts = [
  { value: 'default', label: '默认' },
  { value: 'warm', label: '暖纸' },
  { value: 'gray', label: '柔和灰' },
  { value: 'night', label: '深夜' }
] as const
const leadingOpts = [
  { value: 'tight', label: '紧凑' },
  { value: 'normal', label: '标准' },
  { value: 'loose', label: '宽松' }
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
const threadOpenOpts = [
  { value: 'current', label: '当前页' },
  { value: 'tab', label: '新标签页' },
  { value: 'split', label: '分屏' }
]
const threadOpenHints = {
  current: '在当前标签页打开。已分屏且另一侧正在看帖时，更新另一侧。',
  tab: '保留原页面，每次打开帖子都切换到新标签页。',
  split: '保留当前列表，在另一侧看帖。继续点帖时复用阅读窗格。'
}
const updateChannelOpts = [
  { value: 'stable', label: '正式版' },
  { value: 'prerelease', label: '预览版' }
]

const dark = computed(() => isDark())
const kw = ref('')
function addKw() {
  toggleBlockKeyword(kw.value)
  kw.value = ''
}
const clearVisits = useConfirm(async () => {
  clearHistory()
  toast('浏览历史已清空', { icon: 'delete' })
})
function onClearSearchHistory() {
  clearSearchHistory()
  toast('搜索历史已清空', { icon: 'delete' })
}
function onClearRecentForums() {
  clearRecentForums()
  toast('最近逛过的吧已清空', { icon: 'delete' })
}
const historyOwner = computed(() => session.user?.name || '游客')
const migrateOld = useConfirm(async () => {
  toast(migrateLegacyHistory() ? '旧版记录已迁入' : '迁入未完成，请检查本地存储后重试')
})
const clearOld = useConfirm(async () => {
  toast(clearLegacyHistory() ? '已清除旧版记录' : '旧版记录未能清除')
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
  toast('设置已恢复默认', { icon: 'reset' })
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
    toast('崩溃与异常记录已清空', { icon: 'delete' })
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

watch(
  active,
  (sec) => {
    if (sec === 'diagnostics' && inTauri) void loadDiagnostics()
    if (sec === 'about') void loadAboutMeta()
  },
  { immediate: true }
)

/* ---------- 关于与检查更新 ---------- */
const FALLBACK_REPO_URL = 'https://github.com/accidentalid/UniTieba'
const aboutMeta = ref<AppAboutMeta | null>(null)
const updateChecking = ref(false)
const updateResult = ref<UpdateCheckResult | null>(null)
const updateError = ref('')
const repoUrl = computed(() => aboutMeta.value?.repoUrl || FALLBACK_REPO_URL)
const releasesUrl = computed(() => aboutMeta.value?.releasesUrl || `${FALLBACK_REPO_URL}/releases`)
const updateDateText = computed(() => {
  const raw = updateResult.value?.publishedAt
  if (!raw) return ''
  const d = new Date(raw)
  return Number.isNaN(d.getTime()) ? raw : d.toLocaleDateString('zh-CN')
})

watch(
  () => settings.updateChannel,
  () => {
    updateResult.value = null
    updateError.value = ''
  }
)

async function loadAboutMeta(): Promise<void> {
  if (aboutMeta.value) return
  try {
    aboutMeta.value = await call(commands.getAppAboutMeta())
  } catch {
    /* 浏览器调试或未注册命令时使用兜底元数据 */
  }
}

async function onCheckUpdate(): Promise<void> {
  if (updateChecking.value) return
  if (!inTauri && import.meta.env.PROD) return
  updateChecking.value = true
  updateError.value = ''
  try {
    updateResult.value = await call(commands.checkAppUpdate(settings.updateChannel))
  } catch (err) {
    updateResult.value = null
    updateError.value = errorMessage(err)
  } finally {
    updateChecking.value = false
  }
}

async function copyRepoUrl(): Promise<void> {
  const ok = await copyText(repoUrl.value)
  toast(ok ? '已复制项目地址' : '复制失败', { icon: ok ? 'copy' : 'info' })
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
    recordBodies.value[k] = `读取失败: ${errorMessage(err)}`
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
  toast(ok ? '已复制诊断详情' : '复制失败', { icon: ok ? 'copy' : 'info' })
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
    toast(`日志目录已更改为：${nextSummary.logDir}`, { icon: 'checkCircle', duration: 4000 })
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
    toast('已恢复默认日志目录', { icon: 'reset' })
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
    toast(`已导出诊断包：${outPath}`, { icon: 'checkCircle', duration: 4000 })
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
      <nav class="set-nav" aria-label="设置分类">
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
          <span v-if="s.id === 'lab'" class="set-nav-tag">Lab</span>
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
            <h1 v-if="mcpOpen" class="mcp-heading">MCP <span class="set-nav-tag">实验性</span></h1>
            <h1 v-else>{{ activeMeta.label }}</h1>
            <p v-if="mcpOpen" class="pv-sub">允许本机 AI 客户端搜索和阅读公开帖子</p>
            <p v-else-if="active === 'lab'" class="pv-sub">设置 · 修改即时生效</p>
            <p v-else class="pv-sub">设置 · 所有修改即时生效并保存在本地</p>
          </div>
          <button v-if="mcpOpen" class="btn btn-sm" type="button" @click="go('lab')">返回实验室</button>
        </div>

        <!-- 外观 -->
        <section v-if="active === 'appearance'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow"><b>主题</b><small>跟随系统时，窗口和强调色会一起切换</small></div>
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
          </div>
          <h3 class="paper-title">阅读排版</h3>
          <div class="set-group">
            <div class="set-row paper-row">
              <div class="grow"><b>阅读底色</b><small>帖子页随主题切换明暗，「深夜」始终为深色</small></div>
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
              <div class="grow"><b>阅读宽度</b><small>帖子正文列的最大宽度，右侧辅助栏会随窗格宽度自动隐藏</small></div>
              <SegmentedControl v-model="settings.readingWidth" :options="widthOpts" />
            </div>
            <div class="set-row">
              <div class="grow"><b>字号</b><small>影响正文与标题的排版尺度</small></div>
              <SegmentedControl v-model="settings.fontSize" :options="fontOpts" />
            </div>
            <div class="set-row">
              <div class="grow"><b>正文行距</b><small>调整帖子与楼层正文的行间距</small></div>
              <SegmentedControl v-model="settings.leading" :options="leadingOpts" />
            </div>
            <article class="reading-paper paper-preview">
              <div>
                <span
                  >阅读预览 ·
                  {{ settings.readingWidth === 'compact' ? 640 : settings.readingWidth === 'wide' ? 860 : 720 }}
                  px</span
                >
                <h4>沿着海边慢慢走</h4>
                <p>傍晚的风从码头吹过来，渔船陆续靠岸。沿着旧灯塔旁的石阶走下去，正好能看见落日映在潮水里。</p>
              </div>
            </article>
          </div>
        </section>

        <!-- 浏览与互动 -->
        <section v-else-if="active === 'browse'" class="set-sec">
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
              <div class="grow"><b>无图模式</b><small>省流量：不加载列表缩略图与悬停预览</small></div>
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
            <div class="set-row thread-open">
              <div class="grow">
                <b>帖子打开方式</b>
                <small>{{ threadOpenHints[settings.threadOpenMode] }}</small>
              </div>
              <SegmentedControl v-model="settings.threadOpenMode" :options="threadOpenOpts" aria-label="帖子打开方式" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>搜索时识别剪贴板链接</b
                ><small
                  >主动打开搜索时读取一次文本，用贴吧链接中的帖子编号、回复编号或页码查询预览。关闭后仍可手动粘贴。</small
                >
              </div>
              <ToggleSwitch v-model="settings.clipboardLinks" />
            </div>
            <div class="set-row">
              <div class="grow"><b>无痕模式</b><small>不记录浏览的帖子、吧和搜索词，保留已有历史</small></div>
              <ToggleSwitch v-model="settings.incognito" />
            </div>
          </div>
        </section>

        <!-- 屏蔽规则 -->
        <section v-else-if="active === 'block'" class="set-sec">
          <div class="set-group">
            <div class="set-row column">
              <div><b>屏蔽关键词</b><small>标题或摘要包含这些词的帖子不会出现在首页、吧内列表与搜索结果中</small></div>
              <div v-if="settings.blockKeywords.length" class="kw">
                <span v-for="k in settings.blockKeywords" :key="k" class="chip kw-chip">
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

        <!-- 存储与历史 -->
        <section v-else-if="active === 'storage'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>本地记录 · {{ historyOwner }}</b
                ><small>不同账号和游客的浏览、搜索及最近访问记录分开保存。</small>
              </div>
            </div>
            <div v-if="hasLegacyHistory && session.ready" class="set-row column">
              <div>
                <b>旧版记录</b
                ><small
                  >旧版记录未区分账号。确认属于你后可迁入当前记录，按下方数量上限合并。迁入成功后移除旧版副本。</small
                >
              </div>
              <div>
                <button class="btn btn-sm" type="button" :disabled="settings.incognito" @click="migrateOld.run()">
                  {{ migrateOld.confirming.value ? '确认迁入' : '迁入当前记录' }}
                </button>
                <button class="btn btn-sm" type="button" @click="clearOld.run()">
                  {{ clearOld.confirming.value ? '确认清除旧版记录' : '清除旧版记录' }}
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>浏览历史</b><small>当前共 {{ history.length }} 篇，最多保留 200 篇，仅保存在本机</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!history.length" @click="clearVisits.run">
                {{ clearVisits.confirming.value ? '确认清空历史？' : '清空历史' }}
              </button>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>搜索历史</b><small>当前共 {{ searchHistory.length }} 条，最多保留 8 条，仅保存在本机</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!searchHistory.length" @click="onClearSearchHistory">
                清空搜索历史
              </button>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>最近逛过的吧</b><small>当前共 {{ recentForums.length }} 个，最多保留 12 个</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="!recentForums.length" @click="onClearRecentForums">
                清空最近访问
              </button>
            </div>
            <div v-if="session.user" class="set-row">
              <div class="grow">
                <b>{{ settings.incognito ? '无痕回复草稿' : '回复草稿' }}</b>
                <small
                  >共 {{ replyDraftCount }} 条，最多保留 {{ REPLY_DRAFT_LIMIT }} 条文字。{{
                    settings.incognito ? '仅在本次会话内可用' : '仅保存在本机'
                  }}，不含图片。</small
                >
              </div>
              <button class="btn btn-sm" type="button" :disabled="!replyDraftCount" @click="clearDrafts.run()">
                {{ clearDrafts.confirming.value ? '确认清空' : '清空草稿' }}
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
              <b>实验性功能默认关闭</b>
              <small>这些功能仍在测试中，可以按需开启。发帖和回复可能触发贴吧的账号验证。</small>
            </div>
          </div>
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>发帖与回帖功能</b>
                <small>在吧页发新帖，在帖子和楼中楼中回复。支持原图上传、分区选择和声明设置。</small>
              </div>
              <ToggleSwitch v-model="settings.labPosting" />
            </div>
            <div v-if="canUseMcp" class="set-row">
              <div class="grow">
                <b>MCP 只读服务{{ mcpConnection ? ' · 运行中' : '' }}</b>
                <small>允许本机 AI 客户端搜帖、读取楼层和楼中楼。仅本次开启。</small>
              </div>
              <button class="btn btn-sm" type="button" @click="go('lab', true)">连接设置</button>
            </div>
          </div>
        </section>

        <!-- 日志与诊断 -->
        <section v-else-if="active === 'diagnostics'" class="set-sec">
          <div v-if="!inTauri" class="set-group">
            <div class="empty diag-empty">
              <Icon name="bug" :size="28" />
              <b>仅桌面客户端运行时可用</b>
              <span>当前处于浏览器预览环境，日志采集与崩溃打包由桌面客户端本地进程提供。</span>
            </div>
          </div>

          <template v-else>
            <div class="set-group diag-summary">
              <div class="set-row">
                <div class="grow">
                  <b>运行状态与日志目录</b>
                  <small v-if="diagSummary">
                    v{{ diagSummary.version }} ({{ diagSummary.buildType }}) · {{ diagSummary.os }}/{{
                      diagSummary.arch
                    }}
                    · 当前日志 {{ formatBytes(diagSummary.runtimeLogBytes)
                    }}<template v-if="diagSummary.isCustomLogDir"> · 自定义路径</template>
                  </small>
                  <small v-if="diagSummary" class="diag-path selectable">{{ diagSummary.logDir }}</small>
                </div>
                <div class="diag-actions">
                  <button class="btn btn-sm" type="button" :disabled="diagLoading" @click="loadDiagnostics">
                    <Icon name="refresh" :size="14" />刷新
                  </button>
                  <button class="btn btn-sm" type="button" :disabled="diagSwitchingDir" @click="onChooseLogDir">
                    <Icon name="edit" :size="14" />更改目录
                  </button>
                  <button
                    v-if="diagSummary?.isCustomLogDir"
                    class="btn btn-sm"
                    type="button"
                    :disabled="diagSwitchingDir"
                    @click="onResetLogDir"
                  >
                    <Icon name="reset" :size="14" />恢复默认
                  </button>
                  <button class="btn btn-sm" type="button" @click="onOpenLogDir">
                    <Icon name="folderOpen" :size="14" />打开目录
                  </button>
                  <button
                    class="btn btn-primary btn-sm"
                    type="button"
                    :disabled="diagExporting"
                    @click="onExportBundle"
                  >
                    <Icon name="export" :size="14" />{{ diagExporting ? '打包中…' : '导出诊断包' }}
                  </button>
                </div>
              </div>
            </div>

            <div class="diag-sec-head">
              <h2>崩溃与非预期异常记录</h2>
              <span class="muted num">{{ diagRecords.length }} 条（已自动脱敏）</span>
              <span class="grow" />
              <button
                v-if="diagRecords.length"
                class="btn btn-ghost btn-xs"
                :class="{ 'is-danger': clearRecConfirm.confirming.value }"
                type="button"
                @click="clearRecConfirm.run()"
              >
                <Icon name="delete" :size="13" />{{ clearRecConfirm.confirming.value ? '再点一次清空' : '清空记录' }}
              </button>
            </div>
            <div class="set-group">
              <div v-if="!diagRecords.length" class="diag-none">暂无崩溃或非预期异常记录</div>
              <div v-for="rec in diagRecords" :key="recordKey(rec)" class="diag-rec">
                <div class="diag-rec-head" role="button" tabindex="0" @click="toggleRecord(rec)">
                  <span class="badge" :class="rec.kind === 'crash' ? 'badge-crash' : 'badge-err'">
                    {{ rec.kind === 'crash' ? '崩溃' : '异常' }}
                  </span>
                  <div class="grow">
                    <div class="diag-rec-title">{{ rec.title }}</div>
                    <div class="diag-rec-meta num">
                      {{ rec.category }} · 最近 {{ rec.lastTime
                      }}<template v-if="rec.count > 1"> · 共 {{ rec.count }} 次</template>
                    </div>
                  </div>
                  <button class="btn btn-ghost btn-xs" type="button" @click.stop="copyRecord(rec)">
                    <Icon name="copy" :size="13" />复制
                  </button>
                  <Icon
                    :name="expandedKey === recordKey(rec) ? 'chevronDown' : 'chevronRight'"
                    :size="14"
                    class="muted"
                  />
                </div>
                <pre v-if="expandedKey === recordKey(rec)" class="diag-pre selectable">{{
                  recordLoading[recordKey(rec)] ? '读取中…' : (recordBodies[recordKey(rec)] ?? '')
                }}</pre>
              </div>
            </div>
          </template>
        </section>

        <!-- 快捷键 -->
        <section v-else-if="active === 'hotkeys'" class="set-sec">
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

        <!-- 关于 -->
        <section v-else-if="active === 'about'" class="set-sec">
          <div class="set-group">
            <div class="set-row">
              <div class="grow">
                <b>UniTieba</b>
                <small
                  ><template v-if="aboutMeta">{{ aboutMeta.version }} · </template>Tauri 2 + Vue 3 · GPL-3.0
                  开源协议</small
                >
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>项目地址</b>
                <small class="about-url">{{ repoUrl }}</small>
              </div>
              <div class="about-actions">
                <button class="btn btn-sm" type="button" @click="copyRepoUrl">
                  <Icon name="copy" :size="15" />复制链接
                </button>
                <button class="btn btn-sm" type="button" @click="openRepo">
                  <Icon name="popOut" :size="15" />GitHub 仓库
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow">
                <b>更新通道</b>
                <small>正式版只提示稳定更新，预览版还会提示 Beta 等测试版本。</small>
              </div>
              <SegmentedControl v-model="settings.updateChannel" :options="updateChannelOpts" />
            </div>
            <div class="set-row">
              <div class="grow">
                <b>检查更新</b>
                <small v-if="updateError" class="about-err">{{ updateError }}</small>
                <small v-else-if="updateResult?.hasUpdate">
                  发现新{{ updateResult.isPrerelease ? '预览版' : '版本' }}：{{ updateResult.latestVersion }}
                </small>
                <small v-else-if="updateResult && updateResult.latestVersion">
                  已是当前通道最新版本 · {{ updateResult.latestVersion }}
                </small>
                <small v-else-if="updateResult && settings.updateChannel === 'stable'">
                  {{
                    updateResult.latestPrereleaseVersion
                      ? `暂无正式版发布，最新预览版为 ${updateResult.latestPrereleaseVersion}`
                      : '暂无正式版发布'
                  }}
                </small>
                <small v-else-if="updateResult">暂无可用更新</small>
                <small v-else>从 GitHub Releases 检查最新安装包</small>
              </div>
              <button class="btn btn-sm" type="button" :disabled="updateChecking" @click="onCheckUpdate">
                <span v-if="updateChecking" class="spinner about-spin"></span>
                <Icon v-else name="refresh" :size="15" />
                {{ updateChecking ? '检查中…' : '检查更新' }}
              </button>
            </div>
            <div v-if="updateResult?.hasUpdate" class="about-update-card">
              <div class="about-update-head">
                <div class="about-update-title">
                  <b>{{ updateResult.releaseName || updateResult.latestVersion }}</b>
                  <span class="badge" :class="updateResult.isPrerelease ? 'badge-pre' : 'badge-stable'">
                    {{ updateResult.isPrerelease ? 'Pre-release' : '正式版' }}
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
                  <Icon name="download" :size="15" />下载安装包
                </button>
                <button class="btn btn-sm" type="button" @click="openUpdateRelease">
                  <Icon name="popOut" :size="15" />查看 Release 页面
                </button>
              </div>
            </div>
            <div class="set-row">
              <div class="grow"><b>图标</b><small>Microsoft Fluent UI System Icons</small></div>
            </div>
            <div class="set-row">
              <div class="grow"><b>恢复默认设置</b><small>清除所有本地偏好与屏蔽词</small></div>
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
  .set-row {
    flex-wrap: wrap;
  }
}
</style>
