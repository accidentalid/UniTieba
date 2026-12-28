<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
import { computed } from 'vue'
import { ui, closeModal, type ModalType } from '../../stores/ui'
import AccountModal from './modals/AccountModal.vue'
import BarInfoModal from './modals/BarInfoModal.vue'
import SubReplyModal from './modals/SubReplyModal.vue'
import NewThreadModal from './modals/NewThreadModal.vue'
import UserListModal from './modals/UserListModal.vue'
import BlackUserModal from './modals/BlackUserModal.vue'
import HotkeysModal from './modals/HotkeysModal.vue'
import LightboxModal from './modals/LightboxModal.vue'
import LoginModal from './modals/LoginModal.vue'
import UpdateModal from './modals/UpdateModal.vue'
import IconButton from '../ui/IconButton.vue'
import CaptchaChallenge from '../thread/CaptchaChallenge.vue'

/** 普通弹窗的组件、标题与宽度。看图器单独覆盖在最上层。 */
const META: Record<Exclude<ModalType, 'lightbox'>, { comp: object; title: string; width: number }> = {
  update: { comp: UpdateModal, title: '', width: 392 },
  login: { comp: LoginModal, title: t('登录', 'Log in'), width: 400 },
  miniCaptcha: { comp: CaptchaChallenge, title: t('迷你窗回复验证', 'Verify mini window reply'), width: 500 },
  account: { comp: AccountModal, title: t('账号', 'Account'), width: 420 },
  barInfo: { comp: BarInfoModal, title: t('吧信息', 'About this forum'), width: 440 },
  subReply: { comp: SubReplyModal, title: t('楼中楼', 'Nested replies'), width: 520 },
  hotkeys: { comp: HotkeysModal, title: t('键盘快捷键', 'Keyboard shortcuts'), width: 560 },
  newThread: { comp: NewThreadModal, title: t('发新帖', 'New thread'), width: 560 },
  userList: { comp: UserListModal, title: t('用户列表', 'Users'), width: 440 },
  blackUser: { comp: BlackUserModal, title: t('拉黑管理', 'Blocking settings'), width: 420 }
}

// 大图覆盖原弹窗时，保留其组件、滚动容器与未发送的输入。
const viewer = computed(() => (ui.modal?.type === 'lightbox' ? ui.modal : null))
const base = computed(() => (viewer.value ? ui.coveredModal : ui.modal))
const meta = computed(() => (base.value && base.value.type !== 'lightbox' ? META[base.value.type] : null))
function modalProps(modal: typeof ui.modal) {
  if (!modal) return {}
  const { type: _type, ...rest } = modal
  return rest
}
</script>

<template>
  <Teleport to="body">
    <Transition name="modal">
      <div v-if="base && meta" :inert="!!viewer" class="modal-backdrop" @pointerdown.self="closeModal()">
        <div class="modal" :style="{ width: meta.width + 'px' }">
          <header v-if="meta.title" class="modal-head">
            <h2>{{ meta.title }}</h2>
            <button
              v-if="base.type === 'login' && base.welcome"
              type="button"
              class="btn btn-ghost btn-sm"
              @click="closeModal()"
            >
              {{ t('不想登录，先逛逛', 'Continue as guest') }}
            </button>
            <IconButton v-else icon="close" :title="t('关闭 (Esc)', 'Close (Esc)')" @click="closeModal()" />
          </header>
          <!-- 弹窗都直接调 ui store 的 closeModal，不走事件 -->
          <component :is="meta.comp" v-bind="modalProps(base)" />
        </div>
      </div>
    </Transition>
    <Transition name="modal">
      <div v-if="viewer" class="modal-backdrop is-lightbox" @pointerdown.self="closeModal()">
        <LightboxModal v-bind="modalProps(viewer)" />
      </div>
    </Transition>
  </Teleport>
</template>
