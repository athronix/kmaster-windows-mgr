import { defineStore } from 'pinia';

import { CLEANUP_OPERATION_IDS, CLEANUP_SCAN_SCOPE_MODES } from '@/lib/models/cleanup/cleanup';
import { STANDARD_CLEANUP_SCAN_SCOPE } from '@/lib/models/cleanup/cleanup';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { defaultSelectedRuleIds } from '@/lib/utils/cleanup/cleanup-rule-selection';
import { recommendedStartupDisableItemIds } from '@/lib/utils/startup/startup-smart-recommendation';

import { useAppStore } from './app-store';
import { useCleanupStore } from './cleanup-store';
import { useStartupStore } from './startup-store';
import { useTrayPanelStore } from './tray-panel-store';

export type SmartBoostStatus = 'idle' | 'running' | 'completed' | 'cancelled' | 'failed';

export interface SmartBoostResult {
  memoryFreedBytes: number | null;
  memoryItems: number;
  deepFreedBytes: number;
  deepItems: number;
  startupItems: number;
  totalItems: number;
}

interface SmartBoostState {
  status: SmartBoostStatus;
  progress: number;
  cancelRequested: boolean;
  result: SmartBoostResult | null;
}

interface MemoryTaskOutcome {
  items: number;
  bytes: number | null;
  succeeded: boolean;
}

interface DeepTaskOutcome {
  items: number;
  bytes: number;
  succeeded: boolean;
}

interface StartupTaskOutcome {
  items: number;
  succeeded: boolean;
}

let progressTimer: ReturnType<typeof setInterval> | undefined;

function wait(milliseconds: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, milliseconds));
}

async function waitWhile(predicate: () => boolean, timeoutMs = 120_000): Promise<boolean> {
  const deadline = Date.now() + timeoutMs;
  while (predicate()) {
    if (Date.now() >= deadline) return false;
    await wait(100);
  }
  return true;
}

