<script setup lang="ts">
/* 服务端要求的字符验证码：输入后由调用方带答案重发。 */
import { ref, type PropType } from 'vue'
import Icon from '../ui/Icon.vue'
import type { CaptchaChallenge } from '../../bindings'

const props = defineProps({ challenge: { type: Object as PropType<CaptchaChallenge>, required: true } })
const emit = defineEmits<{ submit: [code: string]; cancel: [] }>()

const code = ref('')

/** 服务端可能给相对地址（如 `/cgi-bin/genimage?…`），补成完整地址。 */
const picUrl = (() => {
  const url = props.challenge.picUrl
  if (/^https?:\/\//i.test(url)) return url
  return url.startsWith('//') ? `https:${url}` : `https://tieba.baidu.com${url}`
})()

function submit() {
  const value = code.value.trim()
  if (value) emit('submit', value)
}
</script>

<template>
  <div class="captcha">
    <img :src="picUrl" alt="验证码" draggable="false" />
    <label class="input">
      <Icon name="shieldCheck" :size="16" />
      <input
        v-model="code"
        placeholder="输入验证码，回车确定"
        maxlength="8"
        autocomplete="off"
        spellcheck="false"
        @keydown.enter.prevent="submit"
      />
    </label>
    <button class="btn btn-primary btn-sm" type="button" :disabled="!code.trim()" @click="submit">确定</button>
    <button class="btn btn-ghost btn-sm" type="button" title="取消" @click="emit('cancel')">
      <Icon name="closeSm" :size="12" />
    </button>
  </div>
</template>

<style scoped>
.captcha {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 8px;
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
