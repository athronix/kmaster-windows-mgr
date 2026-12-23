import { createPinia, setActivePinia } from 'pinia';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { ApplicationUninstallScanResult } from '@/lib/models/applications/application';
import { ApplicationService } from '@/lib/services/applications/application-service';
import { PreferenceStorageService } from '@/lib/services/settings/preference-storage-service';

import { UNINSTALL_CATALOG_CACHE_TTL_MS, useApplicationStore } from './application-store';

const catalog: ApplicationUninstallScanResult = {
  schemaVersion: 7,
  scannedAtMs: 1234,
  supported: true,
  executionSupported: true,
  catalogActionable: true,
  inventoryComplete: true,
  catalogRevision: 'revision-cache',
  candidates: [],
  readyCount: 0,
  blockedCount: 0,
  hiddenCount: 0,
  relatedDirectoryCount: 0,
  relatedPathScanElapsedMs: 0,
  elapsedMs: 1,
};

beforeEach(() => {
  setActivePinia(createPinia());
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe('application uninstall catalog cache', () => {
  it('restores a fresh persisted catalog within the one-day window', async () => {
    vi.spyOn(Date, 'now').mockReturnValue(10_000);
    const load = vi
      .spyOn(PreferenceStorageService, 'loadApplicationUninstallCatalog')
      .mockResolvedValue({ schemaVersion: 1, cachedAtMs: 10_000 - 1_000, catalog });
    const store = useApplicationStore();

    await expect(store.ensureUninstallCatalog()).resolves.toBe(true);
    expect(store.uninstallCatalog).toEqual(catalog);
    expect(load).toHaveBeenCalledOnce();
  });

  it('ignores an expired persisted catalog and lets the page auto scan', async () => {
    vi.spyOn(Date, 'now').mockReturnValue(UNINSTALL_CATALOG_CACHE_TTL_MS + 10_000);
    vi.spyOn(PreferenceStorageService, 'loadApplicationUninstallCatalog').mockResolvedValue({
      schemaVersion: 1,
      cachedAtMs: 1_000,
      catalog,
    });
    const store = useApplicationStore();

    await expect(store.ensureUninstallCatalog()).resolves.toBe(false);
    expect(store.uninstallCatalog).toBeNull();
  });

  it('persists the scanned catalog with a fresh timestamp', async () => {
    const now = vi.spyOn(Date, 'now').mockReturnValue(20_000);
    vi.spyOn(PreferenceStorageService, 'loadApplicationUninstallCatalog').mockResolvedValue(null);
    const save = vi.spyOn(PreferenceStorageService, 'saveApplicationUninstallCatalog').mockResolvedValue();
    vi.spyOn(ApplicationService, 'scanUninstallCatalog').mockResolvedValue(catalog);
    vi.spyOn(ApplicationService, 'listenUninstallProgress').mockResolvedValue(() => undefined);
    const store = useApplicationStore();

    await store.ensureUninstallCatalog();
    await store.scanUninstallCatalog();

    expect(store.uninstallCatalog).toEqual(catalog);
    expect(store.uninstallCatalogCachedAtMs).toBe(20_000);
    expect(save).toHaveBeenLastCalledWith({ schemaVersion: 1, cachedAtMs: 20_000, catalog });
    expect(store.hasFreshUninstallCatalog()).toBe(true);
    now.mockReturnValue(20_000 + UNINSTALL_CATALOG_CACHE_TTL_MS + 1);
    expect(store.hasFreshUninstallCatalog()).toBe(false);
  });
});
