<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
/* 登录弹窗：扫码登录、浏览器登录、BDUSS 三种方式。
 *
 * 扫码：qrLoginStart 拿二维码 → qrLoginPoll 长轮询（同一时间只发一个）→ 手机确认后 qrLoginFinish。
 * 浏览器登录：browserLoginOpen 打开独立的登录窗口，结果经三个原生事件回来；
 *   页面停在登录页没自动完成时，用户可以点「我已完成登录」手动收尾（browserLoginFinish）。 */
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import Icon from '../../ui/Icon.vue'
import SegmentedControl from '../../ui/SegmentedControl.vue'
import { closeModal, toast } from '../../../stores/ui'
import { adoptLogin, loginWithBduss } from '../../../stores/session'
import { call, errorMessage } from '../../../lib/api'
import { openExternal } from '../../../lib/external'
import { commands, type LoginOutcome } from '../../../bindings'
import { BRAND } from '../../../lib/brand.ts'

type Method = 'qr' | 'browser' | 'bduss'

const method = ref<Method>('qr')
const methods = [
  { value: 'qr', label: t('扫码登录', 'QR code') },
  { value: 'browser', label: t('浏览器登录', 'Browser') },
  { value: 'bduss', label: t('高级导入', 'Advanced') }
]
const agreed = ref(false)
const busy = ref(false)

function needAgree(): boolean {
  if (agreed.value) return true
  toast(t('请先阅读并同意用户协议和隐私政策', 'Read and accept the User Agreement and Privacy Policy first.'), {
    icon: 'info'
  })
  return false
}

function finish(user: { name: string }): void {
  busy.value = false
  stopAll()
  closeModal()
  toast(t(`登录成功，欢迎回来，${user.name}`, `Welcome back, ${user.name}!`), { icon: 'checkCircle' })
}

function fail(err: unknown): void {
  busy.value = false
  toast(errorMessage(err), { icon: 'info', duration: 4000 })
}

/* ---------- 扫码登录 ---------- */
const qrImage = ref('')
const qrStage = ref<'loading' | 'waiting' | 'scanned' | 'expired' | 'error'>('loading')
let pollTimer = 0
let expireTimer = 0
let pollIntervalMs = 2000
// 弹窗关掉 / 重新取码之后，旧轮询的结果不再作数
let qrRun = 0

function pngDataUrl(bytes: number[]): string {
  let binary = ''
  const chunk = 0x8000
  for (let i = 0; i < bytes.length; i += chunk) binary += String.fromCharCode(...bytes.slice(i, i + chunk))
  return `data:image/png;base64,${btoa(binary)}`
}

function stopQr(): void {
  qrRun += 1
  clearTimeout(pollTimer)
  clearTimeout(expireTimer)
}

async function startQr(): Promise<void> {
  if (!needAgree()) return
  stopQr()
  const run = qrRun
  qrStage.value = 'loading'
  try {
    const view = await call(commands.qrLoginStart())
    if (run !== qrRun) return
    qrImage.value = pngDataUrl(view.imagePng)
    pollIntervalMs = view.pollIntervalMs
    qrStage.value = 'waiting'
    // 服务端给了有效期：到点还没扫就算失效
    expireTimer = window.setTimeout(() => {
      if (run === qrRun && qrStage.value === 'waiting') {
        stopQr()
        qrStage.value = 'expired'
      }
    }, view.validSecs * 1000)
    await poll(run)
  } catch (err) {
    if (run === qrRun) {
      stopQr()
      qrStage.value = 'error'
      fail(err)
    }
  }
}

async function poll(run: number): Promise<void> {
  try {
    const status = await call(commands.qrLoginPoll())
    if (run !== qrRun) return
    if (status === 'confirmed') {
      busy.value = true
      finish(adoptLogin(await call(commands.qrLoginFinish())))
      return
    }
    if (status === 'expired') {
      qrStage.value = 'expired'
      return
    }
    qrStage.value = status
    pollTimer = window.setTimeout(() => void poll(run), pollIntervalMs)
  } catch (err) {
    if (run === qrRun) {
      stopQr()
      qrStage.value = 'error'
      fail(err)
    }
  }
}

