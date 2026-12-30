// @vitest-environment happy-dom

import { flushPromises, shallowMount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { i18n } from '@/i18n';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { OperatingSystemService } from '@/lib/services/settings/operating-system-service';
import { emptyReadings } from '@/lib/utils/system-resources/system-resources';
import MdSwitch from '@/components/custom/md-switch.vue';
import { Select } from '@/components/ui/select';

import MemoryCleanupPage from './index.vue';

function readingFixture(
  applications: { id: string; name: string; usedBytes: number; canQuit: boolean; suggestion?: string }[]
) {
  return {
    ...emptyReadings(),
    revision: 1,
    observedAtMs: 10_000,
    memory: {
      status: 'ready',
      sampledAtMs: 10_000,
      value: {
        schemaVersion: 5,
        sampledAtMs: 10_000,
        memory: {
          totalBytes: 16 * 1024 ** 3,
          usedBytes: 8 * 1024 ** 3,
          freeBytes: 8 * 1024 ** 3,
          swapUsedBytes: 0,
          usedPercent: 50,
          pressure: 'normal',
          processCount: 4,
        },
        processes: null,
      },
    },
    memoryProcesses: {
      status: 'ready',
      sampledAtMs: 10_000,
      value: {
        usageKind: 'privateWorkingSet',
        readableProcessCount: applications.length,
        omittedProcessCount: 0,
        applications: applications.map(app => ({
          id: app.id,
          name: app.name,
          processCount: 1,
          iconPath: null,
          isBundle: false,
          canQuit: app.canQuit,
          canForceQuit: app.canQuit,
          usedBytes: app.usedBytes,
          readableProcessCount: 1,
        })),
      },
    },
  } as never;
}

beforeEach(() => {
  setActivePinia(createPinia());
  i18n.global.locale.value = 'zh-CN';
  vi.spyOn(OperatingSystemService, 'isWindows').mockReturnValue(true);
  vi.spyOn(OperatingSystemService, 'isLinux').mockReturnValue(false);
  vi.spyOn(OperatingSystemService, 'isMacOs').mockReturnValue(false);
  vi.spyOn(ResidentService, 'reading').mockResolvedValue(
    readingFixture([
      { id: 'edge', name: 'Microsoft Edge', usedBytes: 800 * 1024 ** 2, canQuit: true },
      { id: 'python', name: 'python.exe', usedBytes: 120 * 1024 ** 2, canQuit: true },
      { id: 'explorer', name: 'explorer.exe', usedBytes: 80 * 1024 ** 2, canQuit: true },
    ])
  );
  vi.spyOn(ResidentService, 'onReading').mockResolvedValue(() => undefined);
  vi.spyOn(ResidentService, 'savePreferences').mockResolvedValue(undefined as never);
});

afterEach(() => vi.restoreAllMocks());

describe('memory cleanup page schemes', () => {
  it('does not render the removed non-interactive smart cleanup badge', async () => {
    const wrapper = shallowMount(MemoryCleanupPage, {
      global: {
        plugins: [i18n],
        stubs: {
          MdPageShell: { template: '<div><slot name="tabs" /><slot /></div>' },
          MdCleanupTabs: true,
          MdTooltip: { template: '<div><slot /></div>' },
          MdIcon: true,
          MdSwitch,
        },
      },
    });
    await flushPromises();
    expect(wrapper.find('.summary-badge').exists()).toBe(false);
    expect(wrapper.text()).not.toContain('智能清理推荐');
    wrapper.unmount();
  });

  it('toggles process selection and switches to custom scheme when user edits selection', async () => {
    const wrapper = shallowMount(MemoryCleanupPage, {
      global: {
        plugins: [i18n],
        stubs: {
          MdPageShell: { template: '<div><slot name="tabs" /><slot /></div>' },
          MdCleanupTabs: true,
          MdTooltip: { template: '<div><slot /></div>' },
          MdIcon: true,
          MdSwitch,
        },
      },
    });
    await flushPromises();
    const switches = wrapper.findAllComponents(MdSwitch);
    expect(switches.length).toBeGreaterThan(0);
    // first selectable row is Microsoft Edge
    await switches[0].trigger('click');
    await flushPromises();
    expect(wrapper.findComponent(Select).props('modelValue')).toBe('custom');
    expect(wrapper.text()).toContain('已选择 2 项');
    wrapper.unmount();
  });

  it('switching scheme updates process selection set', async () => {
    const wrapper = shallowMount(MemoryCleanupPage, {
      global: {
        plugins: [i18n],
        stubs: {
          MdPageShell: { template: '<div><slot name="tabs" /><slot /></div>' },
          MdCleanupTabs: true,
          MdTooltip: { template: '<div><slot /></div>' },
          MdIcon: true,
          MdSwitch,
        },
      },
    });
    await flushPromises();
    const select = wrapper.findComponent(Select);
    select.vm.$emit('update:modelValue', 'processCleanup');
    await flushPromises();
    expect(select.props('modelValue')).toBe('processCleanup');
    expect(wrapper.text()).toContain('已选择 3 项');
    wrapper.unmount();
  });
});
