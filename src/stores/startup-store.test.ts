import { createPinia, setActivePinia } from 'pinia';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { StartupCatalog, StartupChangePlan, StartupChangeResult } from '@/lib/models/startup/startup';
import { StartupService } from '@/lib/services/startup/startup-service';

import { useAppStore } from './app-store';
import { useStartupStore } from './startup-store';

const catalog: StartupCatalog = {
  schemaVersion: 1,
  scanId: 'scan-1',
  catalogRevision: 'revision-1',
  scannedAtMs: 1,
  complete: true,
  artifacts: [],
  groups: [],
  coverage: [],
  summary: {
    itemCount: 0,
    groupCount: 0,
    enabledCount: 0,
    disabledCount: 0,
    unknownStateCount: 0,
    elevationRequiredCount: 0,
    systemItemCount: 0,
  },
  elapsedMs: 1,
};
const plan: StartupChangePlan = {
  schemaVersion: 1,
  planId: 'startup-plan-1234567890abcdef12345678',
  scanId: catalog.scanId,
  catalogRevision: catalog.catalogRevision,
  createdAtMs: 1,
  expiresAtMs: 2,
  desiredState: 'disabled',
  items: [],
  skippedItems: [],
  requiresConfirmation: false,
};
const authorizationPrompt = 'KMaster needs administrator permission to change startup settings';

function draftCatalog(): StartupCatalog {
  const item = (
    itemId: string,
    configuredState: 'enabled' | 'disabled',
    overrides: Partial<StartupCatalog['artifacts'][number]> = {}
  ): StartupCatalog['artifacts'][number] => ({
    itemId,
    sourceId: 'windows.startup_folder.user',
    sourceKind: 'startupFolder' as const,
    scope: 'currentUser' as const,
    triggers: ['userLogon'],
    displayName: itemId,
    configurationPath: null,
    target: { kind: 'executable' as const, path: null, executableName: null, arguments: [] },
    ownerName: 'Example',
    publisher: null,
    summary: null,
    summarySource: 'unavailable' as const,
    version: null,
    iconPath: null,
    identityConfidence: 'exact' as const,
    configuredState,
    runtimeState: 'stopped' as const,
    controlCapability: 'toggleable' as const,
    trust: 'verified' as const,
    modifiedAtMs: null,
    diagnostics: [],
    removalSupported: false,
    removableOrphan: false,
    ...overrides,
  });
  return {
    ...catalog,
    artifacts: [
      item('folder', 'enabled'),
      item('service', 'enabled', { sourceKind: 'service', sourceId: 'windows.services' }),
      item('disabled', 'disabled'),
    ],
  };
}

