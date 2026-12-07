import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import pluginVue from 'eslint-plugin-vue'

export default defineConfigWithVueTs(
  {
    name: 'unitieba/files-to-lint',
    files: ['**/*.{js,mjs,ts,vue}']
  },
  {
    name: 'unitieba/ignores',
    ignores: [
      'dist/**',
      'node_modules/**',
      'coverage/**',
      'src-tauri/**',
      // 自动生成物，不参与 lint
      'src/lib/icons.generated.js'
    ]
  },
  pluginVue.configs['flat/essential'],
  vueTsConfigs.recommended,
  {
    name: 'unitieba/rules',
    rules: {
      // 原型里有 Icon、App 等单词组件名，批量重命名不属于本轮任务，先关闭
      'vue/multi-word-component-names': 'off',
      // 迁移中的仓库：未迁移的 .vue 仍是 <script setup>（JS），改到哪个文件再补 lang="ts"
      'vue/block-lang': 'off',
      // 原型用 v-html 渲染本地 mock 帖子内容（固定数据、无用户输入），无注入面
      'vue/no-v-html': 'off',
      // TS 项目：未定义标识符交给类型系统管，避免为 window/process 等维护 globals 清单
      'no-undef': 'off',
      // 15 处未使用绑定都在未迁移的原型文件里，降为警告，迁移时顺手清
      '@typescript-eslint/no-unused-vars': 'warn',
      // 原型惯用 `cond && fn()` 守卫写法，保留短路表达式
      '@typescript-eslint/no-unused-expressions': ['error', { allowShortCircuit: true }]
    }
  }
)
