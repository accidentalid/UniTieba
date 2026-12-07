<script setup>
import { ref, computed, watch } from 'vue'
import Icon from '../../ui/Icon.vue'
import SegmentedControl from '../../ui/SegmentedControl.vue'
import { ui, closeModal, toast } from '../../../stores/ui'
import { CURRENT_USER } from '../../../lib/data.js'
import { BRAND } from '../../../lib/brand.js'

const method = ref('qr') // qr | password | bduss
const methods = [
  { value: 'qr', label: '扫码登录' },
  { value: 'password', label: '账号登录' },
  { value: 'bduss', label: 'BDUSS' }
]
const agreed = ref(false)
const busy = ref(false)
const qrStage = ref('waiting') // waiting | scanned

/* ---------- 模拟二维码与验证码：固定算法生成的图案，仅用于原型 ---------- */
const seed = ref(7)
const SIZE = 25
const qrRects = computed(() => {
  let s = seed.value * 9301 + 49297
  const rnd = () => {
    s = (s * 9301 + 49297) % 233280
    return s / 233280
  }
  const on = []
  const isFinder = (x, y) => (x < 8 && y < 8) || (x >= SIZE - 8 && y < 8) || (x < 8 && y >= SIZE - 8)
  const isLogo = (x, y) => Math.abs(x - 12) <= 2 && Math.abs(y - 12) <= 2
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      if (isFinder(x, y) || isLogo(x, y)) continue
      if (rnd() < 0.46) on.push([x, y])
    }
  }
  // three finder patterns
  for (const [ox, oy] of [
    [0, 0],
    [SIZE - 7, 0],
    [0, SIZE - 7]
  ]) {
    for (let i = 0; i < 7; i++) {
      for (let j = 0; j < 7; j++) {
        const edge = i === 0 || i === 6 || j === 0 || j === 6
        const core = i >= 2 && i <= 4 && j >= 2 && j <= 4
        if (edge || core) on.push([ox + j, oy + i])
      }
    }
  }
  return on
})
const CAPTCHA = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'
const tilts = [-9, 7, -5, 11]
const captchaChars = computed(() =>
  Array.from({ length: 4 }, (_, i) => CAPTCHA[(seed.value * 7 + i * 13 + 5) % CAPTCHA.length])
)

watch(method, () => {
  qrStage.value = 'waiting'
})

/* ---------- 表单 ---------- */
const username = ref('')
const password = ref('')
const showPwd = ref(false)
const captcha = ref('')
const bduss = ref('')

function needAgree() {
  if (agreed.value) return true
  toast('请先阅读并同意用户协议和隐私政策', { icon: 'info' })
  return false
}

/** 登录成功（原型：直接回到已登录状态） */
function finish() {
  busy.value = false
  ui.loggedOut = false
  closeModal()
  toast(`登录成功，欢迎回来，${CURRENT_USER.name}`, { icon: 'checkCircle' })
}

function submit() {
  if (busy.value || !needAgree()) return
  if (method.value === 'password' && !username.value.trim()) {
    toast('请输入账号', { icon: 'info' })
    return
  }
  if (method.value === 'password' && !password.value) {
    toast('请输入密码', { icon: 'info' })
    return
  }
  if (method.value === 'bduss' && !bduss.value.trim()) {
    toast('请粘贴 BDUSS', { icon: 'info' })
    return
  }
  busy.value = true
  setTimeout(finish, 900)
}

/** 扫码登录在原型里没法真扫：点一下模拟“手机已扫码并确认” */
function simulateScan() {
  if (busy.value || qrStage.value !== 'waiting' || !needAgree()) return
  qrStage.value = 'scanned'
  busy.value = true
  setTimeout(finish, 1100)
}
</script>

