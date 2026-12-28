<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { computed, ref } from 'vue'
import { copyMcpConfig, mcpBusy, mcpConnection, mcpCopied, toggleMcp } from '../../stores/mcp.ts'
import Icon from '../ui/Icon.vue'
import SegmentedControl from '../ui/SegmentedControl.vue'

type ClientFormat = 'claude' | 'codex' | 'json'
const clients: { value: ClientFormat; label: string }[] = [
  { value: 'claude', label: 'Claude Code' },
  { value: 'codex', label: 'Codex' },
  { value: 'json', label: t('通用 JSON', 'Generic JSON') }
]
const client = ref<ClientFormat>('claude')
const instruction = computed(
  () =>
    ({
      claude: t(
        '在终端运行这条命令。若已添加过，请先运行 claude mcp remove unitieba --scope user。',
        'Run this command in a terminal. If already configured, first run claude mcp remove unitieba --scope user.'
      ),
      codex: t(
        '在 Codex 的 config.toml 中添加或更新以下配置。',
        'Add or update this entry in the Codex config.toml file.'
      ),
      json: t(
        '将 unitieba 合并到客户端的 mcpServers 配置中。',
        'Add unitieba to the mcpServers configuration in your client.'
      )
    })[client.value]
)
const tools = [
  { name: 'search_threads', label: t('按关键词搜帖', 'Search threads by keyword') },
  { name: 'get_posts', label: t('按页读取楼层', 'Read replies by page') },
  { name: 'get_comments', label: t('读取楼中楼', 'Read nested replies') }
]
</script>

<template>
  <section class="mcp">
    <div class="mcp-card">
      <div class="mcp-row">
        <div>
          <div class="mcp-title">
            <b>{{ t('只读服务', 'Read-only service') }}</b>
            <span class="mcp-status" :class="{ running: mcpConnection }" role="status">{{
              mcpConnection ? t('运行中', 'Running') : t('未开启', 'Off')
            }}</span>
          </div>
          <p>
            {{
              t(
                '仅本次有效，退出账号、切换账号或关闭应用后自动停止。',
                'The service stops when you log out, switch accounts or close UniTieba.'
              )
            }}
          </p>
        </div>
        <button
          class="btn btn-sm"
          :class="{ 'btn-primary': !mcpConnection }"
          type="button"
          :disabled="mcpBusy"
          @click="toggleMcp"
        >
          {{ mcpConnection ? t('关闭服务', 'Stop service') : t('本次开启', 'Start for this session') }}
        </button>
      </div>
      <template v-if="mcpConnection">
        <div class="mcp-row">
          <div>
            <b>{{ t('服务地址 · Streamable HTTP', 'Endpoint · Streamable HTTP') }}</b>
            <code>{{ mcpConnection.url }}</code>
          </div>
          <button class="btn btn-sm" type="button" :disabled="mcpBusy" @click="copyMcpConfig('url')">
            {{ mcpCopied === 'url' ? t('已复制', 'Copied') : t('复制地址', 'Copy URL') }}
          </button>
        </div>
        <div class="mcp-row">
          <div>
            <b>Authorization</b>
            <code>Bearer ••••••••</code>
          </div>
          <button class="btn btn-sm" type="button" :disabled="mcpBusy" @click="copyMcpConfig('authorization')">
            {{ mcpCopied === 'authorization' ? t('已复制', 'Copied') : t('复制值', 'Copy value') }}
          </button>
        </div>
      </template>
    </div>

    <h2>{{ t('接入客户端', 'Connect a client') }}</h2>
    <div v-if="mcpConnection" class="mcp-card mcp-config">
      <SegmentedControl
        v-model="client"
        :options="clients"
        :aria-label="t('客户端配置格式', 'Client configuration format')"
      />
      <p>{{ instruction }}</p>
      <pre>{{ mcpConnection[client] }}</pre>
      <div class="mcp-actions">
        <p>
          {{
            t(
              '复制时包含完整配置。重新开启服务后，请更新配置。',
              'Copy includes the full configuration. Update it each time you restart the service.'
            )
          }}
        </p>
        <button class="btn btn-sm" type="button" :disabled="mcpBusy" @click="copyMcpConfig(client)">
          <Icon name="copy" :size="14" />{{
            mcpCopied === client
              ? t('已复制', 'Copied')
              : client === 'claude'
                ? t('复制命令', 'Copy command')
                : t('复制配置', 'Copy configuration')
          }}
        </button>
      </div>
    </div>
    <p v-else class="mcp-off">
      {{
        t(
          '开启后可查看 Claude Code 命令、Codex 配置和通用 JSON。',
          'Start the service to see the Claude Code command, Codex configuration and generic JSON.'
        )
      }}
    </p>

    <h2>{{ t('可用工具', 'Available tools') }}</h2>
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
