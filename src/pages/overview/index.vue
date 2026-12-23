<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';

import MdCopyButton from '@/components/custom/md-copy-button.vue';
import MdPageShell from '@/components/custom/md-page-shell.vue';
import MdTooltip from '@/components/custom/md-tooltip.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { DeviceOverviewInfo } from '@/lib/models/system-resources/device-overview';
import { ICON_NAMES, type IconName } from '@/lib/models/presentation/ui';
import { PAGE_IDS, type PageId } from '@/lib/models/shell/application-shell';
import type { VolumeInfo } from '@/lib/models/storage/volume';
import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import { DeviceOverviewService } from '@/lib/services/system-resources/device-overview-service';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { FormatService } from '@/lib/services/presentation/format-service';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { cachedMetricValue } from '@/lib/utils/system-resources/metric-reading';
import { cpuIdentityLabel } from '@/lib/utils/system-resources/cpu-identity-label';
import { useAppStore } from '@/stores/app-store';
import { useCleanupStore } from '@/stores/cleanup-store';
import { useHistoryStore } from '@/stores/history-store';
import { useTrayPanelStore } from '@/stores/tray-panel-store';
import { cleanupHistory, OVERVIEW_HISTORY_RANGES, type OverviewHistoryRange } from './overview-history';

const props = defineProps<{
  disk: VolumeInfo | null;
  disks: VolumeInfo[];
}>();

const emit = defineEmits<{
  navigate: [page: PageId];
  scanCleanup: [];
}>();

const { t, locale } = useI18n({ useScope: 'global' });
const appStore = useAppStore();
const cleanupStore = useCleanupStore();
const historyStore = useHistoryStore();
const trayStore = useTrayPanelStore();

const deviceInfo = ref<DeviceOverviewInfo | null>(null);
const deviceInfoLoading = ref(false);
const selectedMountPoint = ref(props.disk?.mountPoint ?? '');
const selectedDays = ref<OverviewHistoryRange>(30);
const activeRecordsTab = ref<'cleanup' | 'disk'>('cleanup');
let stopReading: (() => void) | null = null;
let connecting = false;
let disposed = false;

const reading = computed(() => trayStore.reading);
const cleanupBusy = computed(() => cleanupStore.loading || cleanupStore.closingApplications);
const recommendedBytes = computed(() => (cleanupStore.scan ? cleanupStore.selectedBytes : null));
const cleanupScanTime = computed(() =>
  cleanupStore.scan ? FormatService.dateTime(cleanupStore.scan.scannedAtMs, locale.value) : ''
);
const cleanupDiskName = computed(() => cleanupStore.scan?.disk.name ?? '');

const selectedDisk = computed<VolumeInfo | null>(() => {
  const disks = props.disks;
  const selected = disks.find(disk => disk.mountPoint === selectedMountPoint.value);
  if (selected) return selected;
  if (props.disk) return props.disk;
  return disks[0] ?? null;
});

watch(
  () => [props.disk?.mountPoint, props.disks.map(disk => disk.mountPoint).join('|')],
  () => {
    if (!selectedDisk.value) return;
    if (selectedMountPoint.value !== selectedDisk.value.mountPoint) {
      selectedMountPoint.value = selectedDisk.value.mountPoint;
    }
  },
  { immediate: true }
);

const selectedDiskModel = computed({
  get: () => selectedDisk.value?.mountPoint ?? '',
  set: (value: string) => {
    selectedMountPoint.value = value;
  },
});

const diskUsedPercent = computed(() => {
  const disk = selectedDisk.value;
  if (!disk || disk.totalBytes <= 0) return 0;
  return Math.min(100, Math.max(0, (disk.usedBytes / disk.totalBytes) * 100));
});