<template>
  <div class="modal-body login">
    <div class="login-head">
      <span class="login-mark"><Icon name="brandChat" :size="18" /></span>
      <div class="grow">
        <b>登录百度账号</b>
        <div class="login-sub">登录后即可回复、收藏、签到，并同步你关注的贴吧</div>
      </div>
    </div>

    <SegmentedControl v-model="method" :options="methods" class="login-seg" />

    <!-- 扫码登录 -->
    <div v-if="method === 'qr'" class="login-pane">
      <div class="qr-box" :class="{ 'is-scanned': qrStage === 'scanned' }">
        <svg class="qr" viewBox="0 0 25 25" shape-rendering="crispEdges" role="img" aria-label="登录二维码">
          <rect v-for="([x, y], i) in qrRects" :key="i" class="qr-m" :x="x" :y="y" width="1" height="1" />
        </svg>
        <span class="qr-logo"><Icon name="brandChat" :size="14" /></span>
        <Transition name="fade">
          <div v-if="qrStage === 'scanned'" class="qr-done">
            <Icon name="checkCircle" :size="30" /><span>扫描成功</span>
          </div>
        </Transition>
      </div>
      <p class="login-tip"><Icon name="qrCode" :size="16" />打开百度 App，依次点「我的 → 扫一扫」</p>
      <div class="login-links">
        <button type="button" class="link" @click="seed++">刷新二维码</button>
        <button type="button" class="link" @click="simulateScan">演示：模拟手机扫码</button>
      </div>
    </div>

    <!-- 账号登录 -->
    <form v-else-if="method === 'password'" class="login-pane login-form" @submit.prevent="submit()">
      <label class="input">
        <Icon name="user" :size="16" />
        <input v-model="username" placeholder="用户名 / 手机号" autocomplete="username" spellcheck="false" />
      </label>
      <label class="input">
        <Icon name="lock" :size="16" />
        <input
          v-model="password"
          :type="showPwd ? 'text' : 'password'"
          placeholder="密码"
          autocomplete="current-password"
        />
        <button
          class="input-suffix"
          type="button"
          :title="showPwd ? '隐藏密码' : '显示密码'"
          @click.prevent="showPwd = !showPwd"
        >
          <Icon :name="showPwd ? 'eyeOff' : 'eye'" :size="16" />
        </button>
      </label>
      <div class="login-captcha">
        <label class="input grow">
          <Icon name="shieldCheck" :size="16" />
          <input v-model="captcha" placeholder="验证码" maxlength="4" autocomplete="off" spellcheck="false" />
        </label>
        <button class="captcha" type="button" title="看不清？换一张" @click="seed++">
          <i
            v-for="(c, i) in captchaChars"
            :key="seed + '-' + i"
            :style="{ transform: 'rotate(' + tilts[i] + 'deg)' }"
            >{{ c }}</i
          >
        </button>
      </div>
      <button class="btn btn-primary login-submit" type="submit" :disabled="busy">
        <span v-if="busy" class="btn-spinner" />{{ busy ? '登录中…' : '登录' }}
      </button>
      <div class="login-links">
        <button type="button" class="link">忘记密码</button>
        <button type="button" class="link">注册账号</button>
      </div>
    </form>

    <!-- BDUSS -->
    <form v-else class="login-pane login-form" @submit.prevent="submit()">
      <label class="input">
        <Icon name="key" :size="16" />
        <input v-model="bduss" placeholder="粘贴 BDUSS" autocomplete="off" spellcheck="false" />
      </label>
      <p class="login-tip login-help">
        在浏览器登录 tieba.baidu.com → 开发者工具 → Cookie，复制 BDUSS
        的值。第三方客户端常用这种方式登录，凭据只保存在本机。
      </p>
      <button class="btn btn-primary login-submit" type="submit" :disabled="busy">
        <span v-if="busy" class="btn-spinner" />{{ busy ? '登录中…' : '登录' }}
      </button>
    </form>

    <label class="login-agree">
      <input v-model="agreed" type="checkbox" />
      <span>我已阅读并同意<a>《用户协议》</a>和<a>《隐私政策》</a></span>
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
  color: var(--text-1);
  transition:
    filter var(--dur-2),
    opacity var(--dur-2);
}
.qr-m {
  fill: currentColor;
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
}
.qr-done {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  font-size: var(--fs-sm);
  font-weight: 600;
  color: var(--success);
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

/* 账号 / BDUSS */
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
.input-suffix {
  display: grid;
  place-items: center;
  color: var(--text-3);
}
.input-suffix:hover {
  color: var(--text-1);
}
.login-captcha {
  display: flex;
  gap: 10px;
}
.captcha {
  width: 96px;
  height: 36px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  border-radius: var(--radius-sm);
  background: var(--bg-sunken);
  box-shadow: inset 0 0 0 1px var(--stroke);
  font-size: 16px;
  font-weight: 700;
  font-style: italic;
  color: var(--text-2);
  user-select: none;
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
