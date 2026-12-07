<script setup>
import { computed, ref } from 'vue'
import Icon from '../../ui/Icon.vue'
import LevelBadge from '../../ui/LevelBadge.vue'
import { thread, ts, addReply, forum } from '../../../stores/content.js'
import { settings } from '../../../stores/settings.js'
import { CURRENT_USER } from '../../../lib/data.js'

const props = defineProps({
  threadId: { type: String, required: true },
  floor: { type: Number, required: true },
  narrative: { type: Boolean, default: false }
})
const t = computed(() => thread(props.threadId))
const f = computed(() => t.value && t.value.floors.find((x) => x.floor === props.floor))

/** Chain of sub-replies connected through replyToId, starting from the anchor floor's replies. */
const chain = computed(() => {
  const list = f.value ? f.value.subposts : []
  if (!props.narrative) return list
  const ids = new Set()
  for (const s of list) if (s.replyToId) ids.add(s.replyToId)
  // keep every sub-reply that is part of any reply relation (either side)
  return list.filter((s) => s.replyToId || ids.has(s.id))
})
const replyingTo = ref(null)
const text = ref('')
const forumOf = computed(() => (t.value ? forum(t.value.forumId) : null))

function reply(s) {
  replyingTo.value = s
}
function send() {
  if (!text.value.trim() || !t.value) return
  addReply(props.threadId, props.floor, text.value, replyingTo.value ? replyingTo.value.author : null)
  text.value = ''
  replyingTo.value = null
}
</script>

<template>
  <div v-if="f" class="modal-body">
    <div class="sr-floor">
      <img class="avatar" :src="f.avatar" alt="" style="width: 32px; height: 32px" />
      <div class="grow">
        <b>{{ f.author }}</b>
        <span class="muted">#{{ f.floor }} · {{ f.time }}</span>
        <div class="sr-quote">{{ f.text }}</div>
      </div>
    </div>
    <div v-if="narrative" class="sr-note">
      <Icon name="spark" :size="14" />已聚焦这条对话叙事线（高亮为互相回复的部分）
    </div>

    <div class="sr-list">
      <div v-for="s in chain" :key="s.id" class="sr" :class="{ 'is-chain': narrative && s.replyToId }">
        <img class="avatar" :src="s.avatar" alt="" style="width: 26px; height: 26px" />
        <div class="grow">
          <div class="sr-head">
            <b :class="{ op: s.isOp }">{{ s.author }}</b>
            <span v-if="s.isOp" class="badge badge-op">楼主</span>
            <span class="muted">{{ s.time }}</span>
            <button class="sr-reply" type="button" @click="reply(s)">回复</button>
          </div>
          <div v-if="s.replyToAuthor" class="sr-to">
            回复 <b>{{ s.replyToAuthor }}</b>
          </div>
          <div class="sr-text selectable">{{ s.text }}</div>
        </div>
      </div>
      <div v-if="!chain.length" class="empty" style="padding: 24px">还没有楼中楼回复</div>
    </div>

    <div v-if="settings.enableReply" class="sr-composer">
      <div v-if="replyingTo" class="sr-to-tag">
        回复 <b>{{ replyingTo.author }}</b><button
          class="icon-btn icon-btn-sm"
          type="button"
          @click="replyingTo = null"
        >
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
      <div class="input">
        <input v-model="text" placeholder="写下你的回复…" @keydown.enter="send" />
        <button class="btn btn-primary btn-sm" type="button" :disabled="!text.trim()" @click="send">
          <Icon name="send" :size="14" />回复
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.sr-floor {
  display: flex;
  gap: 10px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
}
.sr-quote {
  margin-top: 4px;
  font-size: var(--fs-sm);
  color: var(--text-2);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.muted {
  color: var(--text-3);
  font-size: var(--fs-xs);
  margin-left: 6px;
}
.grow {
  flex: 1;
  min-width: 0;
}
.sr-note {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 12px 0 4px;
  font-size: var(--fs-xs);
  color: var(--accent);
}
.sr-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 46vh;
  overflow: auto;
  padding: 4px 0;
}
.sr {
  display: flex;
  gap: 10px;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
}
.sr:hover {
  background: var(--bg-subtle);
}
.sr.is-chain {
  background: var(--accent-soft);
}
.sr-head {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--fs-sm);
}
.sr-head .op {
  color: var(--accent);
}
.sr-reply {
  margin-left: auto;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.sr-reply:hover {
  color: var(--accent);
}
.sr-to {
  font-size: var(--fs-xs);
  color: var(--text-3);
  margin-top: 2px;
}
.sr-to b {
  color: var(--text-2);
  font-weight: 500;
}
.sr-text {
  font-size: var(--fs-sm);
  line-height: 1.6;
  margin-top: 2px;
}
.sr-composer {
  margin-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.sr-to-tag {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  align-self: flex-start;
  padding: 2px 4px 2px 8px;
  border-radius: var(--radius-pill);
  background: var(--accent-soft);
  color: var(--accent);
  font-size: var(--fs-xs);
}
</style>
