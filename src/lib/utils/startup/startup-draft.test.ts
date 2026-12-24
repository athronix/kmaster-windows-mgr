import { describe, expect, it } from 'vitest';

import type { StartupArtifact, StartupCatalog, StartupOwnerGroup } from '@/lib/models/startup/startup';

import {
  isManageableStartupArtifact,
  reconcileStartupDraft,
  resolveStartupScheme,
  startupArtifactDraftState,
  startupDraftStatesForPreset,
  startupGroupDraftState,
  startupPendingChanges,
} from './startup-draft';

function artifact(overrides: Partial<StartupArtifact> = {}): StartupArtifact {
  return {
    itemId: 'item-1',
    sourceId: 'windows.startup_folder.user',
    sourceKind: 'startupFolder',
    scope: 'currentUser',
    triggers: ['userLogon'],
    displayName: 'Example App',
    configurationPath: null,
    target: { kind: 'executable', path: null, executableName: 'example.exe', arguments: [] },
    ownerName: 'Example',
    publisher: 'Example Corp',
    summary: null,
    summarySource: 'unavailable',
    version: '1.0.0',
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
    ...overrides,
  };
}

function catalog(artifacts: StartupArtifact[]): StartupCatalog {
  return {
    schemaVersion: 3,
    scanId: 'scan',
    catalogRevision: 'rev',
    scannedAtMs: 1,
    complete: true,
    artifacts,
    groups: [],
    coverage: [],
    summary: {
      itemCount: artifacts.length,
      groupCount: 0,
      enabledCount: artifacts.filter(item => item.configuredState === 'enabled').length,
      disabledCount: artifacts.filter(item => item.configuredState === 'disabled').length,
      unknownStateCount: 0,
      elevationRequiredCount: 0,
      systemItemCount: 0,
    },
    elapsedMs: 1,
  };
}

function group(itemIds: string[], systemItem = false): StartupOwnerGroup {
  return {
    groupId: 'group',
    name: 'Group',
    publisher: null,
    summary: null,
    summarySource: 'unavailable',
    version: null,
    iconPath: null,
    identityConfidence: 'exact',
    itemIds,
    sourceKinds: ['startupFolder'],
    triggers: ['userLogon'],
    scopes: ['currentUser'],
    configuredState: 'allEnabled',
    controlState: 'allToggleable',
    systemItem,
  };
}

describe('startup draft presets and pending changes', () => {
  const snapshot = catalog([
    artifact({ itemId: 'folder', displayName: 'Updater', sourceKind: 'scheduledTask' }),
    artifact({ itemId: 'service', displayName: 'System Service', sourceKind: 'service', scope: 'machine' }),
    artifact({ itemId: 'disabled', displayName: 'Already Off', configuredState: 'disabled' }),
    artifact({
      itemId: 'readonly',
      displayName: 'Protected',
      controlCapability: 'systemManaged',
    }),
  ]);

  it('keeps the current catalog states for the current preset', () => {
    expect(startupDraftStatesForPreset(snapshot, 'current')).toEqual({
      folder: 'enabled',
      service: 'enabled',
      disabled: 'disabled',
    });
  });

  it('disables only smart-recommended user app entries for the smart preset', () => {
    expect(startupDraftStatesForPreset(snapshot, 'smart')).toEqual({
      folder: 'disabled',
      service: 'enabled',
      disabled: 'disabled',
    });
  });

  it('derives pending changes and keeps a stable artifact order', () => {
    const desired = { ...startupDraftStatesForPreset(snapshot, 'current'), disabled: 'enabled' as const };
    expect(startupPendingChanges(snapshot, desired)).toEqual([
      {
        itemId: 'disabled',
        displayName: 'Already Off',
        sourceKind: 'startupFolder',
        scope: 'currentUser',
        currentState: 'disabled',
        desiredState: 'enabled',
      },
    ]);
  });

  it('derives group switch state from the draft configuration', () => {
    const artifacts = new Map(snapshot.artifacts.map(item => [item.itemId, item]));
    const owner = group(['folder', 'service']);
    expect(startupGroupDraftState(owner, artifacts, { folder: 'disabled', service: 'enabled' })).toBe('mixed');
    expect(startupGroupDraftState(owner, artifacts, { folder: 'disabled', service: 'disabled' })).toBe('disabled');
    expect(startupGroupDraftState(group(['readonly']), artifacts, {})).toBe('unknown');
  });

  it('derives the selected scheme from the draft configuration set', () => {
    const current = startupDraftStatesForPreset(snapshot, 'current');
    const smart = startupDraftStatesForPreset(snapshot, 'smart');
    expect(resolveStartupScheme(snapshot, current)).toBe('current');
    expect(resolveStartupScheme(snapshot, smart)).toBe('smart');
    expect(resolveStartupScheme(snapshot, { ...smart, service: 'disabled' })).toBe('custom');
    expect(resolveStartupScheme(snapshot, { ...smart, service: 'disabled' }, 'smart')).toBe('custom');
  });

  it('reconciles repeated catalog refreshes without dropping unresolved custom overrides', () => {
    const first = reconcileStartupDraft(snapshot, {}, 'custom');
    const second = reconcileStartupDraft(snapshot, { ...first, folder: 'disabled' }, 'custom');
    expect(second).toEqual({ ...first, folder: 'disabled' });
    expect(reconcileStartupDraft(snapshot, { ...first, folder: 'disabled' }, 'smart').folder).toBe('disabled');
    expect(reconcileStartupDraft(snapshot, { ...first, service: 'disabled' }, 'current').service).toBe('enabled');
  });

  it('recognizes only manageable artifacts and falls back to catalog state without a draft entry', () => {
    expect(isManageableStartupArtifact(snapshot.artifacts[0]!)).toBe(true);
    expect(isManageableStartupArtifact(snapshot.artifacts[3]!)).toBe(false);
    expect(startupArtifactDraftState(snapshot.artifacts[0]!, {})).toBe('enabled');
    expect(startupArtifactDraftState(snapshot.artifacts[3]!, {})).toBeNull();
  });
});
