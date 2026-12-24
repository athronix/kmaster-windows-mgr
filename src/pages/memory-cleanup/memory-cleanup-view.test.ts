import { describe, expect, it } from 'vitest';

import type { ApplicationMemory } from '@/lib/models/system-resources/system-resources';

import { memoryCleanupRows } from './memory-cleanup-view';

function application(overrides: Partial<ApplicationMemory> = {}): ApplicationMemory {
  return {
    id: 'app-1',
    name: 'Example Browser',
    processCount: 2,
    iconPath: null,
    isBundle: false,
    canQuit: true,
    canForceQuit: true,
    usedBytes: 256 * 1024 * 1024,
    readableProcessCount: 2,
    ...overrides,
  };
}

describe('memory cleanup view rows', () => {
  it('classifies current app, system process and high-memory background apps', () => {
    const rows = memoryCleanupRows([
      application({ id: 'kmaster', name: 'KmasterMgr', usedBytes: 98 * 1024 * 1024 }),
      application({ id: 'explorer', name: 'explorer', usedBytes: 153 * 1024 * 1024 }),
      application({ id: 'edge', name: 'Microsoft Edge', usedBytes: 856 * 1024 * 1024 }),
      application({ id: 'small', name: 'Small Tool', usedBytes: 8 * 1024 * 1024 }),
    ]);
    expect(rows.map(row => [row.name, row.suggestion, row.selectable])).toEqual([
      ['Microsoft Edge', 'highBackground', true],
      ['explorer', 'system', false],
      ['KmasterMgr', 'currentApp', false],
      ['Small Tool', 'background', true],
    ]);
  });

  it('does not allow quitting apps that cannot be quit', () => {
    const [row] = memoryCleanupRows([application({ canQuit: false })]);
    expect(row?.suggestion).toBe('system');
    expect(row?.selectable).toBe(false);
  });

  it('sorts by memory usage descending and ignores nameless entries', () => {
    const rows = memoryCleanupRows([
      application({ id: 'a', name: 'A', usedBytes: 10 }),
      application({ id: 'b', name: 'B', usedBytes: 20 }),
      application({ id: 'c', name: '   ', usedBytes: 30 }),
    ]);
    expect(rows.map(row => row.id)).toEqual(['b', 'a']);
  });
});
