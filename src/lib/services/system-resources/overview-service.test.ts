import { beforeEach, describe, expect, it, vi } from 'vitest';

import { OverviewService } from '@/lib/services/system-resources/overview-service';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

describe('overview resident service API', () => {
  beforeEach(() => vi.clearAllMocks());

  it.each([
    ['cards', 'overview_get_cards'],
    ['smartBoostRun', 'overview_smart_boost_run'],
    ['smartBoostStatus', 'overview_smart_boost_status'],
    ['smartBoostCancel', 'overview_smart_boost_cancel'],
  ] as const)('binds %s to its registered command', async (method, command) => {
    invoke.mockResolvedValueOnce({ marker: command });
    expect(await OverviewService[method]()).toEqual({ marker: command });
    expect(invoke).toHaveBeenCalledExactlyOnceWith(command);
  });
});
