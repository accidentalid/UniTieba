<script setup lang="ts">
/* Dev-only IPC probe: exercises the typed bindings end to end against the real backend
   (inside Tauri) or the mock backend (plain browser). Opened with ?ipc=1. */
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { commands } from '../bindings'
import type { ErrorPayload, ThreadPage, ThreadSort } from '../bindings'
import { describeError, toErrorPayload } from '../lib/ipc'
import type { CommandOutcome } from '../lib/ipc'

const props = defineProps<{ onClose: () => void }>()

const fname = ref('csgo')
const page = ref(1)
const pageSize = ref(20)
const sort = ref<ThreadSort>('reply')
const isGood = ref(false)
const loading = ref(false)
const elapsedMs = ref<number | null>(null)
const result = ref<ThreadPage | null>(null)
const failure = ref<ErrorPayload | null>(null)
// 运行时层自己抛出的异常（Error 实例）会越过 status 包装，单独显示；
// 没走到命令体的失败多以字符串落在 error 位，由 toErrorPayload 归一化为 framework
const transportError = ref<string | null>(null)

const runtime = isTauri() ? 'Tauri · 真实后端' : '浏览器 · mock 后端'

let seq = 0

async function run(): Promise<void> {
  const mine = ++seq
  loading.value = true
  elapsedMs.value = null
  result.value = null
  failure.value = null
  transportError.value = null
  const started = performance.now()
  try {
    // 真实运行时的框架错误以字符串落在 error 位：先按 unknown 接住，再归一化
    const outcome: CommandOutcome<ThreadPage> = await commands.getThreads(
      fname.value.trim(),
      page.value,
      pageSize.value,
      sort.value,
      isGood.value
    )
    if (mine !== seq) return // 期间又发起了新请求，丢弃过期结果
    elapsedMs.value = Math.round(performance.now() - started)
    if (outcome.status === 'ok') result.value = outcome.data
    else failure.value = toErrorPayload(outcome.error)
  } catch (e) {
    if (mine !== seq) return
    elapsedMs.value = Math.round(performance.now() - started)
    transportError.value = describeError(e)
  } finally {
    if (mine === seq) loading.value = false
  }
}

function onKey(e: KeyboardEvent): void {
  if (e.key === 'Escape') props.onClose()
}

onMounted(() => {
  window.addEventListener('keydown', onKey)
  void run()
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
})
</script>

<template>
  <section class="ipc-probe" aria-label="IPC 探针">
    <header class="probe-head">
      <span class="probe-name">IPC 探针 · get_threads</span>
      <span class="probe-runtime">{{ runtime }}</span>
      <button class="probe-close" type="button" title="关闭 (Esc)" @click="onClose">×</button>
    </header>

    <form class="probe-form" @submit.prevent="run">
      <label
        >吧名
        <input v-model="fname" class="probe-input fname" />
      </label>
      <label
        >页码
        <input v-model.number="page" class="probe-input" type="number" min="1" />
      </label>
      <label
        >条数
        <input v-model.number="pageSize" class="probe-input" type="number" min="1" max="100" />
      </label>
      <label
        >排序
        <select v-model="sort" class="probe-input">
          <option value="reply">回复</option>
          <option value="create">发布</option>
          <option value="hot">热门</option>
        </select>
      </label>
      <label class="probe-check"><input v-model="isGood" type="checkbox" />只看精华</label>
      <button class="probe-run" type="submit" :disabled="loading">
        {{ loading ? '请求中…' : '调用' }}
      </button>
    </form>

    <p class="probe-status" data-probe-status>
      <span v-if="elapsedMs !== null">{{ elapsedMs }} ms · </span>
      <span v-if="result" class="ok">ok · {{ result.threads.length }} 条</span>
      <span v-else-if="failure" class="bad">
        <!-- 业务码只在接口报错时才有，非接口错误不显示空的方括号 -->
        error · {{ failure.kind }}<template v-if="failure.code !== null"> [{{ failure.code }}]</template>
        {{ failure.message }}
      </span>
      <span v-else-if="transportError" class="bad">框架错误 · {{ transportError }}</span>
      <span v-else>等待调用</span>
    </p>

    <div v-if="result" class="probe-body">
      <div class="probe-meta">
        {{ result.forum.name }} (fid={{ result.forum.id }}) · 第 {{ result.page.currentPage }}/{{
          result.page.totalPage
        }}
        页 · 共 {{ result.page.totalCount }} 帖
      </div>
      <ol class="probe-list">
        <li v-for="t in result.threads" :key="t.id" class="probe-row">
          <span class="probe-flags">
            <i v-if="t.isTop">顶</i>
            <i v-if="t.isGood">精</i>
          </span>
          <span class="probe-thread-title">{{ t.title || '(无标题)' }}</span>
          <span class="probe-meta">{{ t.authorName || '-' }} · 回复 {{ t.replyNum }} · 赞 {{ t.agree }}</span>
        </li>
      </ol>
    </div>
  </section>
</template>

<style scoped>
.ipc-probe {
  position: fixed;
  right: 16px;
  bottom: 16px;
  z-index: 1000;
  display: flex;
  flex-direction: column;
  width: min(460px, calc(100vw - 32px));
  max-height: 72vh;
  background: var(--bg-surface);
  border: 1px solid var(--layer-border);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-lg);
  color: var(--text-1);
  font-size: 13px;
}
.probe-head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  border-bottom: 1px solid var(--stroke);
}
.probe-name {
  font-weight: 600;
}
.probe-runtime {
  flex: 1;
  color: var(--text-3);
  font-size: 12px;
}
.probe-close {
  border: 0;
  background: transparent;
  color: var(--text-2);
  font-size: 18px;
  line-height: 1;
  cursor: pointer;
}
.probe-form {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 8px;
  padding: 10px 12px;
}
.probe-form label {
  display: flex;
  flex-direction: column;
  gap: 4px;
  color: var(--text-2);
  font-size: 12px;
}
.probe-input {
  height: 28px;
  padding: 0 6px;
  background: var(--bg-input);
  border: 1px solid var(--stroke-strong);
  border-radius: var(--radius-xs);
  color: var(--text-1);
  font: inherit;
}
.probe-input.fname {
  width: 90px;
}
.probe-check {
  flex-direction: row !important;
  align-items: center;
  height: 28px;
}
.probe-run {
  height: 28px;
  padding: 0 12px;
  background: var(--accent);
  border: 0;
  border-radius: var(--radius-xs);
  color: var(--on-accent);
  font: inherit;
  cursor: pointer;
}
.probe-run:disabled {
  opacity: 0.6;
  cursor: default;
}
.probe-status {
  margin: 0;
  padding: 0 12px 8px;
  color: var(--text-2);
  font-family: var(--font-mono);
  font-size: 12px;
}
.probe-status .ok {
  color: var(--success);
}
.probe-status .bad {
  color: var(--danger);
}
.probe-body {
  overflow: auto;
  padding: 0 12px 10px;
}
.probe-meta {
  color: var(--text-3);
  font-size: 12px;
}
.probe-list {
  margin: 6px 0 0;
  padding: 0;
  list-style: none;
}
.probe-row {
  display: flex;
  gap: 6px;
  align-items: baseline;
  padding: 4px 0;
  border-top: 1px solid var(--bg-subtle);
}
.probe-flags {
  flex: none;
  display: inline-flex;
  gap: 2px;
}
.probe-flags i {
  padding: 0 4px;
  background: var(--accent-soft);
  border-radius: 3px;
  color: var(--accent);
  font-size: 11px;
  font-style: normal;
}
.probe-thread-title {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
