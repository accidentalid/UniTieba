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
import IconButton from '../ui/IconButton.vue'

/** 每种弹窗的组件、标题与宽度；`bare` 的不带头部（大图浏览）。与 stores/ui.ts 的 ModalType 保持一致。 */
const META: Record<ModalType, { comp: object; title: string; width: number | 'auto'; bare?: boolean }> = {
  login: { comp: LoginModal, title: '登录', width: 400 },
  account: { comp: AccountModal, title: '账号', width: 420 },
  barInfo: { comp: BarInfoModal, title: '吧信息', width: 440 },
  subReply: { comp: SubReplyModal, title: '楼中楼', width: 520 },
  hotkeys: { comp: HotkeysModal, title: '键盘快捷键', width: 560 },
  lightbox: { comp: LightboxModal, title: '', width: 'auto', bare: true },
  newThread: { comp: NewThreadModal, title: '发新帖', width: 560 },
  userList: { comp: UserListModal, title: '用户列表', width: 440 },
  blackUser: { comp: BlackUserModal, title: '拉黑管理', width: 420 }
}

const meta = computed(() => (ui.modal ? META[ui.modal.type] : null))
const props = computed(() => {
  if (!ui.modal) return {}
  const { type: _type, ...rest } = ui.modal
  return rest
})
// 数字是像素，'auto' 原样
const width = computed(() => {
  const value = meta.value?.width ?? 'auto'
  return typeof value === 'number' ? `${value}px` : value
})
</script>

<template>
  <Teleport to="body">
    <Transition name="modal">
      <div
        v-if="ui.modal && meta"
        class="modal-backdrop"
        :class="{ 'is-lightbox': meta.bare }"
        @pointerdown.self="closeModal()"
      >
        <component :is="meta.comp" v-if="meta.bare" v-bind="props" />
        <div v-else class="modal" :style="{ width }">
          <header v-if="meta.title" class="modal-head">
            <h2>{{ meta.title }}</h2>
            <button
              v-if="ui.modal.type === 'login' && ui.modal.welcome"
              type="button"
              class="btn btn-ghost btn-sm"
              @click="closeModal()"
            >
              不想登录，先逛逛
            </button>
            <IconButton v-else icon="close" title="关闭 (Esc)" @click="closeModal()" />
          </header>
          <!-- 弹窗都直接调 ui store 的 closeModal，不走事件 -->
          <component :is="meta.comp" v-bind="props" />
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
