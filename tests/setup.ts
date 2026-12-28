// 现有界面断言使用中文，固定测试环境，避免依赖运行测试的机器语言。
Object.defineProperty(navigator, 'language', { configurable: true, get: () => 'zh-CN' })
