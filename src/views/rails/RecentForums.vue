<script setup lang="ts">
import { computed } from 'vue'
import Icon from '../../components/ui/Icon.vue'
import {
  library,
  unsignedForums,
  signAllWithToast,
  signOne,
  isSigned,
  isSigning,
  touchForum
} from '../../stores/library'
import { session } from '../../stores/session'
import { navigate, navTo } from '../../stores/workspace.ts'
import { useConfirm } from '../../composables/useConfirm'
import { errorMessage } from '../../lib/api'
import { toast } from '../../stores/ui'

/** 登录且关注 / 签到状态都已加载，才显示签到相关的界面。 */
const accountReady = computed(() => !!session.user && library.followed !== null && library.signed !== null)

// 没逛过吧的登录用户：拿关注的吧兜底，侧栏不至于空着
const list = computed(() => {
  if (library.recent.length) return library.recent.slice(0, 8)
  if (!accountReady.value) return []
  return (library.followed ?? [])
    .slice(0, 8)
    .map((id) => library.forums.get(id) ?? { id, name: String(id), avatar: '' })
})

const unsigned = computed(() => unsignedForums.value)

/** 一键签到不可撤销，而且服务端会给全部关注的吧签到：先点一次进入确认，再点才执行。 */
const { confirming, run: onSignAll } = useConfirm(signAllWithToast)

function go(forum: { id: number; name: string; avatar: string }) {
  touchForum(forum)
  navigate({ view: 'bar', forumId: forum.id })
}

async function sign(forum: { id: number; name: string }) {
  try {
    await signOne(forum.id, forum.name)
    toast(`${forum.name} 签到成功`, { icon: 'signIn' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  }
}
</script>

<template>
  <section v-if="list.length" class="rp">
    <div class="rp-title">
      <span>{{ library.recent.length ? '常逛的吧' : '关注的吧' }}</span>
      <button
        v-if="accountReady && unsigned.length"
        class="btn btn-ghost btn-xs"
        :class="{ 'is-confirm': confirming }"
        type="button"
        :title="confirming ? undefined : '给全部关注的吧签到'"
        @click="onSignAll"
      >
        <Icon name="signIn" :size="14" />{{ confirming ? '确认给全部关注的吧签到？' : `一键签到 ${unsigned.length}` }}
      </button>
    </div>
    <button v-for="f in list" :key="f.id" class="rp-item" type="button" @click="go(f)">
      <img :src="f.avatar" alt="" style="width: 28px; height: 28px; border-radius: 9px" draggable="false" />
      <span class="grow">{{ f.name }}</span>
      <button
        v-if="accountReady && !isSigned(f.id)"
        class="rp-sign"
        type="button"
        title="签到"
        :disabled="isSigning(f.id)"
        @click.stop="sign(f)"
      >
        签到
      </button>
      <span v-else-if="accountReady" class="signed"><Icon name="check" :size="12" />已签</span>
    </button>
    <button class="rp-item more" type="button" @click="navTo('forums')">
      <Icon name="chevronRight" :size="14" />全部贴吧
    </button>
  </section>
</template>

<style scoped>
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
