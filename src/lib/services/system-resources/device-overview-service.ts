import { invoke } from '@tauri-apps/api/core';

import type { DeviceOverviewInfo } from '@/lib/models/system-resources/device-overview';

export class DeviceOverviewService {
  static info(): Promise<DeviceOverviewInfo> {
    return invoke<DeviceOverviewInfo>('system_overview_info');
  }
}
