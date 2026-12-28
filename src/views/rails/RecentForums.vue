<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../../lib/i18n.ts'
import Avatar from '../../components/ui/Avatar.vue'
import Icon from '../../components/ui/Icon.vue'
import {
  recentForums,
  followedForums,
  forumStatusReady,
  unsignedForums as unsigned,
  signAllWithToast,
  signOne,
  isSigned,
  isSigning,
  touchForum,
  type ForumRef
} from '../../stores/library.ts'
import { navigate, navTo } from '../../stores/workspace.ts'
import { useConfirm } from '../../composables/useConfirm.ts'
import { errorMessage } from '../../lib/api.ts'
import { toast } from '../../stores/ui.ts'

// 没逛过吧的登录用户：拿关注的吧兜底，侧栏不至于空着
const list = computed(() => {
  if (recentForums.value.length) return recentForums.value.slice(0, 8)
  return forumStatusReady.value ? followedForums.value.slice(0, 8) : []
})

/** 一键签到不可撤销，而且服务端会给全部关注的吧签到：先点一次进入确认，再点才执行。 */
const { confirming, run: onSignAll } = useConfirm(signAllWithToast)

function go(forum: ForumRef) {
  touchForum(forum)
  navigate({ view: 'bar', forumId: forum.id })
}

async function sign(forum: ForumRef) {
  try {
    await signOne(forum.id, forum.name)
    toast(t(`${forum.name} 签到成功`, `Checked in to ${forum.name}`), { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}
</script>

<template>
  <section v-if="list.length" class="rp">
    <div class="rp-title">
      <span>{{ recentForums.length ? t('常逛的吧', 'Recent forums') : t('关注的吧', 'Followed forums') }}</span>
      <button
        v-if="forumStatusReady && unsigned.length"
        class="btn btn-ghost btn-xs"
        :class="{ 'is-confirm': confirming }"
        type="button"
        :title="confirming ? undefined : t('给全部关注的吧签到', 'Check in to all followed forums')"
        @click="onSignAll"
      >
        <Icon name="signIn" :size="14" />{{
          confirming
            ? t('确认给全部关注的吧签到？', 'Check in to all followed forums?')
            : t(`一键签到 ${unsigned.length}`, `Check in to all (${unsigned.length})`)
        }}
      </button>
    </div>
    <div
      v-for="f in list"
      :key="f.id"
      class="rp-forum"
      data-ctx="forum"
      :data-id="f.id"
      :data-ctx-from="recentForums.length ? 'nav' : undefined"
    >
      <button class="rp-item" type="button" @click="go(f)">
        <Avatar :src="f.avatar" :name="f.name" :size="28" :radius="9" />
        <span class="grow">{{ f.name }}</span>
        <span v-if="forumStatusReady && isSigned(f.id)" class="signed"
          ><Icon name="check" :size="12" />{{ t('已签', 'Checked in') }}</span
        >
      </button>
      <button
        v-if="forumStatusReady && !isSigned(f.id)"
        class="rp-sign"
        type="button"
        :title="t('签到', 'Check in')"
        :disabled="isSigning(f.id)"
        @click="sign(f)"
      >
        {{ t('签到', 'Check in') }}
      </button>
    </div>
    <button class="rp-item more" type="button" @click="navTo('forums')">
      <Icon name="chevronRight" :size="14" />{{ t('全部贴吧', 'All forums') }}
    </button>
  </section>
</template>

<style scoped>
.rp-title {
  flex-wrap: wrap;
}
.rp-title .btn {
  max-width: 100%;
  height: auto;
  min-height: 24px;
  white-space: normal;
}
.rp-forum {
  display: flex;
  align-items: center;
  gap: var(--space-sm);
}
.rp-forum .rp-item {
  flex: 1;
  min-width: 0;
}
.signed {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  font-size: var(--fs-2xs);
  color: var(--success);
  flex-shrink: 0;
}
.rp-sign {
  flex-shrink: 0;
  font-size: var(--fs-2xs);
  color: var(--accent);
}
.rp-sign:hover {
  text-decoration: underline;
}
.is-confirm {
  color: var(--hot);
}
.more {
  color: var(--text-3);
  font-size: var(--fs-xs);
  padding-top: 9px;
  border-top: 1px solid var(--stroke);
  margin-top: 4px;
}
.more:hover {
  color: var(--accent);
}
</style>
