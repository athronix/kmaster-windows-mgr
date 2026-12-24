import { describe, expect, it } from 'vitest';

import { highMemoryProcessIds, resolveMemoryCleanupScheme } from './memory-cleanup-scheme';
import type { MemoryCleanupRow } from './memory-cleanup-view';

function row(id: string, overrides: Partial<MemoryCleanupRow> = {}): MemoryCleanupRow {
  return {
    id,
    name: id,
    usedBytes: 200 * 1024 * 1024,
    processCount: 1,
    suggestion: 'highBackground',
    selectable: true,
    ...overrides,
  };
}

describe('memory cleanup schemes', () => {
  it('selects the safe smart plan with an empty process selection', () => {
    expect(resolveMemoryCleanupScheme([], ['a', 'b'])).toBe('smart');
  });

  it('recognizes the predefined high-memory process plan', () => {
    expect(resolveMemoryCleanupScheme(['a', 'b'], ['b', 'a'])).toBe('processCleanup');
  });

  it('becomes custom when user edits differ from both predefined sets', () => {
    expect(resolveMemoryCleanupScheme(['a'], ['a', 'b'])).toBe('custom');
    expect(resolveMemoryCleanupScheme(['a', 'b', 'c'], ['a', 'b'])).toBe('custom');
    expect(resolveMemoryCleanupScheme(['c'], [])).toBe('custom');
  });

  it('collects only selectable high-memory background processes', () => {
    const rows = [
      row('edge'),
      row('small', { suggestion: 'background' }),
      row('system', { suggestion: 'system', selectable: false }),
      row('current', { suggestion: 'currentApp', selectable: false }),
    ];
    expect(highMemoryProcessIds(rows)).toEqual(['edge']);
  });
});
