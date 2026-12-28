<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
/* 用户的关注 / 粉丝列表弹窗：从用户主页资料头点击「关注 / 粉丝」打开。
 *
 * 实测约束（见 AGENTS.md）：部分账号对他人隐藏关注 / 粉丝列表，主页计数大于 0 但接口回空页；
 * 此时提示「该列表对他人不可见」，不要误报成「还没有关注任何人」。 */
import { computed, onMounted } from 'vue'
import Avatar from '../../ui/Avatar.vue'
import Icon from '../../ui/Icon.vue'
import LoadMore from '../../ui/LoadMore.vue'
import { commands, type ListedUser, type UserListPage } from '../../../bindings'
import { usePaged } from '../../../composables/usePaged'
import { call } from '../../../lib/api'
import { avatarUrl } from '../../../lib/format'
import { closeModal } from '../../../stores/ui'
import { openUser } from '../../../stores/workspace.ts'

const props = defineProps<{
  uid: number
  userName: string
  kind: 'follows' | 'fans'
  /** 主页资料头报的计数，用来区分「真为空」和「对他人不可见」。 */
  expectedCount?: number
  isSelf?: boolean
}>()

const { items, loading, error, hasMore, loaded, loadMore, reload } = usePaged<UserListPage, ListedUser, number>({
  head: () => 1,
  fetch: (page) =>
    call(props.kind === 'follows' ? commands.getFollowedUsers(props.uid, page) : commands.getFans(props.uid, page)),
  next: (page, cursor) => (page.hasMore ? cursor + 1 : null),
  items: (page) => page.items,
  key: (user) => user.id
})

onMounted(() => void reload())

const heading = computed(() => {
  const user = props.userName || t('用户', 'User')
  return t(
    `${user}的${props.kind === 'follows' ? '关注' : '粉丝'}`,
    `${user} · ${props.kind === 'follows' ? 'Following' : 'Followers'}`
  )
})

const state = computed(() => {
  if (loading.value || !loaded.value) return 'loading'
  if (error.value) return 'error'
  return hasMore.value ? 'more' : 'end'
})

const emptyText = computed(() => {
  if (!props.isSelf && (props.expectedCount ?? 0) > 0)
    return props.kind === 'follows'
      ? t('对方的关注列表已设为不可见', 'This user keeps their following list private.')
      : t('对方的粉丝列表已设为不可见', 'This user keeps their followers private.')
  return props.kind === 'follows'
    ? t('还没有关注任何人', 'Not following anyone yet')
    : t('还没有粉丝', 'No followers yet')
})

function displayName(user: ListedUser): string {
  return user.nickName || user.name || t(`用户 ${user.id}`, `User ${user.id}`)
}

function goUser(user: ListedUser): void {
  closeModal()
  openUser(user.id, displayName(user), user.portrait)
}
</script>

<template>
  <div class="modal-body ul">
    <div class="ul-sub">{{ heading }}</div>
    <div class="ul-list scroll">
      <button v-for="user in items" :key="user.id" class="ul-row" type="button" @click="goUser(user)">
        <Avatar :src="avatarUrl(user.portrait)" :name="displayName(user)" :size="38" :radius="19" />
        <div class="ul-info">
          <div class="ul-name">
            <b>{{ displayName(user) }}</b>
            <span v-if="user.followed" class="ul-followed">{{ t('已关注', 'Following') }}</span>
          </div>
          <p v-if="user.intro" class="ul-intro">{{ user.intro }}</p>
        </div>
        <Icon name="chevronRight" :size="16" class="ul-arrow" />
      </button>

      <LoadMore v-if="items.length" :state="state" @more="loadMore" @retry="loadMore">
        <template #error>{{ error }}</template>
      </LoadMore>
      <div v-else-if="state === 'loading'" class="ul-state">
        <span class="spinner"></span>{{ t('加载中…', 'Loading…') }}
      </div>
      <div v-else-if="state === 'error'" class="ul-state">
        <span>{{ error }}</span>
        <button class="btn btn-ghost btn-xs" type="button" @click="reload">{{ t('重试', 'Retry') }}</button>
      </div>
      <div v-else class="ul-state">{{ emptyText }}</div>
    </div>
  </div>
</template>

<style scoped>
.ul-sub {
  margin-bottom: 10px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
.ul-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 54vh;
  overflow: auto;
}
.ul-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
  text-align: left;
  transition: background var(--dur-1);
}
.ul-row:hover {
  background: var(--bg-subtle);
}
.ul-info {
  flex: 1;
  min-width: 0;
}
.ul-name {
  display: flex;
  align-items: center;
  gap: 6px;
}
.ul-name b {
  font-size: var(--fs-sm);
  font-weight: 600;
  color: var(--text-1);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.ul-followed {
  flex-shrink: 0;
  padding: 1px 7px;
  border-radius: var(--radius-pill);
  background: var(--bg-subtle);
  color: var(--text-3);
  font-size: var(--fs-2xs);
}
.ul-intro {
  margin-top: 2px;
  font-size: var(--fs-xs);
  color: var(--text-3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.ul-arrow {
  color: var(--text-4);
  flex-shrink: 0;
}
.ul-state {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 28px 12px;
  font-size: var(--fs-xs);
  color: var(--text-3);
}
</style>
