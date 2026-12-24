import type { StartupArtifact, StartupCatalog, StartupOwnerGroup } from '@/lib/models/startup/startup';
import { recommendedStartupDisableItemIds } from '@/lib/utils/startup/startup-smart-recommendation';

export type StartupDraftState = 'enabled' | 'disabled';
export type StartupPresetScheme = 'current' | 'smart';
export type StartupScheme = StartupPresetScheme | 'custom';
export type StartupDraftStates = Readonly<Record<string, StartupDraftState>>;
export type StartupDraftGroupState = 'enabled' | 'disabled' | 'mixed' | 'unknown';

export interface StartupPendingChange {
  itemId: string;
  displayName: string;
  sourceKind: StartupArtifact['sourceKind'];
  scope: StartupArtifact['scope'];
  currentState: StartupDraftState;
  desiredState: StartupDraftState;
}

export function isManageableStartupArtifact(artifact: StartupArtifact): boolean {
  return (
    (artifact.controlCapability === 'toggleable' || artifact.controlCapability === 'elevationRequired') &&
    (artifact.configuredState === 'enabled' || artifact.configuredState === 'disabled')
  );
}

function currentStates(catalog: StartupCatalog): Record<string, StartupDraftState> {
  const states: Record<string, StartupDraftState> = {};
  for (const artifact of catalog.artifacts) {
    if (!isManageableStartupArtifact(artifact)) continue;
    states[artifact.itemId] = artifact.configuredState as StartupDraftState;
  }
  return states;
}

/** Builds the complete draft switch configuration for a predefined startup cleanup scheme. */
export function startupDraftStatesForPreset(
  catalog: StartupCatalog,
  scheme: StartupPresetScheme
): Record<string, StartupDraftState> {
  const states = currentStates(catalog);
  if (scheme === 'smart') {
    for (const itemId of recommendedStartupDisableItemIds(catalog)) {
      if (itemId in states) states[itemId] = 'disabled';
    }
  }
  return states;
}

export function startupArtifactDraftState(
  artifact: StartupArtifact,
  desiredStates: StartupDraftStates
): StartupDraftState | null {
  if (!isManageableStartupArtifact(artifact)) return null;
  return desiredStates[artifact.itemId] ?? (artifact.configuredState as StartupDraftState);
}

export function startupGroupDraftState(
  group: StartupOwnerGroup,
  artifactsById: ReadonlyMap<string, StartupArtifact>,
  desiredStates: StartupDraftStates
): StartupDraftGroupState {
  const states = group.itemIds
    .map(itemId => artifactsById.get(itemId))
    .filter((artifact): artifact is StartupArtifact => Boolean(artifact))
    .map(artifact => startupArtifactDraftState(artifact, desiredStates))
    .filter((state): state is StartupDraftState => state !== null);
  if (!states.length) return 'unknown';
  if (states.every(state => state === 'enabled')) return 'enabled';
  if (states.every(state => state === 'disabled')) return 'disabled';
  return 'mixed';
}

/** Lists only actual switch differences between the catalog snapshot and the draft configuration. */
export function resolveStartupScheme(
  catalog: StartupCatalog,
  desiredStates: StartupDraftStates,
  preferredPreset: StartupPresetScheme = 'current'
): StartupScheme {
  if (startupPendingChanges(catalog, desiredStates).length === 0) {
    return preferredPreset === 'smart' &&
      JSON.stringify(startupDraftStatesForPreset(catalog, 'current')) ===
        JSON.stringify(startupDraftStatesForPreset(catalog, 'smart'))
      ? 'smart'
      : 'current';
  }
  const comparable = (states: StartupDraftStates) =>
    catalog.artifacts
      .filter(isManageableStartupArtifact)
      .map(artifact => `${artifact.itemId}:${startupArtifactDraftState(artifact, states)}`)
      .join('|');
  const desired = comparable(desiredStates);
  const smart = comparable(startupDraftStatesForPreset(catalog, 'smart'));
  if (desired === smart) return 'smart';
  return 'custom';
}

export function startupPendingChanges(
  catalog: StartupCatalog | null | undefined,
  desiredStates: StartupDraftStates
): StartupPendingChange[] {
  if (!catalog) return [];
  const changes: StartupPendingChange[] = [];
  for (const artifact of catalog.artifacts) {
    const desired = startupArtifactDraftState(artifact, desiredStates);
    const current = artifact.configuredState as StartupDraftState;
    if (!desired || desired === current) continue;
    changes.push({
      itemId: artifact.itemId,
      displayName: artifact.displayName,
      sourceKind: artifact.sourceKind,
      scope: artifact.scope,
      currentState: current,
      desiredState: desired,
    });
  }
  return changes;
}

/**
 * Reconciles the draft after a catalog refresh. Preset schemes re-evaluate against
 * the refreshed catalog; manual selections preserve every unresolved override
 * while adopting current values for newly discovered or removed items.
 */
export function reconcileStartupDraft(
  catalog: StartupCatalog,
  previous: StartupDraftStates,
  scheme: StartupScheme
): Record<string, StartupDraftState> {
  if (scheme !== 'custom') {
    return startupDraftStatesForPreset(catalog, scheme === 'smart' ? 'smart' : 'current');
  }
  const states = currentStates(catalog);
  for (const artifact of catalog.artifacts) {
    if (!isManageableStartupArtifact(artifact)) continue;
    const desired = previous[artifact.itemId];
    if (desired === 'enabled' || desired === 'disabled') states[artifact.itemId] = desired;
  }
  return states;
}
