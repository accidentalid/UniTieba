<script setup lang="ts">
import { computed, ref } from 'vue'
import { copyMcpConfig, mcpBusy, mcpConnection, mcpCopied, toggleMcp } from '../../stores/mcp.ts'
import Icon from '../ui/Icon.vue'
import SegmentedControl from '../ui/SegmentedControl.vue'

type ClientFormat = 'claude' | 'codex' | 'json'
const clients: { value: ClientFormat; label: string }[] = [
  { value: 'claude', label: 'Claude Code' },
  { value: 'codex', label: 'Codex' },
  { value: 'json', label: '通用 JSON' }
]
const client = ref<ClientFormat>('claude')
const instruction = computed(
  () =>
    ({
      claude: '在终端运行这条命令。若已添加过，请先运行 claude mcp remove unitieba --scope user。',
      codex: '在 Codex 的 config.toml 中添加或更新以下配置。',
      json: '将 unitieba 合并到客户端的 mcpServers 配置中。'
    })[client.value]
)
const tools = [
  { name: 'search_threads', label: '按关键词搜帖' },
  { name: 'get_posts', label: '按页读取楼层' },
  { name: 'get_comments', label: '读取楼中楼' }
]
</script>

<template>
  <section class="mcp">
    <div class="mcp-card">
      <div class="mcp-row">
        <div>
          <div class="mcp-title">
            <b>只读服务</b>
            <span class="mcp-status" :class="{ running: mcpConnection }" role="status">{{
              mcpConnection ? '运行中' : '未开启'
            }}</span>
          </div>
          <p>仅本次有效，退出账号、切换账号或关闭应用后自动停止。</p>
        </div>
        <button
          class="btn btn-sm"
          :class="{ 'btn-primary': !mcpConnection }"
          type="button"
          :disabled="mcpBusy"
          @click="toggleMcp"
        >
          {{ mcpConnection ? '关闭服务' : '本次开启' }}
        </button>
      </div>
      <template v-if="mcpConnection">
        <div class="mcp-row">
          <div>
            <b>服务地址 · Streamable HTTP</b>
            <code>{{ mcpConnection.url }}</code>
          </div>
          <button class="btn btn-sm" type="button" :disabled="mcpBusy" @click="copyMcpConfig('url')">
            {{ mcpCopied === 'url' ? '已复制' : '复制地址' }}
          </button>
        </div>
        <div class="mcp-row">
          <div>
            <b>Authorization</b>
            <code>Bearer ••••••••</code>
          </div>
          <button class="btn btn-sm" type="button" :disabled="mcpBusy" @click="copyMcpConfig('authorization')">
            {{ mcpCopied === 'authorization' ? '已复制' : '复制值' }}
          </button>
        </div>
      </template>
    </div>

    <h2>接入客户端</h2>
    <div v-if="mcpConnection" class="mcp-card mcp-config">
      <SegmentedControl v-model="client" :options="clients" aria-label="客户端配置格式" />
      <p>{{ instruction }}</p>
      <pre>{{ mcpConnection[client] }}</pre>
      <div class="mcp-actions">
        <p>复制时包含完整配置。重新开启服务后，请更新配置。</p>
        <button class="btn btn-sm" type="button" :disabled="mcpBusy" @click="copyMcpConfig(client)">
          <Icon name="copy" :size="14" />{{
            mcpCopied === client ? '已复制' : client === 'claude' ? '复制命令' : '复制配置'
          }}
        </button>
      </div>
    </div>
    <p v-else class="mcp-off">开启后可查看 Claude Code 命令、Codex 配置和通用 JSON。</p>

    <h2>可用工具</h2>
    <div class="mcp-card">
      <div v-for="tool in tools" :key="tool.name" class="mcp-row mcp-tool">
        <b>{{ tool.label }}</b>
        <code>{{ tool.name }}</code>
      </div>
    </div>
  </section>
</template>

<style scoped>
.mcp {
  min-width: 0;
  font-size: var(--fs-sm);
}
.mcp-card {
  padding: 2px 18px;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  box-shadow: 0 0 0 1px var(--stroke);
}
.mcp-row,
.mcp-actions,
.mcp-title {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.mcp-title {
  justify-content: flex-start;
  flex-wrap: wrap;
  gap: 8px;
}
.mcp-row {
  padding: 12px 0;
}
.mcp-row + .mcp-row {
  border-top: 1px solid var(--stroke);
}
.mcp-row > div {
  min-width: 0;
}
.mcp-status {
  display: inline-flex;
  gap: 5px;
  align-items: center;
  padding: 2px 8px;
  font-size: var(--fs-xs);
  border-radius: var(--radius-pill);
  color: var(--text-2);
  background: var(--bg-subtle);
}
.mcp-status::before {
  content: '';
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
}
.mcp-status.running {
  background: var(--success-soft);
  color: var(--success);
}
.mcp p {
  margin: 4px 0 0;
  color: var(--text-2);
  font-size: var(--fs-xs);
  line-height: 1.55;
}
.mcp h2 {
  font-size: var(--fs-sm);
  font-weight: 600;
  margin: 20px 0 10px;
}
.mcp code,
.mcp pre {
  display: block;
  font: var(--fs-xs)/1.55 var(--font-mono);
  overflow-wrap: anywhere;
  white-space: pre-wrap;
  user-select: text;
  color: var(--text-2);
}
.mcp code {
  margin-top: 3px;
}
.mcp pre {
  background: var(--bg-sunken);
  padding: 12px;
  border-radius: var(--radius-sm);
  margin: 0;
  color: var(--text-1);
}
.mcp-config {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 10px;
  padding: 16px 18px;
}
.mcp-config :deep(.seg) {
  justify-self: start;
  max-width: 100%;
}
.mcp-config p,
.mcp-tool code {
  margin: 0;
}
.mcp-tool,
.mcp-actions {
  flex-wrap: wrap;
}
.mcp-tool b {
  font-weight: 500;
}
.mcp .btn {
  flex-shrink: 0;
}
.mcp .mcp-off {
  background: var(--bg-sunken);
  border-radius: var(--radius-sm);
  padding: 12px 16px;
}
</style>
