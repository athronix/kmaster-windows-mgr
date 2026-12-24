// @vitest-environment happy-dom
import { createPinia } from 'pinia';
import { shallowMount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';

import type { StartupArtifact, StartupCatalog, StartupOwnerGroup } from '@/lib/models/startup/startup';
import { startupDraftStatesForPreset } from '@/lib/utils/startup/startup-draft';
import { i18n } from '@/i18n';

import { Select } from '@/components/ui/select';
import MdSwitch from '@/components/custom/md-switch.vue';
import StartupPage from './index.vue';

vi.mock('@tauri-apps/plugin-os', () => ({ platform: () => 'windows' }));

function artifact(itemId: string, sourceKind: StartupArtifact['sourceKind'] = 'startupFolder'): StartupArtifact {
  return {
    itemId,
    sourceId: 'windows.startup_folder.user',
    sourceKind,
    scope: 'currentUser',
    triggers: ['userLogon'],
    displayName: `App ${itemId}`,
    configurationPath: null,
    target: { kind: 'executable', path: null, executableName: `${itemId}.exe`, arguments: [] },
    ownerName: 'Example',
    publisher: null,
    summary: null,
    summarySource: 'unavailable',
    version: null,
    iconPath: null,
    identityConfidence: 'exact',
    configuredState: 'enabled',
    runtimeState: 'stopped',
    controlCapability: 'toggleable',
    trust: 'verified',
    modifiedAtMs: null,
    diagnostics: [],
    removalSupported: false,
    removableOrphan: false,
  };
}

const catalog: StartupCatalog = {
  schemaVersion: 3,
  scanId: 'scan',
  catalogRevision: 'rev',
  scannedAtMs: 1,
  complete: true,
  artifacts: [artifact('folder'), artifact('service', 'service')],
  groups: [
    {
      groupId: 'folder',
      name: 'App folder',
      publisher: null,
      summary: null,
      summarySource: 'unavailable',
      version: null,
      iconPath: null,
      identityConfidence: 'exact',
      itemIds: ['folder'],
      sourceKinds: ['startupFolder'],
      triggers: ['userLogon'],
      scopes: ['currentUser'],
      configuredState: 'allEnabled',
      controlState: 'allToggleable',
      systemItem: false,
    },
    {
      groupId: 'service',
      name: 'Service',
      publisher: null,
      summary: null,
      summarySource: 'unavailable',
      version: null,
      iconPath: null,
      identityConfidence: 'exact',
      itemIds: ['service'],
      sourceKinds: ['service'],
      triggers: ['boot'],
      scopes: ['machine'],
      configuredState: 'allEnabled',
      controlState: 'allToggleable',
      systemItem: false,
    } satisfies StartupOwnerGroup,
  ],
  coverage: [],
  summary: {
    itemCount: 2,
    groupCount: 2,
    enabledCount: 2,
    disabledCount: 0,
    unknownStateCount: 0,
    elevationRequiredCount: 0,
    systemItemCount: 0,
  },
  elapsedMs: 1,
};

const passthroughStub = { template: '<div><slot /></div>' };

function page(props: Record<string, unknown> = {}) {
  return shallowMount(StartupPage, {
    props: {
      catalog,
      scanning: false,
      cancelling: false,
      preparingChange: false,
      executingChange: false,
      cancellingChange: false,
      pendingPlan: null,
      lastChangeResult: null,
      desiredStates: startupDraftStatesForPreset(catalog, 'current'),
      scheme: 'current',
      activeView: 'items',
      ...props,
    },
    global: {
      plugins: [createPinia(), i18n],
      renderStubDefaultSlot: true,
      stubs: {
        MdPageShell: {
          template: '<div><slot name="tabs" /><slot name="actions" /><slot /><slot name="footer" /></div>',
        },
        MdActionBarContainer: passthroughStub,
        MdCatalogList: passthroughStub,
        MdCatalogListItem: {
          props: ['title', 'description'],
          template:
            '<article class="pending-row"><h3>{{ title }}</h3><p>{{ description }}</p><slot name="actions" /></article>',
        },
        MdEmptyState: true,
        MdStartupRow: true,
        MdOperationWorkspace: true,
        MdResultWorkspace: passthroughStub,
        MdResultTable: passthroughStub,
        MdSwitch,
      },
    },
  });
}

describe('startup cleanup presets and pending view', () => {
  it('offers current and smart presets and applies pending switches', async () => {
    const smart = startupDraftStatesForPreset(catalog, 'smart');
    const wrapper = page({ desiredStates: smart, scheme: 'smart' });
    expect(wrapper.text()).toContain(i18n.global.t('startup.scheme.smart'));
    expect(wrapper.get('.apply-button').text()).toContain('1');
    await wrapper.get('.apply-button').trigger('click');
    await new Promise(resolve => setTimeout(resolve, 10));
    expect(wrapper.emitted('prepareChange')).toEqual([[{ itemIds: ['folder'], desiredState: 'disabled' }]]);
    await wrapper.findComponent(Select).vm.$emit('update:modelValue', 'current');
    expect(wrapper.emitted('updateScheme')).toEqual([['current']]);
    wrapper.unmount();
  });

  it('shows custom only while switch edits differ and renders pending rows in the pending view', async () => {
    const desiredStates = startupDraftStatesForPreset(catalog, 'current');
    const custom = { ...desiredStates, folder: 'disabled' as const, service: 'disabled' as const };
    const wrapper = page({ desiredStates: custom, scheme: 'custom', activeView: 'pending' });
    expect(wrapper.findAll('.pending-row')).toHaveLength(2);
    expect(wrapper.text()).toContain(i18n.global.t('startup.scheme.custom'));
    const switches = wrapper.findAllComponents(MdSwitch);
    expect(switches.length).toBe(2);
    await switches[0].vm.$emit('update:modelValue', true);
    expect(wrapper.emitted('updateArtifactDesired')).toEqual([['folder', 'enabled']]);
    await wrapper.get('.change-summary').trigger('click');
    expect(wrapper.emitted('update:activeView')).toEqual([['pending']]);
    wrapper.unmount();
  });
});
