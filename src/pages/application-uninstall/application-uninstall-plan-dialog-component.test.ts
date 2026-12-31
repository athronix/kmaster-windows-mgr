// @vitest-environment happy-dom
import { shallowMount } from '@vue/test-utils';
import { createI18n } from 'vue-i18n';
import { describe, expect, it, vi } from 'vitest';

import type { ApplicationUninstallCandidate } from '@/lib/models/applications/application';
import en from '@/locales/en-US.json';
import PlanDialog from './components/md-application-uninstall-plan-dialog.vue';

vi.mock('@tauri-apps/plugin-os', () => ({ platform: () => 'windows' }));

function candidate(totalBytes: number): ApplicationUninstallCandidate {
  return {
    applicationId: `application-${totalBytes}`,
    primaryIdentifier: `private-${totalBytes}`,
    sourceIdentities: [],
    systemKind: 'unclassified',
    name: 'Example app',
    version: null,
    publisher: null,
    estimatedBytes: totalBytes,
    dates: { lastUsed: null, installed: null, readStatus: 'unavailable' },
    platform: 'windowsRegistry',
    installerKind: 'windowsRegistered',
    executionMode: 'externalClient',
    capability: 'ready',
    recordState: 'installed',
    uninstallDiagnostic: null,
    applicationPath: null,
    possibleRelatedPaths: [],
    iconPath: null,
    runningProcesses: [],
    totalBytes,
    defaultSelectedBytes: totalBytes,
    associatedDataComplete: false,
    components: [
      {
        componentId: `component-${totalBytes}`,
        kind: 'nativeInstaller',
        risk: 'required',
        path: null,
        bytes: totalBytes,
        fileCount: totalBytes ? 1 : 0,
        defaultSelected: true,
      },
    ],
  };
}

function render(
  selectedCandidates: ApplicationUninstallCandidate[],
  summary?: { previewedBytes: number; expectedBytes: number }
) {
  return shallowMount(PlanDialog, {
    props: {
      open: true,
      plan: summary
        ? {
            schemaVersion: 1,
            batchId: 'batch',
            batchHash: 'hash',
            createdAtMs: 0,
            catalogRevision: 'revision',
            plans: [],
            expectedBytes: summary.expectedBytes,
          }
        : null,
      preview: summary
        ? {
            batchId: 'batch',
            expectedBytes: summary.expectedBytes,
            previewedBytes: summary.previewedBytes,
            releasedBytes: 0,
            selectedApplicationCount: selectedCandidates.length,
            previewedApplicationCount: selectedCandidates.length,
            affectedApplicationCount: 0,
            failedApplicationCount: 0,
            previewedItemCount: 0,
            affectedItemCount: 0,
            failedItemCount: 0,
            releasedBytesIsEstimate: false,
            restartRequired: false,
            dryRun: true,
            results: [],
          }
        : null,
      candidates: selectedCandidates,
      selectedCandidates,
      selectedBytes: selectedCandidates.reduce(
        (total, item) => total + item.components.reduce((sum, component) => sum + component.bytes, 0),
        0
      ),
      includesUserData: false,
      preparing: false,
      executing: false,
      cancellingExecution: false,
      confirmationLoading: false,
      executionProgress: null,
    },
    global: {
      plugins: [createI18n({ legacy: false, locale: 'en-US', messages: { 'en-US': en } })],
      stubs: {
        MdDestructiveActionDialog: {
          props: ['summaryValue'],
          template: '<div class="summary-value">{{ summaryValue }}</div><slot />',
        },
        MdIcon: true,
        MdTooltip: true,
        Button: true,
      },
    },
  });
}

describe('uninstall confirmation summary', () => {
  it('shows unknown size instead of 0 B while confirmation data is prepared', () => {
    const wrapper = render([candidate(0)]);
    expect(wrapper.get('.summary-value').text()).toBe(en.applicationUninstall.applicationSizeUnavailable);
    wrapper.unmount();
  });

  it('shows unknown size when preview reports zero bytes for an unknown-size application', () => {
    const wrapper = render([candidate(0)], { previewedBytes: 0, expectedBytes: 0 });
    expect(wrapper.get('.summary-value').text()).toBe(en.applicationUninstall.applicationSizeUnavailable);
    expect(wrapper.get('.summary-value').text()).not.toBe('0 B');
    wrapper.unmount();
  });

  it('shows unknown size when any selected application has an unknown size', () => {
    const wrapper = render([candidate(0), candidate(1024)], { previewedBytes: 1024, expectedBytes: 1024 });
    expect(wrapper.get('.summary-value').text()).toBe(en.applicationUninstall.applicationSizeUnavailable);
    wrapper.unmount();
  });
});
