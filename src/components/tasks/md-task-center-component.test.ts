// @vitest-environment happy-dom

import { flushPromises, mount } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { i18n } from '@/i18n';
import { listPrivilegedTasks } from '@/lib/services/privileged/privileged-task-service';
import MdTaskCenter from './md-task-center.vue';

vi.mock('@/lib/services/privileged/privileged-task-service', () => ({
  listPrivilegedTasks: vi.fn(),
  cancelPrivilegedTask: vi.fn(),
  getPrivilegedTaskResult: vi.fn(),
  getPrivilegedTaskStatus: vi.fn(),
  waitForPrivilegedTask: vi.fn(),
  PrivilegedTaskError: class extends Error {
    code = 'internal';
    retryable = false;
  },
}));
vi.mock('@/lib/services/diagnostics/logger-service', () => ({
  LoggerService: { warn: vi.fn() },
}));

async function mountComponent() {
  const wrapper = mount(MdTaskCenter, {
    global: {
      plugins: [i18n],
      stubs: {
        MdTooltip: { template: '<div><slot /></div>' },
      },
    },
  });
  await wrapper.find('.task-toggle').trigger('click');
  await flushPromises();
  return wrapper;
}

describe('task center', () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(() => vi.restoreAllMocks());

  it('shows the empty state and keeps refresh usable when the privileged service is unavailable', async () => {
    vi.mocked(listPrivilegedTasks).mockRejectedValue(new Error('privileged_task_list_failed'));
    const wrapper = await mountComponent();
    expect(wrapper.text()).toContain(i18n.global.t('taskCenter.empty'));
    expect(wrapper.text()).not.toContain(i18n.global.t('taskCenter.loadFailed'));
    const refresh = wrapper.find('.task-head button');
    expect(refresh.attributes('disabled')).toBeUndefined();
    await refresh.trigger('click');
    await flushPromises();
    expect(listPrivilegedTasks).toHaveBeenCalledTimes(2);
    wrapper.unmount();
  });

  it('renders returned privileged tasks', async () => {
    vi.mocked(listPrivilegedTasks).mockResolvedValueOnce({
      kind: 'taskList',
      total: 1,
      tasks: [
        {
          taskId: 'task-1',
          capability: 'boost',
          state: 'completed',
          progress: 100,
          createdAtMs: 1,
          startedAtMs: 2,
          finishedAtMs: 3,
          eventSeq: 1,
        },
      ],
    });
    const wrapper = await mountComponent();
    expect(wrapper.text()).toContain('task-1');
    expect(wrapper.text()).toContain(i18n.global.t('taskCenter.state.completed'));
    wrapper.unmount();
  });
});
