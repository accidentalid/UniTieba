<script setup>
import { computed } from 'vue'
import Icon from '../../ui/Icon.vue'
import ToggleSwitch from '../../ui/ToggleSwitch.vue'
import { CURRENT_USER, MOCK_USERS } from '../../../lib/data.js'
import { ui, toast, closeModal, openModal } from '../../../stores/ui'
import { settings } from '../../../stores/settings.js'

const others = computed(() => MOCK_USERS.filter((u) => u.id !== CURRENT_USER.id))

/** 原型里的退出：标题栏换成「登录」按钮，并直接弹出登录框 */
function logout() {
  closeModal()
  ui.loggedOut = true
  toast('已退出登录', { icon: 'info' })
  setTimeout(() => openModal('login'), 320)
}
</script>

<template>
  <div class="modal-body">
    <div class="acct-current">
      <img class="avatar" :src="CURRENT_USER.avatar" alt="" style="width: 52px; height: 52px" />
      <div class="grow">
        <b style="font-size: var(--fs-lg)">{{ CURRENT_USER.name }}</b>
        <div class="muted">{{ CURRENT_USER.id }} · 贴吧龄 {{ CURRENT_USER.age }} · 获赞 {{ CURRENT_USER.likes }}</div>
      </div>
      <span class="badge badge-op">当前账号</span>
    </div>

    <div class="pop-section" style="padding-left: 0">切换账号（原型演示）</div>
    <div class="acct-list">
      <button
        v-for="u in others"
        :key="u.id"
        class="pop-item acct"
        type="button"
        @click="toast(`已切换到 ${u.name}（原型）`, { icon: 'user' })"
      >
        <img class="avatar" :src="u.avatar" alt="" style="width: 32px; height: 32px" />
        <span class="grow">
          <b>{{ u.name }}</b>
          <span class="muted">{{ u.id }} · 粉丝 {{ u.fans }}</span>
        </span>
      </button>
    </div>

    <div class="pop-section" style="padding-left: 0; margin-top: 14px">隐私</div>
    <div class="row">
      <div class="grow">
        <b>无痕模式</b>
        <div class="muted">开启后不记录浏览历史</div>
      </div>
      <ToggleSwitch v-model="settings.incognito" />
    </div>

    <div class="acct-actions">
      <button class="btn btn-sm" type="button" @click="openModal('login')">
        <Icon name="user" :size="15" />登录其他账号
      </button>
      <button class="btn btn-sm btn-ghost acct-logout" type="button" @click="logout">
        <Icon name="exit" :size="15" />退出登录
      </button>
    </div>
  </div>
</template>

<style scoped>
.acct-current {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
}
.acct-current .muted {
  font-size: var(--fs-xs);
  color: var(--text-3);
  margin-top: 2px;
}
.acct-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.acct {
  height: auto;
  padding: 8px 10px;
}
.acct .muted {
  display: block;
  font-size: var(--fs-xs);
}
.row {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 10px 2px;
  font-size: var(--fs-sm);
}
.acct-actions {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  margin-top: 14px;
  padding-top: 14px;
  border-top: 1px solid var(--stroke);
}
.acct-logout {
  color: var(--danger, #d13438);
}
.muted {
  color: var(--text-3);
}
.grow {
  flex: 1;
  min-width: 0;
}
</style>
