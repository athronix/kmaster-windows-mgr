import type { ApplicationMemory } from '@/lib/models/system-resources/system-resources';

export type MemoryCleanupSuggestion = 'currentApp' | 'system' | 'highBackground' | 'background';

export interface MemoryCleanupRow {
  id: string;
  name: string;
  usedBytes: number | null;
  processCount: number;
  suggestion: MemoryCleanupSuggestion;
  selectable: boolean;
}

const SYSTEM_PROCESS_NAMES = new Set([
  'explorer',
  'explorer.exe',
  'dwm',
  'dwm.exe',
  'winlogon.exe',
  'csrss.exe',
  'services.exe',
  'system',
  'registry',
  'smss.exe',
  'lsass.exe',
  'svchost.exe',
  'taskhostw.exe',
  'shellexperiencehost.exe',
  'startmenuexperiencehost.exe',
  'searchhost.exe',
  'textinputhost.exe',
  'ctfmon.exe',
  'runtimebroker.exe',
]);

const HIGH_BACKGROUND_THRESHOLD_BYTES = 100 * 1024 * 1024;

function normalizedName(value: string): string {
  return value.trim().toLocaleLowerCase();
}

function isCurrentApplicationName(value: string): boolean {
  const name = normalizedName(value);
  return name.includes('kmastermgr') || name.includes('kmaster');
}

function isSystemApplicationName(value: string): boolean {
  return SYSTEM_PROCESS_NAMES.has(normalizedName(value));
}

export function classifyMemoryApplication(application: ApplicationMemory): MemoryCleanupRow {
  const currentApp = isCurrentApplicationName(application.name) || isCurrentApplicationName(application.id);
  const systemApp = !currentApp && (!application.canQuit || isSystemApplicationName(application.name));
  let suggestion: MemoryCleanupSuggestion = 'background';
  if (currentApp) suggestion = 'currentApp';
  else if (systemApp) suggestion = 'system';
  else if (application.usedBytes !== null && application.usedBytes >= HIGH_BACKGROUND_THRESHOLD_BYTES) {
    suggestion = 'highBackground';
  }
  return {
    id: application.id,
    name: application.name,
    usedBytes: application.usedBytes,
    processCount: application.processCount,
    suggestion,
    selectable: !currentApp && !systemApp && application.canQuit,
  };
}

export function memoryCleanupRows(applications: readonly ApplicationMemory[]): MemoryCleanupRow[] {
  return applications
    .filter(application => application.name.trim().length > 0)
    .map(classifyMemoryApplication)
    .sort((left, right) => (right.usedBytes ?? 0) - (left.usedBytes ?? 0) || left.name.localeCompare(right.name));
}