const cpuPercent = computed(() => {
  const readingValue = cachedMetricValue(reading.value.cpu, reading.value.observedAtMs);
  return readingValue?.usedPercent ?? null;
});
const memoryPercent = computed(() => {
  const memory = cachedMetricValue(reading.value.memory, reading.value.observedAtMs)?.memory;
  return memory?.usedPercent ?? null;
});
const gpuPercent = computed(() => {
  const gpu = cachedMetricValue(reading.value.gpu, reading.value.observedAtMs);
  return gpu?.usedPercent ?? null;
});
const cpuTemperature = computed(() => {
  const value = cachedMetricValue(reading.value.cpuTemperature, reading.value.observedAtMs);
  return value?.celsius ?? null;
});

interface StatusMetric {
  key: 'cpu' | 'memory' | 'gpu' | 'temperature';
  icon: IconName;
  label: string;
  percent: number | null;
  value: string;
}

const statusMetrics = computed<StatusMetric[]>(() => [
  {
    key: 'cpu',
    icon: ICON_NAMES.cpu,
    label: t('systemStatus.cpu'),
    percent: cpuPercent.value,
    value: percentText(cpuPercent.value),
  },
  {
    key: 'memory',
    icon: ICON_NAMES.memory,
    label: t('systemStatus.memory'),
    percent: memoryPercent.value,
    value: percentText(memoryPercent.value),
  },
  {
    key: 'gpu',
    icon: ICON_NAMES.windowsApplication,
    label: t('systemStatus.gpu'),
    percent: gpuPercent.value,
    value: percentText(gpuPercent.value),
  },
  {
    key: 'temperature',
    icon: ICON_NAMES.thermometer,
    label: t('overview.cpuTemperature'),
    percent: cpuTemperature.value === null ? null : Math.min(100, Math.max(0, cpuTemperature.value)),
    value: cpuTemperature.value === null ? '—' : `${Math.round(cpuTemperature.value)}°C`,
  },
]);

const networkValues = computed(() => {
  const value = cachedMetricValue(reading.value.network, reading.value.observedAtMs);
  return {
    label: value?.interface.name ?? t('systemStatus.network'),
    upload: formatRate(value?.transmittedBytesPerSecond ?? null),
    download: formatRate(value?.receivedBytesPerSecond ?? null),
  };
});

const diskValues = computed(() => {
  const value = cachedMetricValue(reading.value.diskIo, reading.value.observedAtMs);
  return {
    read: formatRate(value?.readBytesPerSecond ?? null),
    write: formatRate(value?.writtenBytesPerSecond ?? null),
  };
});

const deviceCpu = computed(() => cpuIdentityLabel(reading.value.cpuIdentity) || '—');
const deviceMemory = computed(() => {
  const memory = cachedMetricValue(reading.value.memory, reading.value.observedAtMs)?.memory;
  return memory ? ByteSizeService.memory(memory.totalBytes) : '—';
});
const deviceGpu = computed(
  () =>
    cachedMetricValue(reading.value.gpu, reading.value.observedAtMs)?.adapterName ??
    reading.value.gpuAdapters[0]?.name ??
    '—'
);
const deviceSystem = computed(() => {
  const info = deviceInfo.value;
  if (!info) return '—';
  return [info.operatingSystem, info.version, info.architecture].filter(Boolean).join(' · ') || '—';
});
const deviceUptime = computed(() => formatUptime(deviceInfo.value?.uptimeSeconds ?? null));
const deviceName = computed(() => deviceInfo.value?.hostName?.trim() || '—');

const deviceInfoText = computed(() =>
  [
    `${t('overview.deviceName')}: ${deviceName.value}`,
    `${t('systemStatus.cpu')}: ${deviceCpu.value}`,
    `${t('systemStatus.memory')}: ${deviceMemory.value}`,
    `${t('systemStatus.gpu')}: ${deviceGpu.value}`,
    `${t('overview.system')}: ${deviceSystem.value}`,
    `${t('overview.uptime')}: ${deviceUptime.value}`,
  ].join('\n')
);

