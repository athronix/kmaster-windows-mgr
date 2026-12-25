import { invoke } from '@tauri-apps/api/core';

export interface WebPanelStatus {
  enabled: boolean;
  lanEnabled: boolean;
  bindIp: string;
  port: number;
  bindAddress: string | null;
  accessUrl: string | null;
  token: string;
  lastError: string | null;
}

export function readWebPanelStatus(): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_status');
}

export function setWebPanelConfig(bindIp: string, port: number): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_set_config', { bindIp, port });
}

export function setWebPanelEnabled(enabled: boolean, lan = false, port?: number): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_set_enabled', { enabled, lan, port: port ?? null });
}

export function rotateWebPanelToken(): Promise<WebPanelStatus> {
  return invoke<WebPanelStatus>('web_panel_rotate_token');
}
