import { defineStore } from 'pinia';

import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { OverviewService } from '@/lib/services/system-resources/overview-service';
import type {
  OverviewSmartBoostResult,
  OverviewSmartBoostRunStatus,
} from '@/lib/models/system-resources/overview-cards';

import { useAppStore } from './app-store';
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

let progressTimer: ReturnType<typeof setInterval> | undefined;

function mapResult(result: OverviewSmartBoostResult | null): SmartBoostResult | null {
  if (!result) return null;
  return {
    memoryFreedBytes: result.memoryFreedBytes,
    memoryItems: result.memoryItems,
    deepFreedBytes: result.deepFreedBytes,
    deepItems: result.deepItems,
    startupItems: result.startupItems,
    totalItems: result.totalItems,
  };
}

function mapRunStatus(status: OverviewSmartBoostRunStatus): SmartBoostStatus {
  if (status === 'idle' || status === 'running') return 'failed';
  return status;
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
      const trayStore = useTrayPanelStore();
      const appStore = useAppStore();
      // One-click boost is an independent action; clear any stale scan/cleanup
      // error left from an earlier workflow so completion is not paired with an
      // unrelated global error toast.
      appStore.clearError();
      this.status = 'running';
      this.progress = 4;
      this.cancelRequested = false;
      this.result = null;
      let polling = false;
      progressTimer = setInterval(() => {
        if (this.status !== 'running' || polling) return;
        polling = true;
        void OverviewService.smartBoostStatus()
          .then(snapshot => {
            if (this.status === 'running') {
              this.progress = Math.min(94, Math.max(this.progress, snapshot.progress));
            }
          })
          .catch(() => undefined)
          .finally(() => {
            polling = false;
          });
      }, 140);

      try {
        const snapshot = await OverviewService.smartBoostRun();
        this.progress = 100;
        this.result = mapResult(snapshot.result);
        this.status = mapRunStatus(snapshot.status);
        if (this.status === 'completed') {
          void trayStore.load();
          void appStore.refreshSystemDisk().catch(() => undefined);
        }
      } catch (error) {
        LoggerService.warn('boost', 'smart_boost_failed', { error });
        this.progress = 100;
        this.status = 'failed';
        this.result = null;
      } finally {
        if (progressTimer) {
          clearInterval(progressTimer);
          progressTimer = undefined;
        }
      }
    },
    async cancel() {
      if (this.status !== 'running' || this.cancelRequested) return;
      this.cancelRequested = true;
      this.progress = Math.min(this.progress, 99);
      try {
        await OverviewService.smartBoostCancel();
      } catch (error) {
        LoggerService.warn('boost', 'smart_boost_cancel_failed', { error });
      }
    },
  },
});
