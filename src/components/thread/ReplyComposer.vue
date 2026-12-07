<script setup>
import { ref, nextTick } from 'vue'
import Icon from '../ui/Icon.vue'
import LevelBadge from '../ui/LevelBadge.vue'
import { addReply } from '../../stores/content.js'
import { CURRENT_USER } from '../../lib/data.js'
import { EMOJIS } from '../../lib/assets.js'
import { settings } from '../../stores/settings.js'

const props = defineProps({ threadId: { type: String, required: true }, forum: { type: Object, default: null } })
const emit = defineEmits(['sent'])

const text = ref('')
const focus = ref(false)
const target = ref(null) // floor being replied to
const showEmoji = ref(false)
const input = ref(null)

function autoGrow() {
  const el = input.value
  if (!el) return
  el.style.height = 'auto'
  el.style.height = Math.min(220, el.scrollHeight) + 'px'
}
function focusWith(fl) {
  target.value = fl ? { floor: fl.floor, author: fl.author } : null
  focus.value = true
  nextTick(() => {
    input.value && input.value.focus()
    input.value && input.value.scrollIntoView({ behavior: 'smooth', block: 'center' })
  })
}
function insertEmoji(em) {
  const el = input.value
  const at = el ? el.selectionStart : text.value.length
  text.value = text.value.slice(0, at) + `[${em.name}]` + text.value.slice(el ? el.selectionEnd : at)
  nextTick(() => {
    el && el.focus()
    el && el.setSelectionRange(at + em.name.length + 2, at + em.name.length + 2)
    autoGrow()
  })
}
function send() {
  const v = text.value.trim()
  if (!v) return
  addReply(props.threadId, target.value ? target.value.floor : 1, v, target.value ? target.value.author : null)
  text.value = ''
  target.value = null
  nextTick(autoGrow)
  emit('sent')
}
function onBlur() {
  setTimeout(() => (focus.value = !!text.value.trim() || showEmoji.value), 120)
}
defineExpose({ focusWith })
</script>

<template>
  <div class="composer" :class="{ 'is-focus': focus || text }" @click.prevent="">
    <div v-if="target" class="quote">
      回复 #{{ target.floor }} @{{ target.author }}
      <button class="icon-btn icon-btn-sm" type="button" title="取消" @click="target = null">
        <Icon name="closeSm" :size="12" />
      </button>
    </div>
    <div class="row">
      <img class="avatar" :src="CURRENT_USER.avatar" alt="" style="width: 34px; height: 34px" />
      <textarea
        ref="input"
        v-model="text"
        rows="1"
        class="composer-input selectable"
        :placeholder="focus ? '写下你的回复… (Ctrl+Enter 发送)' : '写下你的回复…'"
        @focus="focus = true"
        @blur="onBlur"
        @input="autoGrow"
        @keydown.ctrl.enter="send"
      ></textarea>
      <button class="btn btn-primary btn-sm send" type="button" :disabled="!text.trim()" @click="send">
        <Icon name="send" :size="14" />回复
      </button>
    </div>
    <div v-if="focus" class="tools">
      <button
        class="icon-btn icon-btn-sm"
        type="button"
        title="表情"
        :class="{ 'is-active': showEmoji }"
        @click="showEmoji = !showEmoji"
      >
        <Icon name="smile" :size="16" />
      </button>
      <button class="icon-btn icon-btn-sm" type="button" title="插入图片（原型）">
        <Icon name="imageAdd" :size="16" />
      </button>
      <span class="me"><LevelBadge v-if="forum" :level="9" :title="forum.title" /></span>
      <span class="grow" />
      <span class="hint"><Icon name="shieldCheck" :size="14" />文明发言，共同维护良好讨论氛围</span>
    </div>
    <div v-if="showEmoji" class="emoji-row">
      <button v-for="em in EMOJIS" :key="em.name" class="emoji" type="button" :title="em.name" @click="insertEmoji(em)">
        <img :src="em.uri" :alt="em.name" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.composer {
  margin-top: 16px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  transition:
    background var(--dur-1),
    box-shadow var(--dur-1);
}
.composer.is-focus {
  background: var(--bg-surface);
  box-shadow:
    0 0 0 1px var(--accent-border),
    var(--shadow-sm);
}
.quote {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-bottom: 6px;
  padding: 2px 4px 2px 10px;
  border-radius: var(--radius-pill);
  background: var(--accent-soft);
  color: var(--accent);
  font-size: var(--fs-xs);
}
.row {
  display: flex;
  align-items: flex-end;
  gap: 10px;
}
.composer-input {
  flex: 1;
  min-height: 34px;
  max-height: 220px;
  padding: 7px 0 0;
  border: 0;
  outline: 0;
  resize: none;
  background: transparent;
  font-size: var(--fs-sm);
  line-height: 1.6;
  color: var(--text-1);
}
.composer-input::placeholder {
  color: var(--text-3);
}
.send {
  flex-shrink: 0;
}
.tools {
  display: flex;
  align-items: center;
  gap: 2px;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--stroke);
}
.me {
  margin-left: 6px;
  display: inline-flex;
}
.grow {
  flex: 1;
}
.hint {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: var(--fs-2xs);
  color: var(--text-3);
}
.emoji-row {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid var(--stroke);
}
.emoji {
  width: 30px;
  height: 30px;
  border-radius: 6px;
  display: grid;
  place-items: center;
}
.emoji:hover {
  background: var(--bg-subtle-hover);
}
.emoji img {
  width: 20px;
  height: 20px;
}
</style>
