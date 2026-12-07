<script setup>
const groups = [
  {
    title: '标签页与窗格',
    rows: [
      ['Ctrl', 'T', '新建标签页'],
      ['Ctrl', 'W', '关闭当前标签页'],
      ['Ctrl', 'R', '刷新当前窗格'],
      ['Ctrl', '\\', '开启 / 关闭分屏'],
      ['Ctrl', '1 … 8', '切换到同侧第 N 个标签页'],
      ['Ctrl', 'Tab', '在同侧标签页间循环'],
      ['Alt', '← / →', '后退 / 前进（当前窗格）'],
      ['Ctrl', 'K', '聚焦搜索框']
    ]
  },
  {
    title: '打开帖子',
    rows: [
      ['点击', '', '在当前标签页打开（可后退）'],
      ['Shift / 中键', '', '在另一侧窗格打开'],
      ['Ctrl', '点击', '在新标签页打开'],
      ['双击分隔线', '', '恢复 50 / 50']
    ]
  },
  {
    title: '侧栏',
    rows: [
      ['Ctrl', 'B', '展开 / 收起左侧导航栏（也可点左上角图标）'],
      ['右键', '', '侧栏里的吧：从侧栏移除']
    ]
  },
  {
    title: '通用',
    rows: [
      ['Esc', '', '关闭弹层 / 菜单 / 对话框'],
      ['?', '', '显示本面板']
    ]
  }
]
</script>

<template>
  <div class="modal-body">
    <p class="hint">在浏览器里预览时，Ctrl+T / Ctrl+W / Ctrl+R 会被浏览器本身抢占；打包成 Tauri 后由应用接管。</p>
    <section v-for="g in groups" :key="g.title">
      <h3>{{ g.title }}</h3>
      <div v-for="r in g.rows" :key="r[2]" class="hk">
        <span class="keys">
          <span class="kbd">{{ r[0] }}</span>
          <span v-if="r[1]" class="kbd">{{ r[1] }}</span>
        </span>
        <span class="desc">{{ r[2] }}</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.hint {
  font-size: var(--fs-xs);
  color: var(--text-3);
  padding: 8px 12px;
  border-radius: var(--radius-sm);
  background: var(--bg-sunken);
}
h3 {
  margin: 18px 0 6px;
  font-size: var(--fs-xs);
  font-weight: 600;
  color: var(--text-3);
  letter-spacing: 0.04em;
}
.hk {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 7px 0;
  font-size: var(--fs-sm);
  border-bottom: 1px solid var(--stroke);
}
.hk:last-child {
  border-bottom: 0;
}
.keys {
  display: flex;
  gap: 4px;
  min-width: 120px;
}
.desc {
  color: var(--text-2);
  text-align: right;
}
</style>
