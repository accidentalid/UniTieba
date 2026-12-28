<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
/* 吧信息弹窗：头像、简介、关注数 / 帖子数、分类，以及进吧 / 签到 / 关注。 */
import { onMounted, ref, shallowRef } from 'vue'
import Icon from '../../ui/Icon.vue'
import { call, errorMessage } from '../../../lib/api'
import { commands, type ForumDetail } from '../../../bindings'
import { formatCount } from '../../../lib/format'
import { isFollowed, isSigned, isSigning, levelOf, rememberForum, setFollowed, signOne } from '../../../stores/library'
import { session } from '../../../stores/session'
import { navigate } from '../../../stores/workspace.ts'
import { closeModal, openModal, toast } from '../../../stores/ui'

const props = defineProps({ forumId: { type: Number, required: true } })

const detail = shallowRef<ForumDetail | null>(null)
const error = ref('')

onMounted(async () => {
  try {
    detail.value = await call(commands.getForumDetail(null, props.forumId))
    rememberForum({ id: detail.value.fid, name: detail.value.fname, avatar: detail.value.avatar })
  } catch (err) {
    error.value = errorMessage(err)
  }
})

/** 签到 / 关注都要登录态：游客点过去直接弹登录框。 */
function needAccount(): boolean {
  if (session.user) return true
  openModal('login')
  return false
}

async function sign() {
  if (!needAccount() || !detail.value) return
  try {
    await signOne(detail.value.fid, detail.value.fname)
    toast(t(`${detail.value.fname} 签到成功`, `Checked in to ${detail.value.fname}`), { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

async function toggleFollow() {
  if (!needAccount() || !detail.value) return
  const forum = { id: detail.value.fid, name: detail.value.fname, avatar: detail.value.avatar }
  const on = !isFollowed(forum.id)
  try {
    await setFollowed(forum, on)
    toast(
      on
        ? t(`已关注 ${forum.name}`, `Following ${forum.name}`)
        : t(`已取消关注 ${forum.name}`, `Unfollowed ${forum.name}`),
      { icon: on ? 'checkCircle' : 'info' }
    )
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}

function go() {
  if (!detail.value) return
  closeModal()
  navigate({ view: 'bar', forumId: detail.value.fid })
}
</script>

<template>
  <div v-if="detail" class="modal-body">
    <div class="bi-head">
      <img :src="detail.avatar" alt="" style="width: 64px; height: 64px; border-radius: 16px" draggable="false" />
      <div class="grow">
        <b style="font-size: var(--fs-xl)">{{ detail.fname }}</b>
        <p class="muted" style="margin-top: 4px">
          {{ detail.slogan || detail.category || t('还没有简介', 'No description yet') }}
        </p>
      </div>
    </div>
    <div class="bi-stats">
      <div>
        <b class="num">{{ formatCount(detail.memberNum) }}</b><span>{{ t('关注', 'Followers') }}</span>
      </div>
      <div>
        <b class="num">{{ formatCount(detail.postNum) }}</b><span>{{ t('帖子', 'Posts') }}</span>
      </div>
      <div>
        <b class="num">{{ levelOf(detail.fid) ? `Lv${levelOf(detail.fid)}` : '—' }}</b><span>{{
          t('我的等级', 'My level')
        }}</span>
      </div>
    </div>
    <div class="row">
      <span>{{ t('所属分类', 'Category') }}</span><b>{{ detail.category || '—' }}</b>
    </div>
  </div>
  <div v-else-if="error" class="modal-body">
    <div class="empty" style="padding: 32px">
      <Icon name="info" :size="28" />
      <span>{{ error }}</span>
    </div>
  </div>
  <div v-else class="modal-body">
    <div class="empty" style="padding: 40px"><span class="spinner"></span>{{ t('加载中…', 'Loading…') }}</div>
  </div>
  <footer v-if="detail" class="modal-foot">
    <button class="btn" type="button" @click="go">
      <Icon name="navForums" :size="16" />{{ t('进入贴吧', 'Open forum') }}
    </button>
    <button
      class="btn"
      :class="{ 'btn-success': isSigned(detail.fid) }"
      type="button"
      :disabled="isSigned(detail.fid) || isSigning(detail.fid)"
      @click="sign"
    >
      <Icon :name="isSigned(detail.fid) ? 'checkCircle' : 'signIn'" :size="16" />{{
        isSigned(detail.fid) ? t('今日已签到', 'Checked in today') : t('签到', 'Check in')
      }}
    </button>
    <button class="btn" :class="{ 'btn-primary': !isFollowed(detail.fid) }" type="button" @click="toggleFollow">
      <Icon :name="isFollowed(detail.fid) ? 'check' : 'plus'" :size="16" />{{
        isFollowed(detail.fid) ? t('已关注', 'Following') : t('关注', 'Follow')
      }}
    </button>
  </footer>
</template>

<style scoped>
.modal-foot {
  flex-wrap: wrap;
}
.bi-head {
  display: flex;
  gap: 14px;
  align-items: center;
}
.muted {
  color: var(--text-3);
  font-size: var(--fs-sm);
}
.grow {
  flex: 1;
  min-width: 0;
}
.bi-stats {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
  margin: 14px 0 6px;
  text-align: center;
}
.bi-stats div {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 10px;
  border-radius: var(--radius-md);
  background: var(--bg-sunken);
}
.bi-stats b {
  font-size: var(--fs-lg);
}
.bi-stats span {
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.row {
  display: flex;
  justify-content: space-between;
  padding: 8px 2px;
  font-size: var(--fs-sm);
  color: var(--text-3);
}
.row b {
  color: var(--text-1);
  font-weight: 600;
}
</style>
