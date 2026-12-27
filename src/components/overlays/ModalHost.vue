<script setup lang="ts">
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

/** 普通弹窗的组件、标题与宽度。看图器单独覆盖在最上层。 */
const META: Record<Exclude<ModalType, 'lightbox'>, { comp: object; title: string; width: number }> = {
  update: { comp: UpdateModal, title: '', width: 392 },
  login: { comp: LoginModal, title: '登录', width: 400 },
  account: { comp: AccountModal, title: '账号', width: 420 },
  barInfo: { comp: BarInfoModal, title: '吧信息', width: 440 },
  subReply: { comp: SubReplyModal, title: '楼中楼', width: 520 },
  hotkeys: { comp: HotkeysModal, title: '键盘快捷键', width: 560 },
  newThread: { comp: NewThreadModal, title: '发新帖', width: 560 },
  userList: { comp: UserListModal, title: '用户列表', width: 440 },
  blackUser: { comp: BlackUserModal, title: '拉黑管理', width: 420 }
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
              不想登录，先逛逛
            </button>
            <IconButton v-else icon="close" title="关闭 (Esc)" @click="closeModal()" />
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
