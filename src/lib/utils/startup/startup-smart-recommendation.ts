import type { StartupArtifact, StartupCatalog, StartupSourceKind } from '@/lib/models/startup/startup';

/**
 * Source kinds the smart recommendation may disable. Services, registry
 * entries, packaged startup tasks and other system-owned sources stay intact.
 */
const DISABLEABLE_SOURCE_KINDS: ReadonlySet<StartupSourceKind> = new Set([
  'startupFolder',
  'scheduledTask',
  'advancedAutoRun',
]);

const SYSTEM_SCOPES = new Set<StartupArtifact['scope']>(['allUsers', 'machine', 'system']);

/**
 * Protected application families: security/antivirus, input methods, drivers
 * and system components. Keywords cover common executable and publisher names
 * in English plus Unicode escapes for frequent Chinese product names.
 */
const PROTECTED_KEYWORDS = [
  'defender',
  'msmpeng',
  'security',
  'antivirus',
  'firewall',
  'input method',
  'inputmethod',
  'ime',
  'pinyin',
  'sogou',
  'ctfmon',
  'chime',
  'driver',
  'nvidia',
  'realtek',
  'synaptics',
  'logitech',
  'huorong',
  'kingsoft',
  // Frequent Chinese product-name keywords represented with Unicode escapes.
  '\u6740\u6bd2',
  '\u5b89\u5168',
  '\u8f93\u5165\u6cd5',
  '\u9a71\u52a8',
  '\u706b\u7ed2',
  '\u641c\u72d7',
  '\u5fae\u8f6f',
  '\u91d1\u5c71',
];

const UPDATE_KEYWORDS = ['update', 'updater', 'upgrade'];
const SYSTEM_PATH_MARKERS = ['\\windows\\', '\\system32\\', '\\syswow64\\', '/windows/', '/system32/'];

function artifactText(artifact: StartupArtifact): string {
  return [
    artifact.displayName,
    artifact.ownerName ?? '',
    artifact.publisher ?? '',
    artifact.summary ?? '',
    artifact.target.executableName ?? '',
    artifact.target.path ?? '',
    artifact.configurationPath ?? '',
  ]
    .join(' ')
    .toLocaleLowerCase();
}

function targetIsUnderWindows(path: string | null): boolean {
  if (!path) return false;
  const normalized = path.replaceAll('\\', '/').toLocaleLowerCase();
  return (
    normalized.startsWith('c:/windows/') ||
    SYSTEM_PATH_MARKERS.some(marker => normalized.includes(marker.replaceAll('\\', '/')))
  );
}

function containsAny(text: string, keywords: readonly string[]): boolean {
  return keywords.some(keyword => text.includes(keyword));
}

export function isUpdateRelatedStartup(artifact: StartupArtifact): boolean {
  return containsAny(artifactText(artifact), UPDATE_KEYWORDS);
}

export function isProtectedStartupArtifact(artifact: StartupArtifact, groupSystemItem = false): boolean {
  if (groupSystemItem || artifact.trust === 'system' || SYSTEM_SCOPES.has(artifact.scope)) return true;
  if (targetIsUnderWindows(artifact.target.path)) return true;
  return containsAny(artifactText(artifact), PROTECTED_KEYWORDS);
}

/**
 * Smart recommendation: only disable enabled, manageable startup items that
 * belong to ordinary user applications in startup folders, scheduled tasks or
 * advanced autorun locations (including their update-related entries). System
 * items, services, registry entries, security software, input methods and
 * drivers are always preserved.
 */
export function isSmartRecommendedStartupDisable(artifact: StartupArtifact, groupSystemItem = false): boolean {
  if (artifact.configuredState !== 'enabled') return false;
  if (artifact.controlCapability !== 'toggleable' && artifact.controlCapability !== 'elevationRequired') {
    return false;
  }
  if (!DISABLEABLE_SOURCE_KINDS.has(artifact.sourceKind)) return false;
  return !isProtectedStartupArtifact(artifact, groupSystemItem);
}

export function recommendedStartupDisableItemIds(catalog: StartupCatalog | null | undefined): string[] {
  if (!catalog) return [];
  const systemGroups = new Set<string>();
  for (const group of catalog.groups) {
    if (group.systemItem) {
      for (const itemId of group.itemIds) systemGroups.add(itemId);
    }
  }
  return catalog.artifacts
    .filter(artifact => isSmartRecommendedStartupDisable(artifact, systemGroups.has(artifact.itemId)))
    .map(artifact => artifact.itemId);
}

export function updateRelatedRecommendedStartupIds(catalog: StartupCatalog | null | undefined): string[] {
  if (!catalog) return [];
  return recommendedStartupDisableItemIds(catalog).filter(itemId => {
    const artifact = catalog.artifacts.find(candidate => candidate.itemId === itemId);
    return artifact ? isUpdateRelatedStartup(artifact) : false;
  });
}
