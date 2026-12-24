/**
 * Conservative, deterministic UI estimate for the memory reclaimed by the
 * smart memory-trim pass. The native release action reports the measured
 * reduction after it runs; this value is only used before execution.
 */
const SMART_TRIM_ESTIMATE_RATIO = 0.2;

export function estimateMemoryReclaimableBytes(usedBytes: number | null): number {
  if (usedBytes === null || !Number.isFinite(usedBytes) || usedBytes <= 0) return 0;
  return Math.round(usedBytes * SMART_TRIM_ESTIMATE_RATIO);
}