const historySummary = computed(() =>
  cleanupHistory(historyStore.records, {
    nowMs: Date.now(),
    days: selectedDays.value,
    timeZone: FormatService.timeZone(locale.value),
  })
);
const historyMaxBytes = computed(() =>
  Math.max(0, ...historySummary.value.buckets.map(bucket => bucket.releasedBytes))
);
const historyBars = computed(() =>
  historySummary.value.buckets.map(bucket => ({
    ...bucket,
    heightPercent: historyMaxBytes.value > 0 ? Math.max(4, (bucket.releasedBytes / historyMaxBytes.value) * 100) : 4,
  }))
);
const historyDateLabels = computed(() => {
  const buckets = historySummary.value.buckets;
  if (!buckets.length) return [];
  if (buckets.length === 1) return [FormatService.monthDay(buckets[0].timestampMs, locale.value)];
  if (buckets.length === 2) {
    return buckets.map(bucket => FormatService.monthDay(bucket.timestampMs, locale.value));
  }
  return [
    FormatService.monthDay(buckets[0].timestampMs, locale.value),
    FormatService.monthDay(buckets[Math.floor((buckets.length - 1) / 2)].timestampMs, locale.value),
    FormatService.monthDay(buckets[buckets.length - 1].timestampMs, locale.value),
  ];
});

const historyYAxis = computed(() => {
  const max = historyMaxBytes.value;
  if (max <= 0) return ['0 B', '0 B', '0 B'];
  return [ByteSizeService.bytes(max), ByteSizeService.bytes(max / 2), '0 B'];
});

function percentText(value: number | null): string {
  return value === null ? '—' : `${Math.round(value)}%`;
}

function formatRate(bytesPerSecond: number | null): string {
  return bytesPerSecond === null ? '—' : `${ByteSizeService.bytes(bytesPerSecond)}/s`;
}

function formatUptime(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return '—';
  const totalMinutes = Math.floor(seconds / 60);
  const days = Math.floor(totalMinutes / (60 * 24));
  const hours = Math.floor((totalMinutes / 60) % 24);
  const minutes = totalMinutes % 60;
  return t('overview.uptimeFormat', { days, hours, minutes });
}

function rangeLabel(days: OverviewHistoryRange): string {
  if (days === 7) return t('overview.days7');
  if (days === 30) return t('overview.days30');
  return t('overview.days90');
}

function openPage(page: PageId) {
  emit('navigate', page);
}

function requestCleanupScan() {
  if (cleanupBusy.value) return;
  emit('scanCleanup');
}

async function openSystemStatus() {
  try {
    await ResidentService.openPanel();
  } catch (error) {
    appStore.reportError(error);
  }
}

async function loadDeviceInfo() {
  if (deviceInfoLoading.value) return;
  deviceInfoLoading.value = true;
  try {
    deviceInfo.value = await DeviceOverviewService.info();
  } catch (error) {
    LoggerService.warn(LOG_DOMAINS.applicationShell, LOG_EVENTS.operationFailed, {
      operation: 'system_overview_info',
      error,
    });
  } finally {
    deviceInfoLoading.value = false;
  }
}

async function connectReading() {
  if (disposed || stopReading || connecting) return;
  connecting = true;
  try {
    const stop = await ResidentService.onReading(value => {
      if (!disposed) trayStore.accept(value);
    });
    if (disposed) stop();
    else stopReading = stop;
  } catch (error) {
    LoggerService.warn(LOG_DOMAINS.applicationShell, LOG_EVENTS.operationFailed, {
      operation: 'overview_monitor_subscribe',
      error,
    });
  } finally {
    connecting = false;
  }
}

function disconnectReading() {
  stopReading?.();
  stopReading = null;
}

onMounted(() => {
  void connectReading();
  void loadDeviceInfo();
});

onActivated(() => {
  void connectReading();
  void trayStore.load();
});

onDeactivated(disconnectReading);

onBeforeUnmount(() => {
  disposed = true;
  disconnectReading();
});
</script>

