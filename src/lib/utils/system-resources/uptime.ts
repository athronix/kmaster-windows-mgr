/**
 * Reconstructs the live system uptime from a backend snapshot taken at
 * `capturedAtMs`. The overview cards load once; advancing the baseline locally
 * keeps the displayed uptime current without repeatedly querying native cards.
 */
export function elapsedUptimeSeconds(
  baseSeconds: number | null | undefined,
  capturedAtMs: number,
  nowMs: number
): number | null {
  if (baseSeconds === null || baseSeconds === undefined || !Number.isFinite(baseSeconds) || baseSeconds < 0) {
    return null;
  }
  const elapsedMs = Number.isFinite(capturedAtMs) && Number.isFinite(nowMs) ? Math.max(0, nowMs - capturedAtMs) : 0;
  return Math.floor(baseSeconds + elapsedMs / 1000);
}
