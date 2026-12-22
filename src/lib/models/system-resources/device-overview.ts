export interface DeviceOverviewInfo {
  hostName: string | null;
  operatingSystem: string;
  version: string | null;
  architecture: string;
  uptimeSeconds: number;
}
