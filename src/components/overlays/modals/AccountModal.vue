<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
/* 账号弹窗：当前账号、切换账号、退出登录。 */
import { computed, ref } from 'vue'
import Icon from '../../ui/Icon.vue'
import { useConfirm } from '../../../composables/useConfirm'
import ToggleSwitch from '../../ui/ToggleSwitch.vue'
import { closeModal, openModal, toast } from '../../../stores/ui'
import { logout, session } from '../../../stores/session'
import { settings } from '../../../stores/settings.ts'
import { avatarUrl } from '../../../lib/format'
import { errorMessage } from '../../../lib/api'

const user = computed(() => session.user)
const busy = ref(false)

function switchAccount(): void {
  closeModal()
  openModal('login')
}

async function performLogout(): Promise<void> {
  busy.value = true
  try {
    const cleared = await logout()
    closeModal()
    toast(
      cleared
        ? t('已退出登录', 'Logged out')
        : t(
            '已退出登录（本机保存的凭据没能清除，重启后可能仍是登录态）',
            'Logged out, but saved credentials could not be cleared. You may be logged back in after restarting.'
          ),
      {
        icon: 'info',
        duration: cleared ? 2400 : 5000
      }
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  } finally {
    busy.value = false
  }
}

/** 退出会清掉本机保存的凭据：点一次进入确认，再点才退出。 */
const { confirming, run: doLogout } = useConfirm(performLogout)
</script>

<template>
  <div class="modal-body">
    <div v-if="user" class="acct-current">
      <img class="avatar" :src="avatarUrl(user.portrait)" alt="" style="width: 52px; height: 52px" />
      <div class="grow">
        <b style="font-size: var(--fs-lg)">{{ user.name }}</b>
        <div class="muted">UID {{ user.uid }}</div>
      </div>
      <span class="badge badge-op">{{ t('当前账号', 'Current account') }}</span>
    </div>
    <div v-else class="acct-current">
      <span class="acct-guest"><Icon name="user" :size="24" /></span>
      <div class="grow">
        <b style="font-size: var(--fs-lg)">{{ t('还没有登录', 'Logged out') }}</b>
        <div class="muted">
          {{ t('登录后可以回复、点赞、收藏和签到', 'Log in to reply, like, save favorites and check in.') }}
        </div>
      </div>
    </div>

    <div class="pop-section" style="padding-left: 0; margin-top: 14px">{{ t('隐私', 'Privacy') }}</div>
    <div class="row">
      <div class="grow">
        <b>{{ t('无痕模式', 'Private browsing') }}</b>
        <div class="muted">
          {{ t('不记录浏览的帖子、吧和搜索词', 'Keep visited threads, forums and searches out of your history.') }}
        </div>
      </div>
      <ToggleSwitch v-model="settings.incognito" />
    </div>

    <div class="acct-actions">
      <button class="btn btn-sm" type="button" @click="switchAccount">
        <Icon name="user" :size="15" />{{ user ? t('登录其他账号', 'Switch account') : t('登录', 'Log in') }}
      </button>
      <button
        v-if="user"
        class="btn btn-sm btn-ghost acct-logout"
        :class="{ 'is-confirm': confirming }"
        type="button"
        :disabled="busy"
        @click="doLogout"
      >
        <span v-if="busy" class="btn-spinner" /><Icon v-else name="exit" :size="15" />{{
          confirming ? t('确认退出？会清除本机保存的登录', 'Log out and clear saved login?') : t('退出登录', 'Log out')
        }}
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
.acct-guest {
  width: 52px;
  height: 52px;
  display: grid;
  place-items: center;
  border-radius: 50%;
  background: var(--bg-subtle);
  color: var(--text-3);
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
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 10px;
  margin-top: 14px;
  padding-top: 14px;
  border-top: 1px solid var(--stroke);
}
.acct-logout {
  color: var(--danger, #d13438);
}
.acct-logout.is-confirm {
  color: var(--hot);
}
.btn-spinner {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid currentColor;
  border-right-color: transparent;
  animation: spin 0.7s linear infinite;
}
.muted {
  color: var(--text-3);
}
.grow {
  flex: 1;
  min-width: 0;
}
</style>