describe('startup store', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.restoreAllMocks();
  });

  it('maintains startup draft presets and reveals a custom scheme only when switches differ', () => {
    const store = useStartupStore();
    store.catalog = draftCatalog();
    store.resetDraft();

    expect(store.pendingChanges).toEqual([]);
    expect(store.scheme).toBe('current');

    store.applyScheme('smart');
    expect(store.scheme).toBe('smart');
    expect(store.pendingChanges).toEqual([
      {
        itemId: 'folder',
        displayName: 'folder',
        sourceKind: 'startupFolder',
        scope: 'currentUser',
        currentState: 'enabled',
        desiredState: 'disabled',
      },
    ]);

    store.setArtifactDesiredState('service', 'disabled');
    expect(store.scheme).toBe('custom');
    expect(store.pendingChangeCount).toBe(2);

    store.setArtifactDesiredState('service', 'enabled');
    expect(store.scheme).toBe('smart');

    store.applyScheme('current');
    expect(store.pendingChanges).toEqual([]);
    expect(store.scheme).toBe('current');
  });

  it('reconciles custom draft overrides after catalog execution updates and clears completed changes', async () => {
    const store = useStartupStore();
    const initial = draftCatalog();
    store.catalog = initial;
    store.resetDraft();
    store.setArtifactDesiredState('folder', 'disabled');
    expect(store.scheme).toBe('smart');
    store.setArtifactDesiredState('service', 'disabled');
    expect(store.scheme).toBe('custom');
    expect(store.pendingChanges.map(change => change.itemId)).toEqual(['folder', 'service']);

    const updated = structuredClone(initial);
    updated.artifacts[0]!.configuredState = 'disabled';
    updated.artifacts[1]!.configuredState = 'disabled';
    updated.scanId = 'scan-2';
    vi.spyOn(StartupService, 'executeChange').mockResolvedValue({
      planId: plan.planId,
      changedCount: 2,
      failedCount: 0,
      items: [
        { itemId: 'folder', status: 'changed', configuredState: 'disabled', verified: true, failureReason: null },
        { itemId: 'service', status: 'changed', configuredState: 'disabled', verified: true, failureReason: null },
      ],
      catalog: updated,
    });
    store.pendingPlan = { ...plan, scanId: updated.scanId };

    await store.executeChange(authorizationPrompt);

    expect(store.pendingChanges).toEqual([]);
    expect(store.scheme).toBe('current');
  });

  it('updates every group member and returns to the current preset when switches match again', () => {
    const store = useStartupStore();
    store.catalog = draftCatalog();
    store.resetDraft();
    store.setArtifactsDesiredState(['folder', 'service'], 'disabled');
    expect(store.pendingChangeCount).toBe(2);
    expect(store.scheme).toBe('custom');
    store.setArtifactsDesiredState(['folder', 'service'], 'enabled');
    expect(store.pendingChangeCount).toBe(0);
    expect(store.scheme).toBe('current');
  });

  it('keeps the last successful catalog when a refresh fails', async () => {
    vi.spyOn(StartupService, 'scanCatalog').mockResolvedValueOnce(catalog).mockRejectedValueOnce(new Error('failed'));
    const store = useStartupStore();

    await store.scan();
    await store.scan();

    expect(store.catalog).toEqual(catalog);
    expect(store.scanning).toBe(false);
  });

  it('does not report a typed cancellation as an application error', async () => {
    vi.spyOn(StartupService, 'scanCatalog').mockRejectedValue({
      code: 'operationCancelled',
      details: {},
      message: 'cancelled',
      retryable: true,
    });
    const appStore = useAppStore();
    const reportError = vi.spyOn(appStore, 'reportError');

    await useStartupStore().scan();

    expect(reportError).not.toHaveBeenCalled();
  });

  it('prepares changes from the active server-owned scan session', async () => {
    const prepare = vi.spyOn(StartupService, 'prepareChange').mockResolvedValue(plan);
    const store = useStartupStore();
    store.catalog = catalog;

    await store.prepareChange(['a'.repeat(64)], 'disabled');

    expect(prepare).toHaveBeenCalledWith({
      scanId: catalog.scanId,
      itemIds: ['a'.repeat(64)],
      desiredState: 'disabled',
    });
    expect(store.pendingPlan).toEqual(plan);
    expect(store.preparingChange).toBe(false);
  });

  it('refreshes the native catalog session and retries once when it expired', async () => {
    const refreshed = { ...catalog, scanId: 'scan-2', catalogRevision: 'revision-2' };
    const refreshedPlan = { ...plan, scanId: refreshed.scanId };
    const prepare = vi
      .spyOn(StartupService, 'prepareChange')
      .mockRejectedValueOnce({
        code: 'invalidInput',
        details: { operation: 'prepare_startup_change' },
        message: 'expired',
        retryable: false,
      })
      .mockResolvedValueOnce(refreshedPlan);
    const scan = vi.spyOn(StartupService, 'scanCatalog').mockResolvedValue(refreshed);
    const store = useStartupStore();
    store.catalog = catalog;

    await store.prepareChange(['a'.repeat(64)], 'disabled');

    expect(scan).toHaveBeenCalledOnce();
    expect(prepare).toHaveBeenLastCalledWith({
      scanId: refreshed.scanId,
      itemIds: ['a'.repeat(64)],
      desiredState: 'disabled',
    });
    expect(store.catalog).toEqual(refreshed);
    expect(store.pendingPlan).toEqual(refreshedPlan);
    expect(store.preparingChange).toBe(false);
  });

  it('publishes the verified catalog returned by change execution', async () => {
    const refreshed = { ...catalog, scanId: 'scan-2', catalogRevision: 'revision-2' };
    const result: StartupChangeResult = {
      planId: plan.planId,
      changedCount: 1,
      failedCount: 0,
      items: [],
      catalog: refreshed,
    };
    const execute = vi.spyOn(StartupService, 'executeChange').mockResolvedValue(result);
    const store = useStartupStore();
    store.catalog = catalog;
    store.pendingPlan = plan;

    await store.executeChange(authorizationPrompt);

    expect(execute).toHaveBeenCalledWith(plan.planId, authorizationPrompt);
    expect(store.catalog).toEqual(refreshed);
    expect(store.lastChangeResult).toEqual(result);
    expect(store.pendingPlan).toBeNull();
    expect(store.executingChange).toBe(false);
  });

  it('retains the previous catalog when post-change readback is unavailable', async () => {
    const result: StartupChangeResult = {
      planId: plan.planId,
      changedCount: 1,
      failedCount: 0,
      items: [],
      catalog: null,
    };
    vi.spyOn(StartupService, 'executeChange').mockResolvedValue(result);
    const store = useStartupStore();
    store.catalog = catalog;
    store.pendingPlan = plan;

    await store.executeChange(authorizationPrompt);

    expect(store.catalog).toEqual(catalog);
    expect(store.lastChangeResult).toEqual(result);
    expect(store.pendingPlan).toBeNull();
  });

  it('does not retain a consumed plan after an execution error', async () => {
    vi.spyOn(StartupService, 'executeChange').mockRejectedValue(new Error('failed'));
    const store = useStartupStore();
    store.catalog = catalog;
    store.pendingPlan = plan;

    await store.executeChange(authorizationPrompt);

    expect(store.pendingPlan).toBeNull();
    expect(store.lastChangeResult).toBeNull();
    expect(store.executingChange).toBe(false);
  });

  it('requests cancellation for an active startup change', async () => {
    const cancel = vi.spyOn(StartupService, 'cancelChange').mockResolvedValue();
    const store = useStartupStore();
    store.executingChange = true;

    await store.cancelChange();

    expect(cancel).toHaveBeenCalledOnce();
    expect(store.cancellingChange).toBe(true);
  });
});