/* ---------- 浏览器登录 ---------- */
const browserStage = ref<'idle' | 'opened'>('idle')
let browserActive = false
let unlisteners: UnlistenFn[] = []

async function listenBrowser(): Promise<void> {
  if (unlisteners.length) return
  unlisteners = [
    await listen<LoginOutcome>('browser-login-cookies', (event) => finish(adoptLogin(event.payload))),
    await listen<string>('browser-login-error', (event) =>
      toast(t(`登录没成功：${event.payload}`, `Login failed: ${event.payload}`), { icon: 'info', duration: 4000 })
    ),
    await listen<null>('browser-login-window-closed', () => {
      browserActive = false
      browserStage.value = 'idle'
    })
  ]
}

async function openBrowser(): Promise<void> {
  if (busy.value || !needAgree()) return
  busy.value = true
  try {
    await listenBrowser()
    await call(commands.browserLoginOpen())
    browserActive = true
    browserStage.value = 'opened'
  } catch (err) {
    fail(err)
    return
  }
  busy.value = false
}

/** 用户确认已在登录窗口完成登录：读 cookie 收尾，成功时后端会再发登录成功事件。 */
async function finishBrowser(): Promise<void> {
  if (busy.value) return
  busy.value = true
  try {
    await call(commands.browserLoginFinish())
  } catch (err) {
    fail(err)
    return
  }
  busy.value = false
}

/* ---------- BDUSS ---------- */
const bduss = ref('')

async function submitBduss(): Promise<void> {
  if (busy.value || !needAgree()) return
  const value = bduss.value.trim()
  if (!value) {
    toast(t('请粘贴 BDUSS', 'Paste your BDUSS to continue.'), { icon: 'info' })
    return
  }
  busy.value = true
  try {
    finish(await loginWithBduss(value))
  } catch (err) {
    fail(err)
    return
  }
  // 凭据不留在前端内存里
  bduss.value = ''
}

/* ---------- 生命周期 ---------- */
function stopAll(): void {
  stopQr()
  if (browserActive) {
    browserActive = false
    void call(commands.browserLoginCancel()).catch(() => undefined)
  }
}

// 打开弹窗默认停在扫码页：同意协议后自动取码；没同意时先勾协议
watch(
  [method, agreed],
  ([current, ok]) => {
    if (current === 'qr' && ok) void startQr()
    else if (qrImage.value || qrRun > 0) {
      stopQr()
      qrImage.value = ''
    }
  },
  { immediate: true }
)

onMounted(() => {
  if (isTauri()) void listenBrowser().catch(() => undefined)
})
onBeforeUnmount(() => {
  stopAll()
  // 扫码登录的轮询状态留在 Rust 侧：关窗时作废
  if (isTauri()) void call(commands.qrLoginCancel()).catch(() => undefined)
  for (const unlisten of unlisteners) unlisten()
  unlisteners = []
})
</script>

