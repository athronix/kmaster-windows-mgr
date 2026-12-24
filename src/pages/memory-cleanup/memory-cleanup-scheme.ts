import type { MemoryCleanupRow } from './memory-cleanup-view';

export type MemoryCleanupScheme = 'smart' | 'processCleanup' | 'custom';

export function highMemoryProcessIds(rows: readonly MemoryCleanupRow[]): string[] {
  return rows.filter(row => row.selectable && row.suggestion === 'highBackground').map(row => row.id);
}

export function resolveMemoryCleanupScheme(
  selectedIds: readonly string[],
  highMemoryIds: readonly string[]
): MemoryCleanupScheme {
  if (!selectedIds.length) return 'smart';
  const selected = [...selectedIds].sort();
  const highMemory = [...highMemoryIds].sort();
  if (selected.length === highMemory.length && selected.every((id, index) => id === highMemory[index])) {
    return 'processCleanup';
  }
  return 'custom';
}
