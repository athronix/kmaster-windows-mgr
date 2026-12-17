import { invoke } from '@tauri-apps/api/core';

export type PrivilegedTaskState = 'queued' | 'running' | 'completed' | 'partial' | 'failed' | 'cancelled';
export type PrivilegedCapability = 'cpuTemperature' | 'boost' | 'optimization';

export interface PrivilegedProtocolError {
  code: 'invalidRequest' | 'unsupported' | 'taskNotFound' | 'busy' | 'invalidState' | 'cancelled' | 'internal';
  message: string;
  retryable: boolean;
}

export class PrivilegedTaskError extends Error {
  readonly code: PrivilegedProtocolError['code'];
  readonly retryable: boolean;
  constructor(error: PrivilegedProtocolError) {
    super(error.message);
    this.name = 'PrivilegedTaskError';
    this.code = error.code;
    this.retryable = error.retryable;
  }
}

export interface PrivilegedTaskSummary {
  taskId: string;
  capability: PrivilegedCapability;
  state: PrivilegedTaskState;
  progress: number | null;
  createdAtMs: number;
  startedAtMs: number | null;
  finishedAtMs: number | null;
  eventSeq: number;
}

export interface PrivilegedTaskSnapshot extends PrivilegedTaskSummary {
  cancelRequested: boolean;
}

export interface PrivilegedTaskEvent {
  seq: number;
  atMs: number;
  stage: string;
  progress: number | null;
  message: string | null;
}

export type PrivilegedTaskResult =
  | {
      kind: 'cpuTemperature';
      status: string;
      reading: { celsius: number; sampledAtMs: number } | null;
    }
  | {
      kind: 'boost';
      status: 'completed' | 'partial' | 'failed' | 'busy' | 'unsupported';
      beforeMemoryLoadPercent: number | null;
      afterMemoryLoadPercent: number | null;
      beforeAvailableBytes: number | null;
      afterAvailableBytes: number | null;
      totalObservedReductionBytes: number | null;
      memoryTrimmedProcesses: number;
      memoryFailedProcesses: number;
      processMatchedCount: number;
      processedCount: number;
      durationMs: number;
      verified: boolean;
      message: string | null;
    }
  | {
      kind: 'boostPreview';
      candidates: { pid: number; name: string; workingSetBytes: number }[];
    }
  | {
      kind: 'optimization';
      status: 'completed' | 'partial' | 'failed' | 'busy' | 'unsupported';
      backupId: string | null;
      rules: Array<{
        ruleId: string;
        state: string;
        beforeValue: string | null;
        afterValue: string | null;
        message: string | null;
      }>;
      verified: boolean;
      message: string | null;
    }
  | {
      kind: 'operation';
      affectedCount: number;
      freedBytes: number | null;
      message: string | null;
    };

export interface PrivilegedTaskAccepted {
  kind: 'taskAccepted';
  task: PrivilegedTaskSummary;
}
export interface PrivilegedTaskList {
  kind: 'taskList';
  tasks: PrivilegedTaskSummary[];
  total: number;
}
export interface PrivilegedTaskStatus {
  kind: 'taskStatus';
  task: PrivilegedTaskSnapshot;
  events: PrivilegedTaskEvent[];
}
export interface PrivilegedTaskResultReply {
  kind: 'taskResult';
  task: PrivilegedTaskSnapshot;
  result: PrivilegedTaskResult | null;
}

interface RejectedReply {
  kind: 'rejected';
  error: PrivilegedProtocolError;
}

function isRejected(value: unknown): value is RejectedReply {
  return typeof value === 'object' && value !== null && (value as { kind?: unknown }).kind === 'rejected';
}

async function invokeReply<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const reply = await invoke<unknown>(command, args);
  if (isRejected(reply)) throw new PrivilegedTaskError(reply.error);
  return reply as T;
}

export function listPrivilegedTasks(offset = 0, limit = 32): Promise<PrivilegedTaskList> {
  return invokeReply('privileged_task_list', { offset, limit });
}

export function getPrivilegedTaskStatus(taskId: string, sinceSeq = 0): Promise<PrivilegedTaskStatus> {
  return invokeReply('privileged_task_status', { taskId, sinceSeq });
}

export function getPrivilegedTaskResult(taskId: string): Promise<PrivilegedTaskResultReply> {
  return invokeReply('privileged_task_result', { taskId });
}

export function cancelPrivilegedTask(taskId: string): Promise<PrivilegedTaskStatus> {
  return invokeReply('privileged_task_cancel', { taskId });
}

export function submitPrivilegedTask(
  capability: PrivilegedCapability,
  options: {
    memoryRelease?: boolean;
    processCleanup?: boolean;
    preview?: boolean;
    selectedPids?: number[];
    optimizationAction?: 'preview' | 'apply' | 'verify' | 'restore';
    selectedRuleIds?: string[];
  } = {}
): Promise<PrivilegedTaskAccepted> {
  return invokeReply('privileged_task_submit', {
    capability,
    memoryRelease: options.memoryRelease ?? null,
    processCleanup: options.processCleanup ?? null,
    preview: options.preview ?? null,
    selectedPids: options.selectedPids ?? null,
    optimizationAction: options.optimizationAction ?? null,
    selectedRuleIds: options.selectedRuleIds ?? null,
  });
}

export interface WaitForTaskOptions {
  intervalMs?: number;
  timeoutMs?: number;
  onUpdate?: (status: PrivilegedTaskStatus) => void;
  sleep?: (ms: number) => Promise<void>;
  now?: () => number;
}

const defaultSleep = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

export async function waitForPrivilegedTask(
  taskId: string,
  options: WaitForTaskOptions = {}
): Promise<PrivilegedTaskResultReply> {
  const intervalMs = options.intervalMs ?? 500;
  const timeoutMs = options.timeoutMs ?? 60_000;
  const sleep = options.sleep ?? defaultSleep;
  const now = options.now ?? Date.now;
  const deadline = now() + timeoutMs;
  let sinceSeq = 0;
  for (;;) {
    const status = await getPrivilegedTaskStatus(taskId, sinceSeq);
    options.onUpdate?.(status);
    sinceSeq = status.task.eventSeq;
    if (status.task.state !== 'queued' && status.task.state !== 'running') {
      return getPrivilegedTaskResult(taskId);
    }
    if (now() >= deadline) throw new Error('privileged_task_timeout');
    await sleep(intervalMs);
  }
}
