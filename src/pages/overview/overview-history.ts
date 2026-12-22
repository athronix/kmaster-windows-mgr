import type { OperationRecord } from '@/lib/models/history/history';
import { displayedReleasedBytes, usesItemCounts } from '@/lib/utils/history/operation-record';
import { calendarDateKey } from '@/lib/utils/presentation/format';

export const OVERVIEW_HISTORY_RANGES = [7, 30, 90] as const;
export type OverviewHistoryRange = (typeof OVERVIEW_HISTORY_RANGES)[number];

const DAY_MS = 24 * 60 * 60 * 1000;

export interface CleanupHistoryBucket {
  dateKey: number;
  timestampMs: number;
  releasedBytes: number;
  cleanupCount: number;
}

export interface CleanupHistorySummary {
  totalReleasedBytes: number;
  cleanupCount: number;
  buckets: CleanupHistoryBucket[];
}

/**
 * Aggregates completed operations within a rolling day window. Capacity
 * changes come from the same verified history values shown on the History page.
 */
export function cleanupHistory(
  records: readonly OperationRecord[],
  options: { nowMs: number; days: number; timeZone: string }
): CleanupHistorySummary {
  if (!Number.isFinite(options.nowMs) || !Number.isFinite(options.days) || options.days <= 0) {
    return { totalReleasedBytes: 0, cleanupCount: 0, buckets: [] };
  }
  const cutoff = options.nowMs - options.days * DAY_MS;
  const buckets = new Map<number, CleanupHistoryBucket>();
  let totalReleasedBytes = 0;
  let cleanupCount = 0;
  for (const record of records) {
    if (record.dryRun) continue;
    if (!Number.isFinite(record.finishedAtMs) || record.finishedAtMs < cutoff || record.finishedAtMs > options.nowMs) {
      continue;
    }
    const releasedBytes = usesItemCounts(record) ? 0 : Math.max(0, displayedReleasedBytes(record));
    totalReleasedBytes += releasedBytes;
    cleanupCount += 1;
    const dateKey = calendarDateKey(record.finishedAtMs, options.timeZone);
    const existing = buckets.get(dateKey);
    if (existing) {
      existing.releasedBytes += releasedBytes;
      existing.cleanupCount += 1;
      existing.timestampMs = Math.max(existing.timestampMs, record.finishedAtMs);
    } else {
      buckets.set(dateKey, {
        dateKey,
        timestampMs: record.finishedAtMs,
        releasedBytes,
        cleanupCount: 1,
      });
    }
  }
  return {
    totalReleasedBytes,
    cleanupCount,
    buckets: [...buckets.values()].sort((left, right) => left.dateKey - right.dateKey),
  };
}
