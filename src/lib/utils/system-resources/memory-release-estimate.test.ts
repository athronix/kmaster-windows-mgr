import { describe, expect, it } from 'vitest';

import { estimateMemoryReclaimableBytes } from './memory-release-estimate';

describe('memory release estimate', () => {
  it('returns a conservative share of used memory', () => {
    expect(estimateMemoryReclaimableBytes(1000)).toBe(200);
    expect(estimateMemoryReclaimableBytes(6_442_450_944)).toBe(Math.round(6_442_450_944 * 0.2));
  });

  it('returns zero when usage is unavailable or invalid', () => {
    expect(estimateMemoryReclaimableBytes(null)).toBe(0);
    expect(estimateMemoryReclaimableBytes(Number.NaN)).toBe(0);
    expect(estimateMemoryReclaimableBytes(-1)).toBe(0);
  });
});
