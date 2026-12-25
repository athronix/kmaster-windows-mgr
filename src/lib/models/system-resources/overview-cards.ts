import type { VolumeInfo } from '@/lib/models/storage/volume';

export interface OverviewNetworkActivity {
  interfaceName: string | null;
  uploadBytesPerSecond: number | null;
  downloadBytesPerSecond: number | null;
}

export interface OverviewDiskActivity {
  readBytesPerSecond: number | null;
  writeBytesPerSecond: number | null;
}

export interface OverviewDeviceStatus {
  cpuPercent: number | null;
  memoryPercent: number | null;
  gpuPercent: number | null;
  cpuTemperatureCelsius: number | null;
  network: OverviewNetworkActivity;
  diskIo: OverviewDiskActivity;
}

export interface OverviewDeviceInfo {
  hostName: string | null;
  cpuModel: string | null;
  cpuNominalFrequencyMhz: number | null;
  memoryTotalBytes: number | null;
  gpuName: string | null;
  operatingSystem: string;
  osVersion: string | null;
  architecture: string;
  uptimeSeconds: number;
}

export interface OverviewStartupCard {
  total: number;
  enabled: number;
  disabled: number;
  leftover: number;
  recommendedDisableCount: number;
  scanId: string | null;
  catalogRevision: string | null;
  scannedAtMs: number | null;
  complete: boolean | null;
}

export interface OverviewDiskSpace {
  systemVolume: VolumeInfo | null;
  volumes: VolumeInfo[];
}

export interface OverviewCardsSnapshot {
  schemaVersion: number;
  generatedAtMs: number;
  observedAtMs: number;
  deviceStatus: OverviewDeviceStatus;
  deviceInfo: OverviewDeviceInfo;
  startup: OverviewStartupCard | null;
  diskSpace: OverviewDiskSpace;
}

export type OverviewSmartBoostRunStatus = 'idle' | 'running' | 'completed' | 'cancelled' | 'failed';

export type OverviewSmartBoostStepStatus =
  'pending' | 'running' | 'completed' | 'cancelled' | 'unsupported' | 'failed' | 'busy';

export interface OverviewSmartBoostStepStates {
  memory: OverviewSmartBoostStepStatus;
  deepCleanup: OverviewSmartBoostStepStatus;
  startup: OverviewSmartBoostStepStatus;
}

export interface OverviewSmartBoostMemoryResult {
  status: OverviewSmartBoostStepStatus;
  items: number;
  observedReductionBytes: number | null;
  durationMs: number;
}

export interface OverviewSmartBoostDeepCleanupResult {
  status: OverviewSmartBoostStepStatus;
  items: number;
  releasedBytes: number;
  failedItems: number;
  ruleIds: string[];
  durationMs: number;
}

export interface OverviewSmartBoostStartupResult {
  status: OverviewSmartBoostStepStatus;
  items: number;
  plannedItems: number;
  failedItems: number;
  itemIds: string[];
  durationMs: number;
}

export interface OverviewSmartBoostResult {
  schemaVersion: number;
  status: OverviewSmartBoostRunStatus;
  memoryFreedBytes: number | null;
  memoryItems: number;
  deepFreedBytes: number;
  deepItems: number;
  startupItems: number;
  totalItems: number;
  durationMs: number;
  memory: OverviewSmartBoostMemoryResult;
  deepCleanup: OverviewSmartBoostDeepCleanupResult;
  startup: OverviewSmartBoostStartupResult;
}

export interface OverviewSmartBoostSnapshot {
  schemaVersion: number;
  jobId: string | null;
  status: OverviewSmartBoostRunStatus;
  progress: number;
  cancelRequested: boolean;
  startedAtMs: number | null;
  finishedAtMs: number | null;
  durationMs: number | null;
  steps: OverviewSmartBoostStepStates;
  result: OverviewSmartBoostResult | null;
}
