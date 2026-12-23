import vue from '@vitejs/plugin-vue';
import { fileURLToPath, URL } from 'node:url';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [vue()],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
    // Vue and happy-dom suites are CPU- and memory-intensive. Capping file workers keeps
    // interaction tests stable on high-core development hosts. ARM64 Windows runs these
    // tests under emulation, where V8 coverage instrumentation can exceed the five-second
    // default for dense UI suites, so the timeout is raised to a bounded 20 seconds.
    maxWorkers: 4,
    testTimeout: 20_000,
    hookTimeout: 20_000,
    coverage: {
      provider: 'v8',
      // Include every production TypeScript module so unimported files cannot
      // inflate the result. Stateful Vue dialogs are verified through mounted
      // interaction tests; generated render functions are intentionally kept
      // out of this logic-oriented threshold.
      include: ['src/**/*.ts'],
      exclude: ['src/**/*.test.ts', 'src/**/*.d.ts', 'src/components/ui/**', 'src/components/icons/**'],
      reporter: ['text-summary', 'html', 'lcov'],
      reportsDirectory: 'coverage',
      // Rounded baseline floors stop meaningful regressions without coupling CI to exact
      // instrumentation counts. Raise them deliberately as additional production paths gain
      // focused tests.
      thresholds: {
        statements: 75,
        branches: 69,
        functions: 87,
        lines: 77,
      },
    },
  },
});
