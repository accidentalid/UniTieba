<script setup lang="ts">
const groups: Array<{ title: string; rows: Array<[string, string, string]> }> = [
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
      ['Ctrl', 'K', '打开搜索浮窗']
    ]
  },
  {
    title: '打开帖子',
    rows: [
      ['点击', '', '使用「设置 → 浏览与互动」中的帖子打开方式'],
      ['Shift / 中键', '', '在另一侧窗格打开'],
      ['Ctrl', '点击', '在新标签页打开'],
      ['双击分隔线', '', '恢复 50 / 50']
    ]
  },
  {
    title: '读帖与看图',
    rows: [
      ['Ctrl', 'F', '查找当前帖已加载的楼层'],
      ['Enter', ' / Shift + Enter', '下一个 / 上一个匹配项'],
      ['← / →', '', '切换图片'],
      ['滚轮', '', '长图上下阅读，普通图片缩放'],
      ['Ctrl', '滚轮', '在指针处缩放图片'],
      ['双击', '', '原始尺寸 / 自动适应'],
      ['R', '', '旋转图片']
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
      ['Ctrl', 'Enter', '发送回复或发布帖子（实验室）'],
      ['Esc', '', '关闭弹层 / 菜单 / 对话框'],
      ['?', '', '显示本面板']
    ]
  }
]
</script>

<template>
  <div class="modal-body">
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
section:first-child h3 {
  margin-top: 4px;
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
