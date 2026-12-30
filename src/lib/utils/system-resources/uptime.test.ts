import { describe, expect, it } from 'vitest';

import { elapsedUptimeSeconds } from './uptime';

describe('elapsedUptimeSeconds', () => {
  it('advances the backend baseline by locally elapsed time', () => {
    expect(elapsedUptimeSeconds(120, 1_000, 61_500)).toBe(180);
  });

  it('clamps clock skew to the backend baseline', () => {
    expect(elapsedUptimeSeconds(120, 10_000, 5_000)).toBe(120);
  });

  it('returns null for unavailable or invalid baseline values', () => {
    expect(elapsedUptimeSeconds(null, 1_000, 2_000)).toBeNull();
    expect(elapsedUptimeSeconds(undefined, 1_000, 2_000)).toBeNull();
    expect(elapsedUptimeSeconds(-1, 1_000, 2_000)).toBeNull();
    expect(elapsedUptimeSeconds(Number.NaN, 1_000, 2_000)).toBeNull();
  });
});
