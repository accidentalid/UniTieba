<script setup lang="ts">
import { t } from '../../lib/i18n.ts'
/* 吧卡片：头像、吧名、我的等级、签到。关注列表不带头像也不带会员数，有就显示。 */
import { computed, type PropType } from 'vue'
import Icon from '../ui/Icon.vue'
import Avatar from '../ui/Avatar.vue'
import LevelBadge from '../ui/LevelBadge.vue'
import { expOf, isFollowed, isSigned, isSigning, levelOf, library, signOne, type ForumRef } from '../../stores/library'
import { formatCount } from '../../lib/format'
import { errorMessage } from '../../lib/api'
import { toast } from '../../stores/ui'
import { session } from '../../stores/session'
import { navigate } from '../../stores/workspace.ts'

const props = defineProps({
  forum: { type: Object as PropType<ForumRef>, required: true },
  /** 会员数（吧热榜有，关注列表没有）；0 表示不显示。 */
  members: { type: Number, default: 0 }
})

const level = computed(() => levelOf(props.forum.id))
/** 登录、已关注且今日签到状态已加载，才显示签到相关的界面。 */
const signable = computed(() => !!session.user && library.signed !== null && isFollowed(props.forum.id))
const signed = computed(() => isSigned(props.forum.id))

/** 副标题：会员数 > 我的经验值 > 通用提示。 */
const meta = computed(() => {
  const exp = expOf(props.forum.id)
  if (props.members) return `${formatCount(props.members)} ${t('关注', props.members === 1 ? 'follower' : 'followers')}`
  if (exp !== undefined) return `${formatCount(exp)} ${t('经验', 'XP')}`
  return ''
})

function go() {
  navigate({ view: 'bar', forumId: props.forum.id })
}

async function sign() {
  try {
    await signOne(props.forum.id, props.forum.name)
    toast(t(`${props.forum.name} 签到成功`, `Checked in at ${props.forum.name}`), { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}
</script>

<template>
  <div
    class="fcard"
    role="button"
    tabindex="0"
    data-ctx="forum"
    :data-id="forum.id"
    @click="go"
    @keydown.enter.self="go"
  >
    <Avatar :src="forum.avatar" :name="forum.name" :size="48" :radius="12" />
    <div class="grow">
      <div class="fc-name" :title="forum.name">{{ forum.name }}</div>
      <div v-if="level !== undefined || (signable && signed) || meta" class="fc-meta">
        <LevelBadge v-if="level !== undefined" :level="level" :show-title="false" />
        <span v-if="signable && signed" class="ok"
          ><Icon name="check" :size="12" />{{ t('今日已签到', 'Checked in today') }}</span
        >
        <span v-else-if="meta" class="fc-count">{{ meta }}</span>
      </div>
    </div>
    <button
      v-if="signable && !signed"
      class="btn btn-xs btn-soft"
      type="button"
      :disabled="isSigning(forum.id)"
      @click.stop="sign"
    >
      <Icon name="signIn" :size="13" />{{ t('签到', 'Check in') }}
    </button>
  </div>
</template>

<style scoped>
.fc-meta .ok {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  color: var(--success);
}
</style>