export const useSmartBoostStore = defineStore('smart-boost', {
  state: (): SmartBoostState => ({
    status: 'idle',
    progress: 0,
    cancelRequested: false,
    result: null,
  }),
  actions: {
    async run() {
      if (this.status === 'running') return;
      const cleanupStore = useCleanupStore();
      const startupStore = useStartupStore();
      const trayStore = useTrayPanelStore();
      const appStore = useAppStore();
      this.status = 'running';
      this.progress = 4;
      this.cancelRequested = false;
      this.result = null;
      progressTimer = setInterval(() => {
        if (this.status !== 'running') return;
        const next = this.progress + Math.max(1, (94 - this.progress) * 0.055);
        this.progress = Math.min(94, Math.round(next));
      }, 140);

      const memoryTask = (async (): Promise<MemoryTaskOutcome> => {
        const outcome = await ResidentService.releaseMemory();
        return {
          items: 1,
          bytes: outcome.observedReductionBytes ?? null,
          succeeded: outcome.status === 'completed',
        };
      })();

      const deepTask = (async (): Promise<DeepTaskOutcome> => {
        if (this.cancelRequested) return { items: 0, bytes: 0, succeeded: false };
        if (cleanupStore.loading) {
          const finished = await waitWhile(() => cleanupStore.loading && !this.cancelRequested, 120_000);
          if (!finished || this.cancelRequested) return { items: 0, bytes: 0, succeeded: false };
        }
        const standardScanReady =
          cleanupStore.scan && cleanupStore.scanScope.mode === CLEANUP_SCAN_SCOPE_MODES.standard;
        if (!standardScanReady) {
          const scanned = await cleanupStore.scanCandidates(STANDARD_CLEANUP_SCAN_SCOPE);
          if (!scanned || this.cancelRequested || !cleanupStore.scan) {
            return { items: 0, bytes: 0, succeeded: false };
          }
        }
        const scan = cleanupStore.scan;
        if (!scan) return { items: 0, bytes: 0, succeeded: false };
        const recommendedIds = defaultSelectedRuleIds(scan.rules);
        cleanupStore.setRulesSelected(
          scan.rules.map(rule => rule.ruleId),
          false
        );
        cleanupStore.setRulesSelected(recommendedIds, true);
        if (!recommendedIds.length) return { items: 0, bytes: 0, succeeded: true };
        if (this.cancelRequested) return { items: 0, bytes: 0, succeeded: false };
        const executed = await cleanupStore.execute(false, crypto.randomUUID());
        const result = cleanupStore.result;
        return {
          items: executed ? recommendedIds.length : 0,
          bytes: executed && result ? result.releasedBytes : 0,
          succeeded: executed,
        };
      })();

      const startupTask = (async (): Promise<StartupTaskOutcome> => {
        if (this.cancelRequested) return { items: 0, succeeded: false };
        if (startupStore.scanning) {
          const finished = await waitWhile(() => startupStore.scanning && !this.cancelRequested, 120_000);
          if (!finished || this.cancelRequested) return { items: 0, succeeded: false };
        }
        if (!startupStore.catalog) {
          await startupStore.scan();
          if (!startupStore.catalog || this.cancelRequested) return { items: 0, succeeded: false };
        }
        const itemIds = recommendedStartupDisableItemIds(startupStore.catalog);
        if (!itemIds.length) return { items: 0, succeeded: true };
        await startupStore.prepareChange(itemIds, 'disabled');
        if (this.cancelRequested) {
          startupStore.clearPendingPlan();
          return { items: 0, succeeded: false };
        }
        if (!startupStore.pendingPlan) return { items: 0, succeeded: false };
        await startupStore.executeChange('KmasterMgr requires administrator permission to change startup items');
        const result = startupStore.lastChangeResult;
        return {
          items: result?.changedCount ?? 0,
          succeeded: result !== null,
        };
      })();

      const [memorySettled, deepSettled, startupSettled] = await Promise.allSettled([
        memoryTask,
        deepTask,
        startupTask,
      ]);
      if (progressTimer) {
        clearInterval(progressTimer);
        progressTimer = undefined;
      }

      const memory: MemoryTaskOutcome =
        memorySettled.status === 'fulfilled' ? memorySettled.value : { items: 0, bytes: null, succeeded: false };
      const deep: DeepTaskOutcome =
        deepSettled.status === 'fulfilled' ? deepSettled.value : { items: 0, bytes: 0, succeeded: false };
      const startup: StartupTaskOutcome =
        startupSettled.status === 'fulfilled' ? startupSettled.value : { items: 0, succeeded: false };

      if (memorySettled.status === 'rejected') {
        LoggerService.warn('boost', 'smart_boost_memory_failed', { error: memorySettled.reason });
      }
      if (deepSettled.status === 'rejected') {
        LoggerService.warn('boost', 'smart_boost_cleanup_failed', { error: deepSettled.reason });
      }
      if (startupSettled.status === 'rejected') {
        LoggerService.warn('boost', 'smart_boost_startup_failed', { error: startupSettled.reason });
      }

      this.result = {
        memoryFreedBytes: memory.bytes,
        memoryItems: memory.items,
        deepFreedBytes: deep.bytes,
        deepItems: deep.items,
        startupItems: startup.items,
        totalItems: memory.items + deep.items + startup.items,
      };
      this.progress = 100;
      this.status = this.cancelRequested
        ? 'cancelled'
        : memory.succeeded || deep.succeeded || startup.succeeded
          ? 'completed'
          : 'failed';
      if (this.status === 'completed') {
        void trayStore.load();
        void appStore.refreshSystemDisk().catch(() => undefined);
      }
    },
    async cancel() {
      if (this.status !== 'running' || this.cancelRequested) return;
      this.cancelRequested = true;
      const cleanupStore = useCleanupStore();
      const startupStore = useStartupStore();
      const requests: Promise<unknown>[] = [];
      if (cleanupStore.loading) {
        if (cleanupStore.operation === CLEANUP_OPERATION_IDS.cleaning) {
          requests.push(cleanupStore.cancelExecution().catch(() => undefined));
        } else if (cleanupStore.operation === CLEANUP_OPERATION_IDS.scanning) {
          requests.push(cleanupStore.cancelScan());
        }
      }
      if (startupStore.scanning) requests.push(startupStore.cancelScan());
      if (startupStore.preparingChange || startupStore.executingChange) {
        requests.push(startupStore.cancelChange());
      }
      this.progress = Math.min(this.progress, 99);
      await Promise.allSettled(requests);
    },
  },
});