<template>
  <div class="modal-body login">
    <div class="login-head">
      <span class="login-mark"><Icon name="brandChat" :size="18" /></span>
      <div class="grow">
        <b>{{ t('登录百度账号', 'Log in to Baidu') }}</b>
        <div class="login-sub">
          {{
            t(
              '登录后可以查看消息、收藏和关注的吧。发帖与回帖可在实验室开启。',
              'Log in to see notifications, favorites and followed forums. Enable posting and replies in Labs.'
            )
          }}
        </div>
      </div>
    </div>

    <SegmentedControl v-model="method" :options="methods" class="login-seg" />

    <!-- 扫码登录 -->
    <div v-if="method === 'qr'" class="login-pane">
      <div class="qr-box" :class="{ 'is-scanned': qrStage === 'scanned' }">
        <img v-if="qrImage" class="qr" :src="qrImage" :alt="t('登录二维码', 'Login QR code')" />
        <span v-if="qrImage" class="qr-logo"><Icon name="brandChat" :size="14" /></span>
        <div v-if="!agreed" class="qr-state">
          <Icon name="qrCode" :size="28" /><span
            >{{ t('同意下方百度协议后', 'Accept the terms below') }}<br />{{
              t('显示登录二维码', 'to see the QR code')
            }}</span
          >
        </div>
        <div v-else-if="qrStage === 'error'" class="qr-state">
          {{ t('登录未成功，请刷新二维码', 'Login failed. Refresh the QR code.') }}
        </div>
        <div v-else-if="qrStage === 'loading'" class="qr-state"><span class="spinner"></span></div>
        <div v-else-if="qrStage === 'scanned'" class="qr-state qr-done">
          <Icon name="checkCircle" :size="30" /><span>{{
            t('扫描成功，请在手机上确认', 'Scanned. Confirm on your phone.')
          }}</span>
        </div>
        <div v-else-if="qrStage === 'expired'" class="qr-state">
          <Icon name="info" :size="26" /><span>{{ t('二维码已失效', 'QR code expired') }}</span>
        </div>
      </div>
      <p class="login-tip">
        <Icon name="qrCode" :size="16" />{{
          t('打开百度 App，依次点「我的 → 扫一扫」', 'In the Baidu app, tap Me → Scan.')
        }}
      </p>
      <div class="login-links">
        <button type="button" class="link" :disabled="!agreed || qrStage === 'loading'" @click="startQr">
          {{ t('刷新二维码', 'Refresh QR code') }}
        </button>
      </div>
    </div>

    <!-- 浏览器登录 -->
    <div v-else-if="method === 'browser'" class="login-pane browser-pane">
      <p class="login-desc">
        {{
          t(
            '会打开一个独立的登录窗口（百度账号的官方登录页），可以用账号密码、短信或第三方方式登录。 登录成功并回到贴吧后，这里会自动完成。',
            'Log in with a password, SMS or a third-party account in the Baidu window. UniTieba will finish logging you in when you return to Tieba.'
          )
        }}
      </p>
      <button
        v-if="browserStage !== 'opened'"
        class="btn btn-primary login-submit"
        type="button"
        :disabled="busy"
        @click="openBrowser"
      >
        <span v-if="busy" class="btn-spinner" />{{ t('打开登录窗口', 'Open login window') }}
      </button>
      <template v-else>
        <p class="login-desc">
          {{
            t(
              '登录窗口已经打开。在那里完成登录后如果这里一直没反应，点下面这个按钮。',
              'Complete login in the other window. If this screen stays open, click the button below.'
            )
          }}
        </p>
        <button class="btn btn-primary login-submit" type="button" :disabled="busy" @click="finishBrowser">
          <span v-if="busy" class="btn-spinner" />{{ t('我已完成登录', 'I’ve logged in') }}
        </button>
      </template>
    </div>

    <!-- BDUSS -->
    <form v-else class="login-pane login-form" @submit.prevent="submitBduss">
      <label class="input">
        <Icon name="key" :size="16" />
        <input v-model="bduss" :placeholder="t('粘贴 BDUSS', 'Paste BDUSS')" autocomplete="off" spellcheck="false" />
      </label>
      <p class="login-tip login-help">
        {{
          t(
            '在浏览器登录 tieba.baidu.com → 开发者工具 → Cookie，复制 BDUSS 的值。第三方客户端常用这种方式登录，凭据只保存在本机。',
            'Log in to tieba.baidu.com in your browser, open Developer Tools → Cookies and copy the BDUSS value. This method is common in third-party clients. Credentials stay on this device.'
          )
        }}
      </p>
      <button class="btn btn-primary login-submit" type="submit" :disabled="busy">
        <span v-if="busy" class="btn-spinner" />{{ t('登录', 'Log in') }}
      </button>
    </form>

    <label class="login-agree">
      <input v-model="agreed" type="checkbox" />
      <span>
        {{ t('我已阅读并同意百度的', 'I have read and agree to Baidu’s ')
        }}<a
          href="https://tieba.baidu.com/tb/eula.html"
          @click.prevent="openExternal('https://tieba.baidu.com/tb/eula.html')"
          >{{ t('《用户协议》', 'User Agreement') }}</a
        >{{ t('和', ' and ')
        }}<a
          href="https://privacy.baidu.com/policy"
          @click.prevent="openExternal('https://privacy.baidu.com/policy')"
          >{{ t('《隐私政策》', 'Privacy Policy') }}</a
        >
      </span>
    </label>
    <p class="login-brand">{{ BRAND.name }} · {{ BRAND.slogan }}</p>
  </div>
