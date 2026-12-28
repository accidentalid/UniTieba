<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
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
    const user = props.userName || t('该用户', 'this user')
    toast(
      any
        ? t(`已更新对 ${user} 的拉黑设置`, `Updated blocking settings for ${user}`)
        : t(`已解除对 ${user} 的限制`, `Unblocked ${user}`),
      {
        icon: 'checkCircle'
      }
    )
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
      {{ t('设置对', 'Block actions by') }} <b>{{ userName || t(`用户 ${uid}`, `User ${uid}`) }}</b>{{
        t(' 的屏蔽权限：', ':')
      }}
    </p>

    <div v-if="loading" class="bl-state">
      <span class="spinner"></span>{{ t('加载当前设置…', 'Loading settings…') }}
    </div>
    <div v-else-if="error" class="bl-state">
      <span>{{ error }}</span>
      <button class="btn btn-ghost btn-xs" type="button" @click="load">{{ t('重试', 'Retry') }}</button>
    </div>
    <div v-else class="bl-rows">
      <div class="bl-row">
        <div class="grow">
          <b>{{ t('禁止关注', 'Block follows') }}</b><small>{{
            t('禁止对方关注我', 'Prevent this user from following you.')
          }}</small>
        </div>
        <ToggleSwitch v-model="form.follow" />
      </div>
      <div class="bl-row">
        <div class="grow">
          <b>{{ t('禁止互动', 'Block interactions') }}</b><small>{{
            t(
              '禁止对方评论、回复、@ 或点赞我的帖子',
              'Prevent this user from commenting, replying, mentioning you or liking your posts.'
            )
          }}</small>
        </div>
        <ToggleSwitch v-model="form.interact" />
      </div>
      <div class="bl-row">
        <div class="grow">
          <b>{{ t('禁止私信', 'Block messages') }}</b><small>{{
            t('禁止对方给我发送私信', 'Prevent this user from sending you private messages.')
          }}</small>
        </div>
        <ToggleSwitch v-model="form.chat" />
      </div>
    </div>

    <div class="bl-foot">
      <button class="btn" type="button" :disabled="saving" @click="closeModal()">{{ t('取消', 'Cancel') }}</button>
      <button class="btn btn-primary" type="button" :disabled="loading || !!error || saving" @click="save">
        {{ saving ? t('保存中…', 'Saving…') : t('保存', 'Save') }}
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