<template>
  <MdPageShell content-width="wide" :title="t('navigation.overview')">
    <div class="overview-page">
      <section class="overview-card overview-status" :aria-label="t('overview.deviceStatus')">
        <header class="card-heading">
          <h2>{{ t('overview.deviceStatus') }}</h2>
          <MdTooltip :text="t('systemStatus.details')">
            <button type="button" class="icon-button" :aria-label="t('systemStatus.details')" @click="openSystemStatus">
              <MdIcon :name="ICON_NAMES.external" :size="16" />
            </button>
          </MdTooltip>
        </header>

        <div class="status-metrics">
          <div v-for="metric in statusMetrics" :key="metric.key" class="status-metric">
            <span class="status-metric-label">
              <MdIcon :name="metric.icon" :size="14" />
              {{ metric.label }}
            </span>
            <strong class="status-metric-value">{{ metric.value }}</strong>
            <span class="status-track" aria-hidden="true">
              <i :style="{ width: `${metric.percent ?? 0}%` }" />
            </span>
          </div>
        </div>

        <div class="activity-list">
          <div class="activity-row">
            <span class="activity-label">
              <MdIcon :name="ICON_NAMES.network" :size="15" />
              {{ networkValues.label }}
            </span>
            <span class="activity-values">
              <span>
                <small>{{ t('systemStatus.upload') }}</small>
                <strong>{{ networkValues.upload }}</strong>
              </span>
              <span>
                <small>{{ t('systemStatus.download') }}</small>
                <strong>{{ networkValues.download }}</strong>
              </span>
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-label">
              <MdIcon :name="ICON_NAMES.hardDrive" :size="15" />
              {{ t('systemStatus.disk') }}
            </span>
            <span class="activity-values">
              <span>
                <small>{{ t('systemStatus.read') }}</small>
                <strong>{{ diskValues.read }}</strong>
              </span>
              <span>
                <small>{{ t('systemStatus.write') }}</small>
                <strong>{{ diskValues.write }}</strong>
              </span>
            </span>
          </div>
        </div>
      </section>

      <section class="overview-card overview-info" :aria-label="t('overview.deviceInfo')">
        <header class="card-heading">
          <h2>{{ t('overview.deviceInfo') }}</h2>
          <MdCopyButton :text="deviceInfoText" :active="!deviceInfoLoading" />
        </header>
        <dl class="info-grid">
          <dt>{{ t('overview.deviceName') }}</dt>
          <dd>{{ deviceName }}</dd>
          <dt>{{ t('systemStatus.cpu') }}</dt>
          <dd>{{ deviceCpu }}</dd>
          <dt>{{ t('systemStatus.memory') }}</dt>
          <dd>{{ deviceMemory }}</dd>
          <dt>{{ t('systemStatus.gpu') }}</dt>
          <dd>{{ deviceGpu }}</dd>
          <dt>{{ t('overview.system') }}</dt>
          <dd>{{ deviceSystem }}</dd>
          <dt>{{ t('overview.uptime') }}</dt>
          <dd>{{ deviceUptime }}</dd>
        </dl>
      </section>

      <section class="overview-card overview-cleanup" :aria-label="t('overview.boostTitle')">
        <header class="card-heading">
          <h2>{{ t('overview.boostTitle') }}</h2>
        </header>
        <div class="cleanup-body">
          <div class="cleanup-copy">
            <span class="muted-label">{{ t('overview.recommendedCleanup') }}</span>
            <strong class="large-value">
              {{ recommendedBytes === null ? '—' : ByteSizeService.diskCapacity(recommendedBytes) }}
            </strong>
            <span class="cleanup-meta">
              <template v-if="cleanupStore.scan">
                {{ cleanupDiskName }} · {{ t('overview.checkedAt', { time: cleanupScanTime }) }}
              </template>
              <template v-else>
                {{ t('overview.notScanned') }}
              </template>
            </span>
          </div>
          <div class="cleanup-illustration" aria-hidden="true">
            <MdIcon :name="ICON_NAMES.deepCleanup" :size="54" />
          </div>
        </div>
        <div class="card-actions">
          <button type="button" class="text-action" @click="openPage(PAGE_IDS.memoryCleanup)">
            {{ t('overview.boostAction') }}
            <MdIcon :name="ICON_NAMES.chevronRight" :size="15" />
          </button>
          <MdTooltip :text="t('overview.rescan')">
            <button
              type="button"
              class="icon-button"
              :aria-label="t('overview.rescan')"
              :disabled="cleanupBusy"
              @click="requestCleanupScan"
            >
              <MdIcon :name="ICON_NAMES.refresh" :size="16" :class="{ 'icon-spin': cleanupBusy }" />
            </button>
          </MdTooltip>
        </div>
      </section>

      <section class="overview-card overview-disk" :aria-label="t('overview.diskSpace')">
        <header class="card-heading">
          <h2>{{ t('overview.diskSpace') }}</h2>
          <Select v-model="selectedDiskModel" :disabled="!props.disks.length">
            <SelectTrigger size="sm" class="volume-select" :aria-label="t('systemStatus.volume')">
              <span class="volume-select-label">
                <MdIcon :name="ICON_NAMES.hardDrive" :size="15" />
                <SelectValue :placeholder="t('systemStatus.volume')" />
              </span>
            </SelectTrigger>
            <SelectContent>
              <SelectItem v-for="volume in props.disks" :key="volume.mountPoint" :value="volume.mountPoint">
                {{ volume.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </header>
        <div class="disk-body">
          <span class="muted-label">{{ t('overview.availableSpace') }}</span>
          <strong class="large-value">
            {{ selectedDisk ? ByteSizeService.diskCapacity(selectedDisk.availableBytes) : '—' }}
          </strong>
          <div v-if="selectedDisk" class="disk-usage">
            <div class="disk-usage-labels">
              <span>{{
                t('overview.totalSpace', { size: ByteSizeService.diskCapacity(selectedDisk.totalBytes) })
              }}</span>
              <span>{{ t('overview.usedSpace', { size: ByteSizeService.diskCapacity(selectedDisk.usedBytes) }) }}</span>
            </div>
            <div
              class="disk-track"
              role="meter"
              :aria-label="t('overview.diskSpace')"
              :aria-valuenow="Math.round(diskUsedPercent)"
              aria-valuemin="0"
              aria-valuemax="100"
            >
              <i :style="{ width: `${diskUsedPercent}%` }" />
            </div>
          </div>
        </div>
        <div class="card-actions card-actions--end">
          <button type="button" class="text-action" @click="openPage(PAGE_IDS.analysis)">
            {{ t('overview.analyzeSpace') }}
            <MdIcon :name="ICON_NAMES.chevronRight" :size="15" />
          </button>
        </div>
      </section>

      <section class="overview-card overview-records" :aria-label="t('overview.cleanupRecords')">
        <header class="records-heading">
          <div class="records-tabs" role="tablist" :aria-label="t('overview.cleanupRecords')">
            <button
              type="button"
              role="tab"
              :aria-selected="activeRecordsTab === 'cleanup'"
              :class="{ active: activeRecordsTab === 'cleanup' }"
              @click="activeRecordsTab = 'cleanup'"
            >
              {{ t('overview.cleanupRecords') }}
            </button>
            <button
              type="button"
              role="tab"
              :aria-selected="activeRecordsTab === 'disk'"
              :class="{ active: activeRecordsTab === 'disk' }"
              @click="activeRecordsTab = 'disk'"
            >
              {{ t('overview.diskSpace') }}
            </button>
          </div>
          <div v-if="activeRecordsTab === 'cleanup'" class="records-ranges">
            <button
              v-for="days in OVERVIEW_HISTORY_RANGES"
              :key="days"
              type="button"
              class="range-button"
              :class="{ active: selectedDays === days }"
              :aria-pressed="selectedDays === days"
              @click="selectedDays = days"
            >
              {{ rangeLabel(days) }}
            </button>
            <button type="button" class="history-link" @click="openPage(PAGE_IDS.history)">
              {{ t('navigation.history') }}
              <MdIcon :name="ICON_NAMES.chevronRight" :size="14" />
            </button>
          </div>
        </header>

        <template v-if="activeRecordsTab === 'cleanup'">
          <div class="records-summary">
            <span>{{ t('overview.dataRemoved') }}</span>
            <strong class="large-value">
              {{ ByteSizeService.diskCapacity(historySummary.totalReleasedBytes) }}
            </strong>
            <span class="muted-label">
              {{ t('overview.cleanupCount', { count: FormatService.integer(historySummary.cleanupCount) }) }}
            </span>
          </div>

          <div v-if="historyBars.length" class="history-chart">
            <div class="history-axis">
              <span v-for="(label, index) in historyYAxis" :key="index">{{ label }}</span>
            </div>
            <div class="history-plot">
              <div class="history-grid" aria-hidden="true"><span /><span /><span /></div>
              <div class="history-bars">
                <MdTooltip
                  v-for="bar in historyBars"
                  :key="bar.dateKey"
                  :text="`${FormatService.monthDay(bar.timestampMs, locale)} · ${ByteSizeService.bytes(bar.releasedBytes)}`"
                >
                  <span
                    class="history-bar"
                    role="img"
                    :aria-label="`${FormatService.monthDay(bar.timestampMs, locale)} · ${ByteSizeService.bytes(bar.releasedBytes)}`"
                    :style="{ height: `${bar.heightPercent}%` }"
                  />
                </MdTooltip>
              </div>
            </div>
            <div class="history-dates">
              <span v-for="(label, index) in historyDateLabels" :key="`${label}-${index}`">{{ label }}</span>
            </div>
          </div>
          <div v-else class="records-empty">{{ t('overview.emptyRecords') }}</div>
        </template>

        <template v-else>
          <div class="records-summary">
            <span>{{ t('overview.availableSpace') }}</span>
            <strong class="large-value">
              {{ selectedDisk ? ByteSizeService.diskCapacity(selectedDisk.availableBytes) : '—' }}
            </strong>
            <span class="muted-label">{{ selectedDisk?.name ?? '' }}</span>
          </div>
          <div v-if="selectedDisk" class="disk-history-visual">
            <div class="disk-history-track">
              <i :style="{ width: `${diskUsedPercent}%` }" />
            </div>
            <div class="disk-history-legend">
              <span>{{
                t('overview.totalSpace', { size: ByteSizeService.diskCapacity(selectedDisk.totalBytes) })
              }}</span>
              <span>{{ t('overview.usedSpace', { size: ByteSizeService.diskCapacity(selectedDisk.usedBytes) }) }}</span>
              <span
                >{{ t('overview.availableSpace') }}:
                {{ ByteSizeService.diskCapacity(selectedDisk.availableBytes) }}</span
              >
            </div>
          </div>
          <div v-else class="records-empty">{{ t('overview.notScanned') }}</div>
        </template>
      </section>
    </div>
  </MdPageShell>
</template>

<style scoped>
@reference "@assets/main.css";

.overview-page {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  align-items: stretch;
  gap: 14px;
  padding-bottom: 8px;
}

.overview-card {
  @apply rounded-xl border border-border bg-card text-card-foreground shadow-sm;
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 12px;
  padding: 16px 18px;
}

.overview-cleanup {
  grid-column: 1 / -1;
}

.overview-records {
  grid-column: 1 / -1;
  min-height: 300px;
}

.card-heading {
  display: flex;
  min-height: 28px;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.card-heading h2,
.records-heading h2 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  line-height: 1.35;
  letter-spacing: -0.01em;
}

.icon-button {
  display: inline-grid;
  width: 28px;
  height: 28px;
  flex: none;
  place-items: center;
  border: 0;
  border-radius: 6px;
  padding: 0;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition:
    background-color 140ms ease,
    color 140ms ease;
}

.icon-button:hover:not(:disabled) {
  background: var(--surface-muted-subtle);
  color: var(--foreground);
}

.icon-button:disabled {
  cursor: default;
  opacity: 0.5;
}

.icon-button:focus-visible,
.text-action:focus-visible,
.records-tabs button:focus-visible,
.range-button:focus-visible,
.history-link:focus-visible {
  outline: 2px solid var(--ring);
  outline-offset: 2px;
}

.status-metrics {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0;
  padding: 4px 0 14px;
  border-bottom: 1px solid var(--border);
}

.status-metric {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 5px;
  padding-inline: 12px;
  border-left: 1px solid var(--border);
}

.status-metric:first-child {
  border-left: 0;
  padding-inline-start: 0;
}

.status-metric-label {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 5px;
  color: var(--muted-foreground);
  font-size: 11px;
  font-weight: 500;
  white-space: nowrap;
}

.status-metric-value {
  color: var(--primary-text);
  font-size: 24px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -0.02em;
}

.status-track {
  display: block;
  width: 100%;
  height: 4px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--muted);
}

.status-track i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--control-primary);
  transition: width 220ms ease;
}

