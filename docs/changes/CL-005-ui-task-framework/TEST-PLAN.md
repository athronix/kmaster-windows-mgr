# CL-005 测试方案与结果

命令：

```sh
pnpm exec vitest run src/lib/services/privileged/privileged-task-service.test.ts
pnpm exec vue-tsc --noEmit
```

覆盖：宿主命令参数映射、结构化 Rejected 错误、轮询 sinceSeq 与终态结果恢复、超时错误、组件与侧边栏类型检查。

结果：Vitest 4 passed；vue-tsc 通过（2026-12-17）。
