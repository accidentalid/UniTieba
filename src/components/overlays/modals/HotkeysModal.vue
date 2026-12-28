<script setup lang="ts">
import { t } from '../../../lib/i18n.ts'
const groups: Array<{ title: string; rows: Array<[string, string, string]> }> = [
  {
    title: t('标签页与窗格', 'Tabs and panes'),
    rows: [
      ['Ctrl', 'T', t('新建标签页', 'New tab')],
      ['Ctrl', 'W', t('关闭当前标签页', 'Close the current tab')],
      ['Ctrl', 'R', t('刷新当前窗格', 'Refresh the current pane')],
      ['Ctrl', '\\', t('开启 / 关闭分屏', 'Toggle split view')],
      ['Ctrl', '1 … 8', t('切换到同侧第 N 个标签页', 'Switch to tab N in this pane')],
      ['Ctrl', 'Tab', t('在同侧标签页间循环', 'Cycle through tabs in this pane')],
      ['Alt', '← / →', t('后退 / 前进（当前窗格）', 'Go back or forward in this pane')],
      ['Ctrl', 'K', t('打开搜索浮窗', 'Open search')]
    ]
  },
  {
    title: t('打开帖子', 'Opening threads'),
    rows: [
      [
        t('点击', 'Click'),
        '',
        t('使用「设置 → 浏览与互动」中的帖子打开方式', 'Use the setting in Settings → Browsing & interaction')
      ],
      [t('Shift / 中键', 'Shift+click / Middle click'), '', t('在另一侧窗格打开', 'Open in other pane')],
      ['Ctrl', t('点击', 'Click'), t('在新标签页打开', 'Open in new tab')],
      [t('双击分隔线', 'Double-click divider'), '', t('恢复 50 / 50', 'Reset split to 50/50')]
    ]
  },
  {
    title: t('读帖与看图', 'Reading and images'),
    rows: [
      ['Ctrl', 'F', t('查找当前帖已加载的楼层', 'Find text in loaded replies')],
      ['Enter', ' / Shift + Enter', t('下一个 / 上一个匹配项', 'Next or previous match')],
      ['← / →', '', t('切换图片', 'Previous or next image')],
      [t('滚轮', 'Wheel'), '', t('长图上下阅读，普通图片缩放', 'Scroll tall images or zoom other images')],
      ['Ctrl', t('滚轮', 'Wheel'), t('在指针处缩放图片', 'Zoom at the pointer')],
      [t('双击', 'Double-click'), '', t('原始尺寸 / 自动适应', 'Toggle actual size and auto fit')],
      ['R', '', t('旋转图片', 'Rotate image')]
    ]
  },
  {
    title: t('侧栏', 'Sidebar'),
    rows: [
      ['Ctrl', 'B', t('展开 / 收起左侧导航栏（也可点左上角图标）', 'Toggle the sidebar or click the top-left icon')],
      [t('右键', 'Right-click'), '', t('侧栏里的吧：从侧栏移除', 'Remove a forum from the sidebar')]
    ]
  },
  {
    title: t('通用', 'General'),
    rows: [
      ['Ctrl', 'Enter', t('发送回复或发布帖子（实验室）', 'Post a reply or thread (Labs)')],
      ['Esc', '', t('关闭弹层 / 菜单 / 对话框', 'Close popups, menus or dialogs')],
      ['?', '', t('显示本面板', 'Show keyboard shortcuts')]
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
  gap: 8px;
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
  flex-shrink: 0;
}
.desc {
  color: var(--text-2);
  text-align: right;
}
</style>
