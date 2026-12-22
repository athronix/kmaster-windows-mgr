import { describe, expect, it } from 'vitest';

import type { OperationRecord } from '@/lib/models/history/history';
import { cleanupHistory } from './overview-history';

function fileRecord(overrides: Partial<OperationRecord> = {}): OperationRecord {
  return {
    schemaVersion: 1,
    operationId: 'operation-1',
    category: 'largeFileCleanup',
    startedAtMs: 1000,
    finishedAtMs: 1000,
    outcome: 'completed',
    dryRun: false,
    selectedItemCount: 1,
    affectedItemCount: 1,
    expectedBytes: 1024,
    releasedBytes: 1024,
    releasedBytesIsEstimate: false,
    failedItemCount: 0,
    details: {
      type: 'largeFileCleanup',
      payload: { items: [], omittedItemCount: 0 },
    },
    ...overrides,
  } as OperationRecord;
}

describe('overview cleanup history', () => {
  it('groups completed records by local day and excludes dry runs', () => {
    const now = Date.UTC(2026, 11, 9, 12, 0);
    const records = [
      fileRecord({ operationId: 'a', finishedAtMs: Date.UTC(2026, 11, 8, 22, 0), releasedBytes: 512 }),
      fileRecord({ operationId: 'b', finishedAtMs: Date.UTC(2026, 11, 8, 23, 0), releasedBytes: 1024 }),
      fileRecord({ operationId: 'dry', finishedAtMs: Date.UTC(2026, 11, 7, 12, 0), dryRun: true }),
      fileRecord({ operationId: 'old', finishedAtMs: Date.UTC(2026, 6, 1, 12, 0), releasedBytes: 4096 }),
    ];
    const summary = cleanupHistory(records, { nowMs: now, days: 30, timeZone: 'Asia/Shanghai' });

    expect(summary.totalReleasedBytes).toBe(1536);
    expect(summary.cleanupCount).toBe(2);
    expect(summary.buckets).toHaveLength(1);
    expect(summary.buckets[0].releasedBytes).toBe(1536);
    expect(summary.buckets[0].cleanupCount).toBe(2);
  });

  it('does not count item-based records as removed bytes', () => {
    const now = Date.UTC(2026, 11, 9, 12, 0);
    const record = fileRecord({
      category: 'systemOptimization',
      finishedAtMs: now - 1000,
      releasedBytes: 2048,
      expectedBytes: 2048,
      details: { type: 'systemOptimization', payload: { planId: 'p', restoration: false, items: [] } },
    });
    const summary = cleanupHistory([record], { nowMs: now, days: 7, timeZone: 'UTC' });

    expect(summary.totalReleasedBytes).toBe(0);
    expect(summary.cleanupCount).toBe(1);
  });

  it('rejects invalid windows without producing buckets', () => {
    expect(cleanupHistory([], { nowMs: Number.NaN, days: 30, timeZone: 'UTC' })).toEqual({
      totalReleasedBytes: 0,
      cleanupCount: 0,
      buckets: [],
    });
  });
});
