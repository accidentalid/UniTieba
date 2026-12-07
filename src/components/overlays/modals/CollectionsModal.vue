<script setup>
import { ref, computed } from 'vue'
import Icon from '../../ui/Icon.vue'
import {
  content,
  addCollection,
  removeCollection,
  toggleThreadInCollection,
  thread,
  forum
} from '../../../stores/content.js'
import { toast } from '../../../stores/ui'

const props = defineProps({ threadId: { type: String, required: true } })
const title = ref('')
const list = computed(() =>
  content.collections.map((c) => {
    const t = c.threadId ? thread(c.threadId) : null
    return { ...c, count: c.threadId ? 1 : 0, cover: t ? forum(t.forumId)?.avatar : null }
  })
)
function create() {
  const v = title.value.trim()
  if (!v) return
  const id = addCollection(v)
  toggleThreadInCollection(props.threadId, id)
  title.value = ''
}
function toggle(id) {
  toggleThreadInCollection(props.threadId, id)
}
function del(id) {
  removeCollection(id)
  toast('集锦已删除', { icon: 'delete' })
}
</script>

<template>
  <div class="modal-body">
    <div class="new">
      <div class="input grow">
        <Icon name="addCircle" :size="16" />
        <input v-model="title" placeholder="新建集锦，例如：CS2 饰品观察" @keydown.enter="create" />
      </div>
      <button class="btn btn-sm" type="button" :disabled="!title.trim()" @click="create">创建并加入</button>
    </div>
    <div class="pop-section" style="padding-left: 0">我的集锦</div>
    <div class="cols">
      <div
        v-for="c in list"
        :key="c.id"
        class="col"
        :class="{ 'is-on': c.threadId === threadId }"
        role="button"
        tabindex="0"
        @click="toggle(c.id)"
        @keydown.enter="toggle(c.id)"
      >
        <img
          v-if="c.cover"
          class="avatar"
          :src="c.cover"
          alt=""
          style="width: 32px; height: 32px; border-radius: 8px"
        />
        <span v-else class="ph"><Icon name="collections" :size="18" /></span>
        <span class="grow">
          <b>{{ c.title }}</b>
          <span class="muted">{{ c.threadId ? '1 个帖子' : '空' }}</span>
        </span>
        <Icon :name="c.threadId === threadId ? 'checkCircle' : 'addCircle'" :size="18" class="state" />
        <button class="icon-btn icon-btn-sm" type="button" title="删除集锦" @click.stop="del(c.id)">
          <Icon name="closeSm" :size="12" />
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.new {
  display: flex;
  gap: 8px;
  align-items: center;
}
.grow {
  flex: 1;
  min-width: 0;
}
.cols {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.col {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
  cursor: pointer;
}
.col:hover {
  background: var(--bg-subtle-hover);
}
.col.is-on {
  background: var(--accent-soft);
}
.ph {
  width: 32px;
  height: 32px;
  border-radius: 8px;
  display: grid;
  place-items: center;
  background: var(--bg-sunken-2);
  color: var(--text-3);
}
.col b {
  display: block;
  font-size: var(--fs-sm);
  font-weight: 600;
}
.muted {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.state {
  color: var(--text-3);
}
.col.is-on .state {
  color: var(--accent);
}
</style>
