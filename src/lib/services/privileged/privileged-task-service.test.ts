import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  cancelPrivilegedTask,
  getPrivilegedTaskResult,
  getPrivilegedTaskStatus,
  listPrivilegedTasks,
  PrivilegedTaskError,
  submitPrivilegedTask,
  waitForPrivilegedTask,
} from '@/lib/services/privileged/privileged-task-service';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

const task = {
  taskId: 'task-1',
  capability: 'cpuTemperature',
  state: 'completed',
  progress: 100,
  createdAtMs: 1,
  startedAtMs: 2,
  finishedAtMs: 3,
  eventSeq: 2,
};

describe('privileged task service', () => {
  beforeEach(() => vi.clearAllMocks());

  it('maps typed task commands to host calls', async () => {
    invoke.mockResolvedValueOnce({ kind: 'taskList', tasks: [task], total: 1 });
    await expect(listPrivilegedTasks(0, 16)).resolves.toMatchObject({ total: 1 });
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_list', { offset: 0, limit: 16 });

    invoke.mockResolvedValueOnce({ kind: 'taskAccepted', task });
    await submitPrivilegedTask('cpuTemperature');
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_submit', {
      capability: 'cpuTemperature',
      memoryRelease: null,
      processCleanup: null,
      preview: null,
      selectedPids: null,
      optimizationAction: null,
      selectedRuleIds: null,
    });

    invoke.mockResolvedValueOnce({ kind: 'taskAccepted', task });
    await submitPrivilegedTask('optimization', {
      optimizationAction: 'apply',
      selectedRuleIds: ['boot-optimize-enable'],
    });
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_submit', {
      capability: 'optimization',
      memoryRelease: null,
      processCleanup: null,
      preview: null,
      selectedPids: null,
      optimizationAction: 'apply',
      selectedRuleIds: ['boot-optimize-enable'],
    });

    invoke.mockResolvedValueOnce({ kind: 'taskAccepted', task });
    await submitPrivilegedTask('boost', { memoryRelease: false, processCleanup: true, preview: true });
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_submit', {
      capability: 'boost',
      memoryRelease: false,
      processCleanup: true,
      preview: true,
      selectedPids: null,
      optimizationAction: null,
      selectedRuleIds: null,
    });

    invoke.mockResolvedValueOnce({ kind: 'taskAccepted', task });
    await submitPrivilegedTask('boost', { memoryRelease: false, processCleanup: true, selectedPids: [101, 202] });
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_submit', {
      capability: 'boost',
      memoryRelease: false,
      processCleanup: true,
      preview: null,
      selectedPids: [101, 202],
      optimizationAction: null,
      selectedRuleIds: null,
    });

    invoke.mockResolvedValueOnce({ kind: 'taskStatus', task, events: [] });
    await getPrivilegedTaskStatus('task-1', 4);
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_status', { taskId: 'task-1', sinceSeq: 4 });

    invoke.mockResolvedValueOnce({ kind: 'taskResult', task, result: null });
    await getPrivilegedTaskResult('task-1');
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_result', { taskId: 'task-1' });

    invoke.mockResolvedValueOnce({ kind: 'taskStatus', task, events: [] });
    await cancelPrivilegedTask('task-1');
    expect(invoke).toHaveBeenLastCalledWith('privileged_task_cancel', { taskId: 'task-1' });
  });

  it('throws structured protocol errors', async () => {
    invoke.mockResolvedValueOnce({
      kind: 'rejected',
      error: { code: 'unsupported', message: 'capability is not registered', retryable: false },
    });
    const rejected = submitPrivilegedTask('boost');
    await expect(rejected).rejects.toMatchObject({
      name: 'PrivilegedTaskError',
      code: 'unsupported',
      retryable: false,
    });
    await expect(rejected).rejects.toBeInstanceOf(PrivilegedTaskError);
  });

  it('polls active tasks with sinceSeq until terminal and restores the result', async () => {
    const queued = { ...task, state: 'queued', progress: null, eventSeq: 0, finishedAtMs: null };
    const running = { ...task, state: 'running', eventSeq: 1, finishedAtMs: null };
    const completed = { ...task, state: 'completed' };
    invoke
      .mockResolvedValueOnce({ kind: 'taskStatus', task: queued, events: [] })
      .mockResolvedValueOnce({ kind: 'taskStatus', task: running, events: [] })
      .mockResolvedValueOnce({ kind: 'taskStatus', task: completed, events: [] })
      .mockResolvedValueOnce({
        kind: 'taskResult',
        task: completed,
        result: { kind: 'cpuTemperature', status: 'unsupportedHardware', reading: null },
      });
    const seen: string[] = [];
    const status = vi.fn();
    const result = await waitForPrivilegedTask('task-1', {
      onUpdate: value => {
        seen.push(value.task.state);
        status(value);
      },
      sleep: vi.fn().mockResolvedValue(undefined),
      now: () => 0,
      timeoutMs: 1000,
    });
    expect(seen).toEqual(['queued', 'running', 'completed']);
    expect(invoke.mock.calls[1]).toEqual(['privileged_task_status', { taskId: 'task-1', sinceSeq: 0 }]);
    expect(invoke.mock.calls[2]).toEqual(['privileged_task_status', { taskId: 'task-1', sinceSeq: 1 }]);
    expect(result.result?.kind).toBe('cpuTemperature');
  });

  it('times out active polling with a stable error', async () => {
    invoke.mockResolvedValueOnce({
      kind: 'taskStatus',
      task: { ...task, state: 'running', finishedAtMs: null },
      events: [],
    });
    await expect(
      waitForPrivilegedTask('task-1', {
        intervalMs: 1,
        timeoutMs: 0,
        sleep: vi.fn().mockResolvedValue(undefined),
        now: () => 10,
      })
    ).rejects.toThrow('privileged_task_timeout');
  });
});