</template>

<style scoped>
.login {
  display: flex;
  flex-direction: column;
}
.grow {
  flex: 1;
  min-width: 0;
}
.login-head {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
  font-size: var(--fs-md);
}
.login-mark {
  width: 36px;
  height: 36px;
  flex-shrink: 0;
  display: grid;
  place-items: center;
  border-radius: 10px;
  background: var(--accent);
  color: var(--on-accent);
}
.login-sub {
  margin-top: 2px;
  font-size: var(--fs-xs);
  font-weight: 400;
  color: var(--text-3);
}
.login-seg {
  width: 100%;
}
.login-pane {
  margin-top: 16px;
  min-height: 236px;
}

/* 扫码 */
.qr-box {
  position: relative;
  width: 172px;
  height: 172px;
  margin: 4px auto 0;
  padding: 10px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
}
.qr {
  display: block;
  width: 100%;
  height: 100%;
  image-rendering: pixelated;
  transition:
    filter var(--dur-2),
    opacity var(--dur-2);
}
.is-scanned .qr {
  filter: blur(2px);
  opacity: 0.35;
}
.qr-logo {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  width: 30px;
  height: 30px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  background: var(--bg-surface);
  color: var(--accent);
  box-shadow: 0 0 0 1px var(--stroke);
  pointer-events: none;
}
.qr-state {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 10px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  text-align: center;
  font-size: var(--fs-sm);
  font-weight: 600;
  color: var(--text-2);
}
.qr-done {
  color: var(--success);
  background: transparent;
}
.login-tip {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  margin-top: 14px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.login-help {
  justify-content: flex-start;
  text-align: left;
  line-height: 1.6;
}
.login-desc {
  font-size: var(--fs-sm);
  line-height: 1.7;
  color: var(--text-2);
}
.browser-pane {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.login-links {
  display: flex;
  justify-content: center;
  gap: 16px;
  margin-top: 8px;
}
.link {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.link:hover {
  color: var(--accent);
}

/* BDUSS */
.login-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.login-form .input {
  height: 36px;
  cursor: text;
}
.login-form .input input {
  font-size: var(--fs-md);
}
.login-submit {
  margin-top: 4px;
}
/* 按钮里的加载圈：只转这个小圈，按钮本身不动 */
.btn-spinner {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid currentColor;
  border-right-color: transparent;
  animation: spin 0.7s linear infinite;
}

/* 协议 */
.login-agree {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  margin-top: 16px;
  font-size: var(--fs-xs);
  line-height: 1.6;
  color: var(--text-3);
  cursor: pointer;
}
.login-agree input {
  margin: 2px 0 0;
  accent-color: var(--accent);
}
.login-agree a {
  color: var(--text-2);
  cursor: pointer;
}
.login-agree a:hover {
  color: var(--accent);
}
.login-brand {
  margin-top: 8px;
  font-size: var(--fs-2xs);
  text-align: center;
  color: var(--text-4);
}
</style>
