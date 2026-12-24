import { describe, expect, it } from 'vitest';

import type { StartupArtifact, StartupCatalog, StartupOwnerGroup } from '@/lib/models/startup/startup';

import {
  isProtectedStartupArtifact,
  isSmartRecommendedStartupDisable,
  recommendedStartupDisableItemIds,
  updateRelatedRecommendedStartupIds,
} from './startup-smart-recommendation';

function artifact(overrides: Partial<StartupArtifact> = {}): StartupArtifact {
  return {
    itemId: 'item-1',
    sourceId: 'windows.startup_folder.user',
    sourceKind: 'startupFolder',
    scope: 'currentUser',
    triggers: ['userLogon'],
    displayName: 'Example App',
    configurationPath:
      'C:\\Users\\demo\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\Example.lnk',
    target: {
      kind: 'executable',
      path: 'C:\\Users\\demo\\AppData\\Local\\Example\\example.exe',
      executableName: 'example.exe',
      arguments: [],
    },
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

function group(overrides: Partial<StartupOwnerGroup> = {}): StartupOwnerGroup {
  return {
    groupId: 'group-1',
    name: 'Example App',
    publisher: 'Example Corp',
    summary: null,
    summarySource: 'unavailable',
    version: '1.0.0',
    iconPath: null,
    identityConfidence: 'exact',
    itemIds: ['item-1'],
    sourceKinds: ['startupFolder'],
    triggers: ['userLogon'],
    scopes: ['currentUser'],
    configuredState: 'allEnabled',
    controlState: 'allToggleable',
    systemItem: false,
    ...overrides,
  };
}

function catalog(artifacts: StartupArtifact[], groups: StartupOwnerGroup[] = []): StartupCatalog {
  return {
    schemaVersion: 3,
    scanId: 'scan',
    catalogRevision: 'rev',
    scannedAtMs: 1,
    complete: true,
    artifacts,
    groups,
    coverage: [],
    summary: {
      itemCount: artifacts.length,
      groupCount: groups.length,
      enabledCount: artifacts.filter(item => item.configuredState === 'enabled').length,
      disabledCount: artifacts.filter(item => item.configuredState === 'disabled').length,
      unknownStateCount: 0,
      elevationRequiredCount: 0,
      systemItemCount: 0,
    },
    elapsedMs: 1,
  };
}

describe('startup smart recommendation', () => {
  it('disables enabled user startup folder, scheduled task and advanced autorun entries', () => {
    const artifacts = [
      artifact({ itemId: 'folder' }),
      artifact({ itemId: 'task', sourceKind: 'scheduledTask', sourceId: 'windows.scheduled_tasks' }),
      artifact({ itemId: 'autorun', sourceKind: 'advancedAutoRun', sourceId: 'windows.advanced_autoruns' }),
    ];
    expect(artifacts.every(item => isSmartRecommendedStartupDisable(item))).toBe(true);
    expect(recommendedStartupDisableItemIds(catalog(artifacts))).toEqual(['folder', 'task', 'autorun']);
  });

  it('keeps services, registry entries, system items and read-only entries', () => {
    expect(isSmartRecommendedStartupDisable(artifact({ sourceKind: 'service' }))).toBe(false);
    expect(isSmartRecommendedStartupDisable(artifact({ sourceKind: 'registryRun' }))).toBe(false);
    expect(isSmartRecommendedStartupDisable(artifact(), true)).toBe(false);
    expect(isSmartRecommendedStartupDisable(artifact({ scope: 'machine' }))).toBe(false);
    expect(isSmartRecommendedStartupDisable(artifact({ controlCapability: 'systemManaged' }))).toBe(false);
    expect(isSmartRecommendedStartupDisable(artifact({ trust: 'system' }))).toBe(false);
  });

  it('keeps security, input method, driver and Windows directory targets', () => {
    expect(
      isProtectedStartupArtifact(
        artifact({
          displayName: 'Windows Defender',
          publisher: 'Microsoft Corporation',
          target: {
            kind: 'executable',
            path: 'C:\\Program Files\\Windows Defender\\msmpeng.exe',
            executableName: 'msmpeng.exe',
            arguments: [],
          },
        })
      )
    ).toBe(true);
    expect(isProtectedStartupArtifact(artifact({ displayName: 'Sogou Input Method' }))).toBe(true);
    expect(isProtectedStartupArtifact(artifact({ displayName: 'NVIDIA Driver Helper', publisher: 'NVIDIA' }))).toBe(
      true
    );
    expect(
      isProtectedStartupArtifact(
        artifact({
          displayName: 'System Helper',
          target: {
            kind: 'executable',
            path: 'C:\\Windows\\System32\\helper.exe',
            executableName: 'helper.exe',
            arguments: [],
          },
        })
      )
    ).toBe(true);
  });

  it('skips already disabled entries and excludes protected groups', () => {
    const protectedGroup = group({ systemItem: true, itemIds: ['system-task'] });
    const catalogValue = catalog(
      [
        artifact({ itemId: 'system-task', sourceKind: 'scheduledTask' }),
        artifact({ itemId: 'disabled', configuredState: 'disabled' }),
      ],
      [protectedGroup]
    );
    expect(recommendedStartupDisableItemIds(catalogValue)).toEqual([]);
  });

  it('identifies update-related entries among recommended user startups', () => {
    const catalogValue = catalog([
      artifact({ itemId: 'updater', displayName: 'Example Updater', sourceKind: 'scheduledTask' }),
      artifact({ itemId: 'app', displayName: 'Example App' }),
    ]);
    expect(updateRelatedRecommendedStartupIds(catalogValue)).toEqual(['updater']);
  });
});
