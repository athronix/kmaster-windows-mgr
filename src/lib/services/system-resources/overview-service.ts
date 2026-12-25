import { invoke } from '@tauri-apps/api/core';

import type { OverviewCardsSnapshot, OverviewSmartBoostSnapshot } from '@/lib/models/system-resources/overview-cards';

/** Resident service API for the "My Computer" cards and one-click smart boost. */
export class OverviewService {
  static cards(): Promise<OverviewCardsSnapshot> {
    return invoke<OverviewCardsSnapshot>('overview_get_cards');
  }

  static smartBoostRun(): Promise<OverviewSmartBoostSnapshot> {
    return invoke<OverviewSmartBoostSnapshot>('overview_smart_boost_run');
  }

  static smartBoostStatus(): Promise<OverviewSmartBoostSnapshot> {
    return invoke<OverviewSmartBoostSnapshot>('overview_smart_boost_status');
  }

  static smartBoostCancel(): Promise<OverviewSmartBoostSnapshot> {
    return invoke<OverviewSmartBoostSnapshot>('overview_smart_boost_cancel');
  }
}
