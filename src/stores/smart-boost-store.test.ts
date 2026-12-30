import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { OverviewSmartBoostSnapshot } from '@/lib/models/system-resources/overview-cards';
import { OverviewService } from '@/lib/services/system-resources/overview-service';

import { useSmartBoostStore } from './smart-boost-store';

const { trayLoad, refreshSystemDisk, clearError } = vi.hoisted(() => ({
  trayLoad: vi.fn(async () => undefined),
  refreshSystemDisk: vi.fn(async () => true),
  clearError: vi.fn(),
}));
vi.mock('@/lib/services/system-resources/overview-service', () => ({
  OverviewService: {
    smartBoostRun: vi.fn(),
    smartBoostStatus: vi.fn(),
    smartBoostCancel: vi.fn(),
  },
}));
vi.mock('@/lib/services/diagnostics/logger-service', () => ({
  LoggerService: { warn: vi.fn() },
}));
vi.mock('./tray-panel-store', () => ({
  useTrayPanelStore: () => ({ load: trayLoad }),
}));
vi.mock('./app-store', () => ({
  useAppStore: () => ({ refreshSystemDisk, clearError }),
}));

function snapshot(overrides: Partial<OverviewSmartBoostSnapshot> = {}): OverviewSmartBoostSnapshot {
  return {
    schemaVersion: 1,
    jobId: 'smart-boost-1',
    status: 'running',
    progress: 30,
    cancelRequested: false,
    startedAtMs: 1,
    finishedAtMs: null,
    durationMs: null,
    steps: { memory: 'completed', deepCleanup: 'running', startup: 'pending' },
    result: null,
    ...overrides,
  };
}

const completedSnapshot = snapshot({
  status: 'completed',
  progress: 100,
  finishedAtMs: 2000,
  durationMs: 1999,
  steps: { memory: 'completed', deepCleanup: 'completed', startup: 'completed' },
  result: {
    schemaVersion: 1,
    status: 'completed',
    memoryFreedBytes: 1024,
    memoryItems: 1,
    deepFreedBytes: 2048,
    deepItems: 3,
    startupItems: 2,
    totalItems: 6,
    durationMs: 1999,
    memory: { status: 'completed', items: 1, observedReductionBytes: 1024, durationMs: 500 },
    deepCleanup: {
      status: 'completed',
      items: 3,
      releasedBytes: 2048,
      failedItems: 0,
      ruleIds: ['rule-a'],
      durationMs: 1200,
    },
    startup: {
      status: 'completed',
      items: 2,
      plannedItems: 2,
      failedItems: 0,
      itemIds: ['item-a'],
      durationMs: 300,
    },
  },
});

describe('smart boost store resident API workflow', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it('runs through the resident API and maps the final result', async () => {
    vi.mocked(OverviewService.smartBoostRun).mockResolvedValueOnce(completedSnapshot);
    vi.mocked(OverviewService.smartBoostStatus).mockResolvedValue(snapshot({ progress: 70 }));
    const store = useSmartBoostStore();
    await store.run();
    expect(OverviewService.smartBoostRun).toHaveBeenCalledOnce();
    expect(store.status).toBe('completed');
    expect(store.progress).toBe(100);
    expect(store.result).toEqual({
      memoryFreedBytes: 1024,
      memoryItems: 1,
      deepFreedBytes: 2048,
      deepItems: 3,
      startupItems: 2,
      totalItems: 6,
    });
    expect(trayLoad).toHaveBeenCalledOnce();
    expect(refreshSystemDisk).toHaveBeenCalledOnce();
    expect(clearError).toHaveBeenCalledOnce();
  });

  it('polls status for progress and cancels through the resident API', async () => {
    vi.useFakeTimers();
    let finish!: (value: OverviewSmartBoostSnapshot) => void;
    vi.mocked(OverviewService.smartBoostRun).mockReturnValueOnce(
      new Promise(resolve => {
        finish = resolve;
      })
    );
    vi.mocked(OverviewService.smartBoostStatus).mockResolvedValue(snapshot({ progress: 70 }));
    vi.mocked(OverviewService.smartBoostCancel).mockResolvedValue(snapshot({ cancelRequested: true }));
    const store = useSmartBoostStore();
    const run = store.run();
    await vi.advanceTimersByTimeAsync(140);
    expect(store.progress).toBe(70);
    await store.cancel();
    expect(OverviewService.smartBoostCancel).toHaveBeenCalledOnce();
    expect(store.cancelRequested).toBe(true);
    finish(snapshot({ status: 'cancelled', progress: 100, cancelRequested: true }));
    await run;
    expect(store.status).toBe('cancelled');
    expect(refreshSystemDisk).not.toHaveBeenCalled();
  });

  it('reports a failed run without keeping a fabricated result', async () => {
    vi.mocked(OverviewService.smartBoostRun).mockRejectedValueOnce(new Error('unavailable'));
    const store = useSmartBoostStore();
    await store.run();
    expect(store.status).toBe('failed');
    expect(store.result).toBeNull();
    expect(store.progress).toBe(100);
  });
});
