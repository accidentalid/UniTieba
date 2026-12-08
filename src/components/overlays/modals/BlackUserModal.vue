<script setup lang="ts">
/* 拉黑设置弹窗（对照 Oolong BlackDialog.kt）：
 * 先拉取当前拉黑配置（follow / interact / chat），再按用户选择保存。 */
import { onMounted, reactive, ref } from 'vue'
import ToggleSwitch from '../../ui/ToggleSwitch.vue'
import { commands, type BlacklistPermissions } from '../../../bindings'
import { call, errorMessage } from '../../../lib/api'
import { closeModal, toast } from '../../../stores/ui'

const props = defineProps<{
  uid: number
  userName: string
}>()

const loading = ref(true)
const saving = ref(false)
const error = ref('')
const form = reactive<BlacklistPermissions>({
  follow: false,
  interact: false,
  chat: false
})

async function load(): Promise<void> {
  loading.value = true
  error.value = ''
  try {
    const info = await call(commands.getBlackInfo(props.uid))
    form.follow = info.follow
    form.interact = info.interact
    form.chat = info.chat
  } catch (err) {
    error.value = errorMessage(err)
  } finally {
    loading.value = false
  }
}

async function save(): Promise<void> {
  if (saving.value) return
  saving.value = true
  try {
    await call(
      commands.setBlacklist(props.uid, {
        follow: form.follow,
        interact: form.interact,
        chat: form.chat
      })
    )
    const any = form.follow || form.interact || form.chat
    toast(any ? `已更新对 ${props.userName || '该用户'} 的拉黑设置` : `已解除对 ${props.userName || '该用户'} 的限制`, {
      icon: 'checkCircle'
    })
    closeModal()
  } catch (err) {
    toast(errorMessage(err), { icon: 'info', duration: 4000 })
  } finally {
    saving.value = false
  }
}

onMounted(() => void load())
</script>

<template>
  <div class="modal-body bl">
    <p class="bl-who">
      设置对 <b>{{ userName || `用户 ${uid}` }}</b> 的屏蔽权限：
    </p>

    <div v-if="loading" class="bl-state"><span class="spinner"></span>加载当前设置…</div>
    <div v-else-if="error" class="bl-state">
      <span>{{ error }}</span>
      <button class="btn btn-ghost btn-xs" type="button" @click="load">重试</button>
    </div>
    <div v-else class="bl-rows">
      <div class="bl-row">
        <div class="grow"><b>禁止关注</b><small>禁止对方关注我</small></div>
        <ToggleSwitch v-model="form.follow" />
      </div>
      <div class="bl-row">
        <div class="grow"><b>禁止互动</b><small>禁止对方评论、回复、@ 或点赞我的帖子</small></div>
        <ToggleSwitch v-model="form.interact" />
      </div>
      <div class="bl-row">
        <div class="grow"><b>禁止私信</b><small>禁止对方给我发送私信</small></div>
        <ToggleSwitch v-model="form.chat" />
      </div>
    </div>

    <div class="bl-foot">
      <button class="btn" type="button" :disabled="saving" @click="closeModal()">取消</button>
      <button class="btn btn-primary" type="button" :disabled="loading || !!error || saving" @click="save">
        {{ saving ? '保存中…' : '保存' }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.bl-who {
  margin-bottom: 12px;
  font-size: var(--fs-sm);
  color: var(--text-2);
}
.bl-who b {
  color: var(--text-1);
}
.bl-state {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 120px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.bl-rows {
  padding: 2px 14px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
  box-shadow: 0 0 0 1px var(--stroke);
}
.bl-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 0;
  border-top: 1px solid var(--stroke);
}
.bl-row:first-child {
  border-top: 0;
}
.bl-row b {
  display: block;
  font-size: var(--fs-sm);
  font-weight: 600;
}
.bl-row small {
  display: block;
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.grow {
  flex: 1;
  min-width: 0;
}
.bl-foot {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 14px;
}
</style>
