<script setup lang="ts">
import { t } from './lib/i18n.ts'
import { onMounted, ref } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import App from './App.vue'
import Icon from './components/ui/Icon.vue'
import { refreshUser, session } from './stores/session.ts'
import { openModal } from './stores/ui.ts'
import { settings } from './stores/settings.ts'

const consentKey = 'unitieba.notice.accepted'
const ready = ref(false)
const waiting = ref(false)
const closed = ref(false)
const warning = ref('')
// 仅截图脚本的浏览器模拟场景可直接指定页面。
const preview = import.meta.env.DEV && !isTauri() && new URLSearchParams(location.search).has('view')
function previouslyAccepted() {
  try {
    return localStorage.getItem(consentKey) === 'yes'
  } catch {
    return false
  }
}
const accepted = ref(previouslyAccepted() || preview)
async function start(first: boolean) {
  if (waiting.value) return
  waiting.value = true
  await refreshUser()
  if (first && !session.user) openModal('login', { welcome: true })
  ready.value = true
}
function accept() {
  try {
    localStorage.setItem(consentKey, 'yes')
  } catch {
    warning.value = t(
      '无法保存选择，请检查本机存储后重试。',
      'Could not save your choices. Check your local storage and try again.'
    )
    return
  }
  accepted.value = true
  void start(true)
}
async function exitApp() {
  if (!isTauri()) {
    closed.value = true
    return
  }
  try {
    await getCurrentWindow().close()
  } catch {
    warning.value = t('请关闭窗口退出。', 'Close this window to exit.')
  }
}
onMounted(() => {
  if (accepted.value) void start(false)
})
</script>
<template>
  <App v-if="ready" />
  <div v-else class="boot" data-tauri-drag-region>
    <span v-if="closed">{{ t('已退出，未保存同意记录', 'Closed without saving your consent') }}</span>
    <div v-else-if="waiting" class="boot-state" role="status">
      <span class="spinner"></span>{{ t('正在打开 UniTieba…', 'Opening UniTieba…') }}
    </div>
    <section v-else class="modal" role="dialog" aria-modal="true" aria-labelledby="notice-title">
      <div class="modal-body">
        <div class="brand-mark"><Icon name="brandChat" :size="20" /></div>
        <h1 id="notice-title">{{ t('欢迎使用 UniTieba', 'Welcome to UniTieba') }}</h1>
        <p>
          {{
            t(
              'UniTieba 是独立开发的第三方贴吧客户端，与百度公司及百度贴吧官方无隶属或合作关系。',
              'UniTieba is an independent desktop client for Baidu Tieba. It is not affiliated with or endorsed by Baidu or Baidu Tieba.'
            )
          }}
        </p>
        <p>
          {{
            t(
              '浏览、搜索和登录会向百度发送必要请求。登录凭据由本机系统凭据服务保存，退出账号会清除凭据。',
              'Browsing, searching and logging in send requests to Baidu. Your system stores login credentials locally and removes them when you log out.'
            )
          }}
        </p>
        <p>
          {{
            t(
              '历史和文字草稿可在「设置 → 存储与历史」清除。运行日志和异常记录保存在本机，可在「设置 → 日志与诊断」管理。',
              'Clear history and text drafts in Settings → Storage & history. Manage local logs and error reports in Settings → Logs & diagnostics.'
            )
          }}
        </p>
        <label
          ><input v-model="settings.clipboardLinks" type="checkbox" />{{
            t('打开搜索时识别剪贴板中的贴吧链接', 'Detect Tieba links on the clipboard when opening search')
          }}</label
        >
        <p>
          {{
            t(
              '启用后，每次主动打开搜索仅读取一次剪贴板文本。在本机识别链接，用帖子、回复编号或页码向贴吧查询标题、来源和位置。不会保存剪贴板原文。可在「设置 → 浏览与互动」关闭，改为手动粘贴。',
              'Each time you open search, UniTieba reads clipboard text once and detects links locally. It sends thread IDs, reply IDs or page numbers to Tieba to look up the title, source and position. Clipboard text is never saved. Turn this off in Settings → Browsing & interaction to paste links manually.'
            )
          }}
        </p>
        <label
          ><input v-model="settings.checkUpdatesOnStartup" type="checkbox" />{{
            t('启动时访问 GitHub 检查更新', 'Check GitHub for updates at startup')
          }}</label
        >
        <p v-if="warning" role="alert">{{ warning }}</p>
      </div>
      <div class="modal-foot">
        <button type="button" class="btn" @click="exitApp">{{ t('不同意并退出', 'Decline and exit') }}</button>
        <button type="button" class="btn btn-primary" @click="accept">
          {{ t('同意并继续', 'Agree and continue') }}
        </button>
      </div>
    </section>
  </div>
</template>
<style scoped>
.boot {
  height: 100%;
  display: grid;
  place-items: center;
  padding: 20px;
  background: var(--bg-chrome-glow), var(--bg-chrome);
}
.boot-state,
label {
  display: flex;
  gap: 9px;
  align-items: center;
}
.modal {
  width: min(496px, 100%);
  max-height: calc(100vh - 40px);
}
.modal:lang(en) {
  width: min(568px, 100%);
}
.modal:lang(en) p {
  line-height: 1.5;
}
.modal-body {
  overflow-y: auto;
  padding: 24px 26px 18px;
}
.brand-mark {
  width: 36px;
  height: 36px;
  background: var(--accent);
  color: var(--on-accent);
  border-radius: var(--radius-md);
  display: grid;
  place-items: center;
}
h1 {
  font-size: var(--fs-xl);
  margin: 12px 0;
}
p {
  font-size: var(--fs-sm);
  line-height: 1.72;
  color: var(--text-2);
  margin: 8px 0;
}
label {
  font-weight: 600;
  font-size: var(--fs-sm);
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px solid var(--stroke);
  cursor: pointer;
}
input {
  accent-color: var(--accent);
  width: 16px;
  height: 16px;
}
</style>
