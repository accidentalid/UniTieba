<script setup lang="ts">
import { computed, type PropType } from 'vue'
import { t } from '../../lib/i18n.ts'
import { formatCount } from '../../lib/format'
import { isFollowed, isSigned, isSigning, levelOf, signOne } from '../../stores/library'
import { session } from '../../stores/session'
import { openModal, toast } from '../../stores/ui'
import { errorMessage } from '../../lib/api'
import type { ForumDetail } from '../../bindings'

const props = defineProps({ forum: { type: Object as PropType<ForumDetail>, required: true } })

/** 本吧等级随「今日签到状态」下发（关注了的吧才有）。 */
const level = computed(() => levelOf(props.forum.fid))
const followed = computed(() => isFollowed(props.forum.fid))
const signed = computed(() => isSigned(props.forum.fid))
const signing = computed(() => isSigning(props.forum.fid))

async function sign() {
  if (!session.user) {
    openModal('login')
    return
  }
  try {
    await signOne(props.forum.fid, props.forum.fname)
    toast(t(`${props.forum.fname} 签到成功`, `Checked in to ${props.forum.fname}`), { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}
</script>

<template>
  <section class="rp">
    <div class="rp-title">
      <span>{{ t('我的吧等级', 'My forum level') }}</span>
    </div>
    <div class="rows">
      <div class="row">
        <span>{{ t('本吧等级', 'Level') }}</span>
        <button v-if="!session.user" class="link" type="button" @click="openModal('login')">
          {{ t('登录后查看', 'Log in to view') }}
        </button>
        <b v-else class="num">{{ level ? `Lv${level}` : t('关注后可查看', 'Follow to view') }}</b>
      </div>
      <div class="row">
        <span>{{ t('所属分类', 'Category') }}</span><b>{{ forum.category || '—' }}</b>
      </div>
      <div class="row">
        <span>{{ t('本吧帖子', 'Posts') }}</span><b class="num">{{ formatCount(forum.postNum) }}</b>
      </div>
      <div class="row">
        <span>{{ t('吧成员', 'Members') }}</span><b class="num">{{ formatCount(forum.memberNum) }}</b>
      </div>
    </div>
    <button
      v-if="session.user && followed"
      class="btn btn-sm sign"
      :class="{ 'btn-success': signed }"
      type="button"
      :disabled="signed || signing"
      @click="sign"
    >
      {{ signed ? t('今日已签到', 'Checked in') : t('签到', 'Check in') }}
    </button>
  </section>
</template>

<style scoped>
.rows {
  margin: 4px 0 10px;
  display: flex;
  flex-direction: column;
}
.row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 5px 0;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.row b {
  color: var(--text-1);
  font-weight: 600;
}
.link {
  font-size: var(--fs-xs);
  color: var(--accent);
}
.sign {
  width: 100%;
  margin-bottom: 6px;
}
</style>
