/// <reference types="node" />
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import pluginVue from 'eslint-plugin-vue'
import eslintJs from '@eslint/js'
import globals from 'globals'
import eslintConfigPrettier from 'eslint-config-prettier'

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
      '.codegraph/**',
      // 自动生成物，不参与 lint
      'src/lib/icons.generated.js',
      'src/bindings.ts'
    ]
  },
  // 核心正确性规则（no-dupe-keys / no-unreachable / no-fallthrough / no-cond-assign …）
  eslintJs.configs.recommended,
  pluginVue.configs['flat/recommended'],
  vueTsConfigs.recommended,
  {
    name: 'unitieba/globals-js',
    files: ['src/**/*.{js,mjs}', 'tests/**/*.{js,mjs}'],
    languageOptions: { globals: globals.browser }
  },
  {
    name: 'unitieba/globals-node',
    files: ['scripts/**/*.{js,mjs}', '*.config.ts'],
    languageOptions: { globals: globals.node }
  },
  {
    name: 'unitieba/rules',
    rules: {
      // 原型里有 Icon、App 等单词组件名，批量重命名不属于本轮任务，先关闭
      'vue/multi-word-component-names': 'off',
      // 迁移中的仓库：未迁移的 .vue 仍是 <script setup>（JS），改到哪个文件再补 lang="ts"
      'vue/block-lang': 'off',
      // 原型用 v-html 渲染本地 mock 帖子内容（固定数据、无用户输入），无注入面
      'vue/no-v-html': 'off',
      // 迁移中的 JS 原型用简写 prop 声明（tabId: String / route: Object 等），
      // 本轮命中 21 处（7 个视图文件）；显式 default: undefined 属于无信息量的批量样板，
      // 等 .vue 迁 TS 后用 withDefaults 再统一处理
      'vue/require-default-prop': 'off',
      // 纯 JS 文件开 no-undef（.vue 不开：lang="ts" 的类型引用会误报）；TS 侧交给类型系统
      'no-undef': 'off',
      // 未使用绑定：有意丢弃用 _ 前缀
      '@typescript-eslint/no-unused-vars': [
        'error',
        {
          argsIgnorePattern: '^_',
          varsIgnorePattern: '^_',
          caughtErrorsIgnorePattern: '^_'
        }
      ],
      // 原型惯用 `cond && fn()` 守卫写法，保留短路表达式
      '@typescript-eslint/no-unused-expressions': ['error', { allowShortCircuit: true }]
    }
  },
  {
    name: 'unitieba/no-undef-js',
    files: ['**/*.{js,mjs}'],
    rules: {
      'no-undef': 'error'
    }
  },
  // 必须最后：关掉与 Prettier 冲突的格式类规则
  eslintConfigPrettier
)
