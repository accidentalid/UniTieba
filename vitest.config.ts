/// <reference types="node" />
import { defineConfig, mergeConfig } from 'vitest/config'
// 必须带 .ts 后缀：Vite 8 的原生配置加载器会对无扩展名导入告警
// （tsconfig 为此开了 allowImportingTsExtensions）
import viteConfig from './vite.config.ts'

// 复用 vite.config.ts 的 plugins 等基础配置，避免两处各写一份产生漂移
export default mergeConfig(
  viteConfig,
  defineConfig({
    test: {
      environment: 'happy-dom',
      setupFiles: ['tests/setup.ts'],
      include: ['tests/**/*.spec.ts'],
      restoreMocks: true,
      unstubGlobals: true,
      unstubEnvs: true,
      passWithNoTests: false
    }
  })
)