.activity-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.activity-row {
  display: flex;
  min-width: 0;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.activity-label {
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 7px;
  overflow: hidden;
  color: var(--muted-foreground);
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.activity-values {
  display: flex;
  flex: none;
  align-items: center;
  gap: 12px;
}

.activity-values span {
  display: inline-flex;
  align-items: baseline;
  gap: 5px;
  white-space: nowrap;
}

.activity-values small {
  color: var(--muted-foreground);
  font-size: 11px;
}

.activity-values strong {
  color: var(--card-foreground);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  font-weight: 500;
}

.info-grid {
  display: grid;
  grid-template-columns: minmax(86px, auto) minmax(0, 1fr);
  gap: 8px 16px;
  margin: 0;
}

.info-grid dt {
  color: var(--muted-foreground);
  font-size: 12px;
}

.info-grid dd {
  min-width: 0;
  margin: 0;
  overflow-wrap: anywhere;
  color: var(--card-foreground);
  font-size: 12px;
  font-weight: 500;
}

.cleanup-body {
  display: flex;
  flex: 1;
  min-height: 0;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.cleanup-copy,
.disk-body {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 5px;
}

.muted-label {
  color: var(--muted-foreground);
  font-size: 12px;
}

.large-value {
  color: var(--primary-text);
  font-size: 28px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -0.02em;
}

.cleanup-meta {
  overflow-wrap: anywhere;
  color: var(--muted-foreground);
  font-size: 11px;
}

.cleanup-illustration {
  display: grid;
  width: 92px;
  height: 92px;
  flex: none;
  place-items: center;
  border-radius: 50%;
  color: var(--cleanup-icon-foreground);
  background: var(--cleanup-icon-surface);
}

.card-actions {
  display: flex;
  min-height: 30px;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.card-actions--end {
  justify-content: flex-end;
}

.text-action {
  display: inline-flex;
  min-height: 28px;
  align-items: center;
  gap: 3px;
  border: 0;
  border-radius: 6px;
  padding: 3px 5px;
  background: transparent;
  color: var(--primary-text);
  font: inherit;
  font-size: 12px;
  font-weight: 550;
  cursor: pointer;
  transition: background-color 140ms ease;
}

.text-action:hover {
  background: var(--surface-primary-subtle);
}

.volume-select {
  max-width: 220px;
}

.volume-select-label {
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
}

.disk-usage {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 8px;
}

.disk-usage-labels {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  color: var(--muted-foreground);
  font-size: 11px;
}

.disk-track {
  display: block;
  width: 100%;
  height: 8px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--muted);
}

.disk-track i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--control-primary);
  transition: width 220ms ease;
}

.records-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.records-tabs {
  display: flex;
  align-items: center;
  gap: 16px;
}

.records-tabs button {
  position: relative;
  min-height: 34px;
  border: 0;
  padding: 4px 0;
  background: transparent;
  color: var(--muted-foreground);
  font: inherit;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
}

.records-tabs button:hover {
  color: var(--foreground);
}

.records-tabs button.active {
  color: var(--foreground);
  font-weight: 600;
}

.records-tabs button.active::after {
  position: absolute;
  right: 0;
  bottom: 0;
  left: 0;
  height: 2px;
  border-radius: 1px;
  background: var(--selection-indicator);
  content: '';
}

.records-ranges {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-wrap: wrap;
}

.range-button {
  min-height: 28px;
  border: 0;
  border-radius: 6px;
  padding: 3px 8px;
  background: transparent;
  color: var(--muted-foreground);
  font: inherit;
  font-size: 11px;
  cursor: pointer;
}

.range-button:hover {
  background: var(--surface-muted-subtle);
  color: var(--foreground);
}

.range-button.active {
  color: var(--primary-text);
  font-weight: 600;
  background: var(--surface-primary-subtle);
}

.history-link {
  display: inline-flex;
  min-height: 28px;
  align-items: center;
  gap: 2px;
  border: 0;
  border-radius: 6px;
  padding: 3px 5px;
  background: transparent;
  color: var(--primary-text);
  font: inherit;
  font-size: 11px;
  cursor: pointer;
}

.history-link:hover {
  background: var(--surface-primary-subtle);
}

.records-summary {
  display: flex;
  align-items: baseline;
  gap: 8px;
  flex-wrap: wrap;
  color: var(--muted-foreground);
  font-size: 12px;
}

.records-summary .large-value {
  font-size: 20px;
}

.history-chart {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  grid-template-rows: minmax(140px, 1fr) auto;
  column-gap: 12px;
  row-gap: 6px;
  min-height: 0;
  flex: 1;
  padding-top: 4px;
}

.history-axis {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding-block: 2px;
  color: var(--muted-foreground);
  font-size: 10px;
  font-variant-numeric: tabular-nums;
  text-align: right;
  white-space: nowrap;
}

.history-plot {
  position: relative;
  min-height: 140px;
}

.history-grid {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  pointer-events: none;
}

.history-grid span {
  display: block;
  height: 1px;
  background: var(--border);
  opacity: 0.7;
}

.history-bars {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: flex-end;
  gap: clamp(3px, 0.7vw, 12px);
  padding-inline: 4px;
}

.history-bar {
  display: block;
  min-width: 4px;
  flex: 1 1 0;
  max-width: 44px;
  border-radius: 4px 4px 2px 2px;
  background: var(--control-primary);
  transition: height 220ms ease;
}

.history-dates {
  grid-column: 2;
  display: flex;
  justify-content: space-between;
  gap: 8px;
  color: var(--muted-foreground);
  font-size: 10px;
  white-space: nowrap;
}

.history-dates span:nth-child(2) {
  margin-inline: auto;
}

.records-empty {
  display: grid;
  min-height: 160px;
  flex: 1;
  place-items: center;
  color: var(--muted-foreground);
  font-size: 12px;
  text-align: center;
}

.disk-history-visual {
  display: flex;
  flex: 1;
  flex-direction: column;
  justify-content: center;
  gap: 10px;
  min-height: 160px;
}

.disk-history-track {
  width: 100%;
  height: 18px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--muted);
}

.disk-history-track i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--control-primary);
}

.disk-history-legend {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  color: var(--muted-foreground);
  font-size: 11px;
}

@container (max-width: 820px) {
  .overview-page {
    grid-template-columns: minmax(0, 1fr);
  }

  .overview-records {
    grid-column: auto;
  }
}

@container (max-width: 520px) {
  .status-metrics {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    row-gap: 12px;
  }

  .status-metric:nth-child(3) {
    border-left: 0;
    padding-inline-start: 0;
  }

  .activity-row {
    align-items: flex-start;
    flex-direction: column;
    gap: 4px;
  }

  .cleanup-illustration {
    display: none;
  }
}
</style>
