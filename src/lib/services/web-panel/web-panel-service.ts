import { invoke } from '@tauri-apps/api/core';

import type { ApiServerTokenMode } from '@/lib/utils/settings/api-server-config';

export interface WebPanelStatus {
  enabled: boolean;
  lanEnabled: boolean;
  bindIp: string;
  defaultBindIp: string;
  port: number;
  bindAddress: string | null;
  accessUrl: string | null;
  token: string;
  tokenMode: ApiServerTokenMode;
  customToken: string;
  lastError: string | null;
}

export function readWebPanelStatus(): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_status');
}

export function setWebPanelConfig(bindIp: string, port: number): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_set_config', { bindIp, port });
}

export function setWebPanelTokenConfig(mode: ApiServerTokenMode, customToken?: string): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_set_token_config', {
    mode,
    customToken: customToken ?? null,
  });
}

export function setWebPanelEnabled(enabled: boolean, lan = false, port?: number): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_set_enabled', { enabled, lan, port: port ?? null });
}

export function rotateWebPanelToken(): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_rotate_token');
}
