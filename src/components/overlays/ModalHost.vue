<script setup>
import { computed } from 'vue'
import { ui, closeModal } from '../../stores/ui'
import AccountModal from './modals/AccountModal.vue'
import BarInfoModal from './modals/BarInfoModal.vue'
import SubReplyModal from './modals/SubReplyModal.vue'
import HotkeysModal from './modals/HotkeysModal.vue'
import LightboxModal from './modals/LightboxModal.vue'
import LoginModal from './modals/LoginModal.vue'
import IconButton from '../ui/IconButton.vue'

const META = {
  login: { comp: LoginModal, title: '登录', width: 400 },
  account: { comp: AccountModal, title: '账号', width: 420 },
  barInfo: { comp: BarInfoModal, title: '吧信息', width: 440 },
  subReply: { comp: SubReplyModal, title: '楼中楼', width: 520 },
  hotkeys: { comp: HotkeysModal, title: '键盘快捷键', width: 560 },
  lightbox: { comp: LightboxModal, title: '', width: 'auto', bare: true }
}

const meta = computed(() => (ui.modal ? META[ui.modal.type] : null))
const props = computed(() => {
  if (!ui.modal) return {}
  const { type: _type, ...rest } = ui.modal
  return rest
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
        <div class="modal" :style="{ width: meta.width }">
          <header v-if="meta.title" class="modal-head">
            <h2>{{ meta.title }}</h2>
            <IconButton icon="close" title="关闭 (Esc)" @click="closeModal()" />
          </header>
          <!-- 弹窗都直接调 ui store 的 closeModal，不走事件 -->
          <component :is="meta.comp" v-bind="props" />
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
