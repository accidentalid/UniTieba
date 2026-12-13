<script setup lang="ts">
/* 发帖安全验证（验证码）：
 * - 类型 6（百度网页交互验证，如 aiCode）：照 Oolong CaptchaPage.kt 在独立网页窗口打开，
 *   验证通过后由 Rust 经 `captcha-passed` 事件把 JSON 串传回来自动重发；
 * - 其余类型（旧式字符验证码）：经 Rust 下载图片字节后由用户输入。 */
import { computed, onBeforeUnmount, onMounted, ref, watch, type PropType } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import Icon from '../ui/Icon.vue'
import { commands, type CaptchaChallenge } from '../../bindings'
import { call, errorMessage } from '../../lib/api'
import { confirmKey } from '../../lib/keyboard.ts'

const props = defineProps({ challenge: { type: Object as PropType<CaptchaChallenge>, required: true } })
const emit = defineEmits<{ submit: [code: string]; cancel: [] }>()

const isWeb = computed(() => props.challenge.vcodeType === '6' && /^https?:\/\//i.test(props.challenge.picUrl))

const code = ref('')
const imgSrc = ref('')
const error = ref('')
const loading = ref(false)
const windowOpen = ref(false)
let unlisten: UnlistenFn[] = []

function revokeImage(): void {
  if (imgSrc.value.startsWith('blob:')) URL.revokeObjectURL(imgSrc.value)
  imgSrc.value = ''
}

async function openWeb(): Promise<void> {
  if (!isTauri()) {
    error.value = '网页安全验证需要在桌面应用内完成'
    return
  }
  error.value = ''
  loading.value = true
  try {
    await call(commands.captchaOpen(props.challenge.picUrl))
    windowOpen.value = true
  } catch (err) {
    windowOpen.value = false
    error.value = errorMessage(err)
  } finally {
    loading.value = false
  }
}

async function loadImage(): Promise<void> {
  revokeImage()
  error.value = ''
  loading.value = true
  try {
    const bytes = await call(commands.getCaptchaImage(props.challenge.picUrl))
    imgSrc.value = URL.createObjectURL(new Blob([new Uint8Array(bytes)]))
  } catch (err) {
    error.value = errorMessage(err)
  } finally {
    loading.value = false
  }
}

function start(): void {
  code.value = ''
  if (isWeb.value) void openWeb()
  else void loadImage()
}

function submit(): void {
  const value = code.value.trim()
  if (value) emit('submit', value)
}

function onCancel(): void {
  if (windowOpen.value && isTauri()) {
    windowOpen.value = false
    void call(commands.captchaClose()).catch(() => undefined)
  }
  emit('cancel')
}

onMounted(async () => {
  if (isTauri()) {
    unlisten = await Promise.all([
      listen<string>('captcha-passed', (event) => {
        windowOpen.value = false
        emit('submit', event.payload)
      }),
      listen('captcha-closed', () => {
        windowOpen.value = false
      })
    ])
  }
  start()
})

watch(
  () => `${props.challenge.vcodeType}:${props.challenge.vcodeMd5}:${props.challenge.picUrl}`,
  () => start()
)

onBeforeUnmount(() => {
  revokeImage()
  for (const stop of unlisten) stop()
  unlisten = []
  if (windowOpen.value && isTauri()) {
    windowOpen.value = false
    void call(commands.captchaClose()).catch(() => undefined)
  }
})
</script>

<template>
  <div v-if="isWeb" class="captcha captcha-web">
    <Icon name="shieldCheck" :size="18" class="captcha-ico" />
    <div class="captcha-msg">
      <b>需要完成安全验证</b>
      <small v-if="error" class="captcha-err">{{ error }}</small>
      <small v-else-if="windowOpen">请在弹出的验证窗口里完成滑块 / 拼图验证，通过后会自动重发</small>
      <small v-else>验证窗口已关闭，可重新打开继续验证</small>
    </div>
    <button class="btn btn-primary btn-sm" type="button" :disabled="loading" @click="openWeb">
      {{ windowOpen ? '重新打开' : '打开验证' }}
    </button>
    <button class="btn btn-ghost btn-sm" type="button" title="取消" @click="onCancel">
      <Icon name="closeSm" :size="12" />
    </button>
  </div>

  <div v-else class="captcha">
    <img v-if="imgSrc" :src="imgSrc" alt="验证码" draggable="false" />
    <span v-else-if="loading" class="captcha-wait">加载中…</span>
    <span v-else-if="error" class="captcha-err">{{ error }}</span>
    <label class="input">
      <Icon name="shieldCheck" :size="16" />
      <input
        v-model="code"
        placeholder="输入验证码，回车确定"
        maxlength="8"
        autocomplete="off"
        spellcheck="false"
        @keydown.enter="confirmKey($event, submit)"
      />
    </label>
    <button class="btn btn-primary btn-sm" type="button" :disabled="!code.trim()" @click="submit">确定</button>
    <button class="btn btn-ghost btn-sm" type="button" title="取消" @click="onCancel">
      <Icon name="closeSm" :size="12" />
    </button>
  </div>
</template>

<style scoped>
.captcha {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}
.captcha-web {
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--bg-sunken);
  box-shadow: 0 0 0 1px var(--stroke);
}
.captcha-ico {
  color: var(--accent);
  flex-shrink: 0;
}
.captcha-msg {
  flex: 1;
  min-width: 0;
}
.captcha-msg b {
  display: block;
  font-size: var(--fs-sm);
  font-weight: 600;
}
.captcha-msg small {
  display: block;
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.captcha-err {
  color: var(--danger, #d93025);
  font-size: var(--fs-xs);
}
.captcha-wait {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.captcha img {
  height: 36px;
  border-radius: var(--radius-sm);
}
.captcha .input {
  flex: 1;
  min-width: 0;
  height: 36px;
  cursor: text;
}
</style>
