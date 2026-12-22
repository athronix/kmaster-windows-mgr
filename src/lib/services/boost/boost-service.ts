import { invoke } from '@tauri-apps/api/core';

export type BoostLevel = 'green' | 'yellow' | 'red' | 'unknown';

export interface BoostMonitorSnapshot {
  schemaVersion: number;
  observedAtMs: number;
  cpuPercent: number | null;
  memoryPercent: number | null;
  memoryTotalBytes: number | null;
  memoryUsedBytes: number | null;
  memoryFreeBytes: number | null;
  systemDiskPercent: number | null;
  systemDiskTotalBytes: number | null;
  systemDiskUsedBytes: number | null;
  systemDiskAvailableBytes: number | null;
  networkReceivedBytesPerSecond: number | null;
  networkTransmittedBytesPerSecond: number | null;
  networkInterfaceName: string | null;
  cpuLevel: BoostLevel;
  memoryLevel: BoostLevel;
  systemDiskLevel: BoostLevel;
}

export interface BoostStepResult {
  id: string;
  kind: 'memoryRelease' | 'processCleanup';
  status: 'completed' | 'skipped' | 'unsupported' | 'failed' | 'cancelled';
  observedReductionBytes: number | null;
  processedCount: number | null;
  durationMs: number;
}

export interface BoostOutcome {
  schemaVersion: number;
  status: 'completed' | 'partial' | 'failed' | 'busy' | 'unsupported';
  steps: BoostStepResult[];
  totalObservedReductionBytes: number | null;
  memory: unknown | null;
  durationMs: number;
  monitor: BoostMonitorSnapshot | null;
}

export interface BoostOptions {
  memoryRelease?: boolean;
  processCleanup?: boolean;
}

export function readBoostSnapshot(): Promise<BoostMonitorSnapshot> {
  return invoke('boost_monitor_snapshot');
}

export function runBoost(options: BoostOptions = {}): Promise<BoostOutcome> {
  return invoke('boost_run', {
    options: {
      memoryRelease: options.memoryRelease ?? true,
      processCleanup: options.processCleanup ?? false,
    },
  });
}
