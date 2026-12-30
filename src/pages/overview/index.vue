<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import heroImage from '@/assets/images/overview-boost-hero.png';
import MdCopyButton from '@/components/custom/md-copy-button.vue';
import MdPageShell from '@/components/custom/md-page-shell.vue';
import MdTooltip from '@/components/custom/md-tooltip.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import type { OverviewCardsSnapshot } from '@/lib/models/system-resources/overview-cards';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { PAGE_IDS, type PageId } from '@/lib/models/shell/application-shell';
import type { VolumeInfo } from '@/lib/models/storage/volume';
import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import { CLEANUP_OPERATION_IDS, STANDARD_CLEANUP_SCAN_SCOPE } from '@/lib/models/cleanup/cleanup';
import { OverviewService } from '@/lib/services/system-resources/overview-service';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { FormatService } from '@/lib/services/presentation/format-service';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { cachedMetricValue } from '@/lib/utils/system-resources/metric-reading';
import { cpuIdentityLabel } from '@/lib/utils/system-resources/cpu-identity-label';
import { estimateMemoryReclaimableBytes } from '@/lib/utils/system-resources/memory-release-estimate';
import { elapsedUptimeSeconds } from '@/lib/utils/system-resources/uptime';
import { defaultSelectedRuleIds, recommendedBytes } from '@/lib/utils/cleanup/cleanup-rule-selection';
import { recommendedStartupDisableItemIds } from '@/lib/utils/startup/startup-smart-recommendation';
import { displayedStartupGroups, indexStartupArtifacts, startupFilterCounts } from '@/pages/startup/startup-view';
import { useAppStore } from '@/stores/app-store';
import { useCleanupStore } from '@/stores/cleanup-store';
import { useSmartBoostStore } from '@/stores/smart-boost-store';
import { useStartupStore } from '@/stores/startup-store';
import { useTrayPanelStore } from '@/stores/tray-panel-store';

const props = defineProps<{
  disk: VolumeInfo | null;
  disks: VolumeInfo[];
}>();

const emit = defineEmits<{
  navigate: [page: PageId];
}>();

const { t } = useI18n({ useScope: 'global' });
const appStore = useAppStore();
const cleanupStore = useCleanupStore();
const smartBoostStore = useSmartBoostStore();
const startupStore = useStartupStore();
const trayStore = useTrayPanelStore();

const cards = ref<OverviewCardsSnapshot | null>(null);
const cardsLoading = ref(false);
const uptimeBaseline = ref<{ seconds: number; capturedAtMs: number } | null>(null);
const uptimeNowMs = ref(Date.now());
let uptimeTimer: ReturnType<typeof setInterval> | undefined;
let stopReading: (() => void) | null = null;
let connecting = false;
let disposed = false;

const reading = computed(() => trayStore.reading);
const memory = computed(() => cachedMetricValue(reading.value.memory, reading.value.observedAtMs)?.memory ?? null);
const cpuPercent = computed(
  () =>
    cachedMetricValue(reading.value.cpu, reading.value.observedAtMs)?.usedPercent ??
    cards.value?.deviceStatus.cpuPercent ??
    null
);
const memoryPercent = computed(() => memory.value?.usedPercent ?? cards.value?.deviceStatus.memoryPercent ?? null);
const gpuPercent = computed(
  () =>
    cachedMetricValue(reading.value.gpu, reading.value.observedAtMs)?.usedPercent ??
    cards.value?.deviceStatus.gpuPercent ??
    null
);
const cpuTemperature = computed(
  () =>
    cachedMetricValue(reading.value.cpuTemperature, reading.value.observedAtMs)?.celsius ??
    cards.value?.deviceStatus.cpuTemperatureCelsius ??
    null
);

interface StatusMetric {
  key: 'cpu' | 'gpu' | 'memory' | 'temperature';
  label: string;
  percent: number | null;
  value: string;
}

const statusMetrics = computed<StatusMetric[]>(() => [
  {
    key: 'cpu',
    label: t('systemStatus.cpu'),
    percent: cpuPercent.value,
    value: percentText(cpuPercent.value),
  },
  {
    key: 'gpu',
    label: t('systemStatus.gpu'),
    percent: gpuPercent.value,
    value: percentText(gpuPercent.value),
  },
  {
    key: 'memory',
    label: t('systemStatus.memory'),
    percent: memoryPercent.value,
    value: percentText(memoryPercent.value),
  },
  {
    key: 'temperature',
    label: t('overview.cpuTemperature'),
    percent: cpuTemperature.value === null ? null : Math.min(100, Math.max(0, cpuTemperature.value)),
    value: cpuTemperature.value === null ? '—' : `${Math.round(cpuTemperature.value)}°C`,
  },
]);

const networkValues = computed(() => {
  const value = cachedMetricValue(reading.value.network, reading.value.observedAtMs);
  return {
    download: formatRate(
      value?.receivedBytesPerSecond ?? cards.value?.deviceStatus.network.downloadBytesPerSecond ?? null
    ),
    upload: formatRate(
      value?.transmittedBytesPerSecond ?? cards.value?.deviceStatus.network.uploadBytesPerSecond ?? null
    ),
  };
});

const diskValues = computed(() => {
  const value = cachedMetricValue(reading.value.diskIo, reading.value.observedAtMs);
  return {
    read: formatRate(value?.readBytesPerSecond ?? cards.value?.deviceStatus.diskIo.readBytesPerSecond ?? null),
    write: formatRate(value?.writtenBytesPerSecond ?? cards.value?.deviceStatus.diskIo.writeBytesPerSecond ?? null),
  };
});

const deviceCpu = computed(
  () => cpuIdentityLabel(reading.value.cpuIdentity) || cards.value?.deviceInfo.cpuModel || '—'
);
const deviceMemory = computed(() => {
  if (memory.value) return ByteSizeService.memory(memory.value.totalBytes);
  const total = cards.value?.deviceInfo.memoryTotalBytes;
  return total == null ? '—' : ByteSizeService.memory(total);
});
const deviceGpu = computed(
  () =>
    cachedMetricValue(reading.value.gpu, reading.value.observedAtMs)?.adapterName ??
    reading.value.gpuAdapters[0]?.name ??
    cards.value?.deviceInfo.gpuName ??
    '—'
);
const deviceSystem = computed(() => {
  const info = cards.value?.deviceInfo;
  if (!info) return '—';
  return [info.operatingSystem, info.osVersion, info.architecture].filter(Boolean).join(' · ') || '—';
});
const deviceUptime = computed(() => {
  const baseline = uptimeBaseline.value;
  if (!baseline) return formatUptime(null);
  return formatUptime(elapsedUptimeSeconds(baseline.seconds, baseline.capturedAtMs, uptimeNowMs.value));
});
const deviceName = computed(() => cards.value?.deviceInfo.hostName?.trim() || '—');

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

const selectedDisk = computed<VolumeInfo | null>(
  () => props.disk ?? cards.value?.diskSpace.systemVolume ?? props.disks[0] ?? cards.value?.diskSpace.volumes[0] ?? null
);
const diskUsedPercent = computed(() => {
  const disk = selectedDisk.value;
  if (!disk || disk.totalBytes <= 0) return 0;
  return Math.min(100, Math.max(0, (disk.usedBytes / disk.totalBytes) * 100));
});

const startupStats = computed(() => {
  const card = cards.value?.startup;
  let total: number;
  let enabled: number;
  let disabled: number;
  let leftover: number;
  if (card) {
    total = card.total;
    enabled = card.enabled;
    disabled = card.disabled;
    leftover = card.leftover;
  } else {
    const catalog = startupStore.catalog;
    const artifactsById = indexStartupArtifacts(catalog?.artifacts ?? []);
    const counts = startupFilterCounts(displayedStartupGroups(catalog?.groups ?? [], artifactsById), artifactsById);
    total = counts.all;
    enabled = counts.enabled;
    disabled = counts.disabled;
    leftover = counts.leftover;
  }
  const share = (value: number) => (total > 0 ? `${(value / total) * 100}%` : '0%');
  return {
    total,
    enabled,
    disabled,
    leftover,
    enabledStop: share(enabled),
    disabledStop: share(enabled + disabled),
  };
});

const deepCleanupStats = computed(() => {
  const scan = cleanupStore.scan;
  if (!scan) return { count: 0, bytes: 0 };
  return {
    count: defaultSelectedRuleIds(scan.rules).length,
    bytes: recommendedBytes(scan.rules),
  };
});

const startupRecommendedCount = computed(
  () => cards.value?.startup?.recommendedDisableCount ?? recommendedStartupDisableItemIds(startupStore.catalog).length
);

const discovered = computed(() => {
  const memoryItems = 1;
  const memoryBytes = estimateMemoryReclaimableBytes(memory.value?.usedBytes ?? null);
  return {
    memoryItems,
    memoryBytes,
    deepItems: deepCleanupStats.value.count,
    deepBytes: deepCleanupStats.value.bytes,
    startupItems: startupRecommendedCount.value,
    total: memoryItems + deepCleanupStats.value.count + startupRecommendedCount.value,
  };
});

const boostResult = computed(() => smartBoostStore.result);
const boostStatus = computed(() => smartBoostStore.status);
const boostRunning = computed(() => boostStatus.value === 'running');
const boostCompleted = computed(() => boostStatus.value === 'completed' && boostResult.value !== null);

const completedSummary = computed(() => {
  const result = boostResult.value;
  if (!result) return '';
  return t('overview.boost.completedSummary', {
    count: result.totalItems,
    memory: ByteSizeService.diskCapacity(result.memoryFreedBytes ?? 0),
    disk: ByteSizeService.diskCapacity(result.deepFreedBytes),
  });
});

const idleSummary = computed(() =>
  t('overview.boost.idleSummary', {
    memory: ByteSizeService.diskCapacity(discovered.value.memoryBytes),
    disk: ByteSizeService.diskCapacity(discovered.value.deepBytes),
  })
);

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

function openPage(page: PageId) {
  emit('navigate', page);
}

async function openSystemStatus() {
  try {
    await ResidentService.openPanel();
  } catch (error) {
    appStore.reportError(error);
  }
}

function startUptimeTimer() {
  if (uptimeTimer) return;
  uptimeNowMs.value = Date.now();
  uptimeTimer = setInterval(() => {
    uptimeNowMs.value = Date.now();
  }, 30_000);
}

function stopUptimeTimer() {
  if (!uptimeTimer) return;
  clearInterval(uptimeTimer);
  uptimeTimer = undefined;
}

function applyCards(next: OverviewCardsSnapshot) {
  cards.value = next;
  const capturedAtMs = Date.now();
  uptimeNowMs.value = capturedAtMs;
  uptimeBaseline.value = { seconds: next.deviceInfo.uptimeSeconds, capturedAtMs };
}

async function loadCards() {
  if (cardsLoading.value) return;
  cardsLoading.value = true;
  try {
    applyCards(await OverviewService.cards());
  } catch (error) {
    LoggerService.warn(LOG_DOMAINS.applicationShell, LOG_EVENTS.operationFailed, {
      operation: 'overview_get_cards',
      error,
    });
  } finally {
    cardsLoading.value = false;
  }
}

async function waitForStartupScanIdle() {
  const deadline = Date.now() + 15_000;
  while (startupStore.scanning && Date.now() < deadline) {
    await new Promise(resolve => setTimeout(resolve, 100));
  }
}

async function refreshStartupCards() {
  if (startupStore.scanning) {
    await waitForStartupScanIdle();
  } else if (!startupStore.catalog) {
    await startupStore.scan();
  }
  await loadCards();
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

function startDiscovery() {
  if (smartBoostStore.status === 'running') return;
  if (!cleanupStore.scan && !cleanupStore.loading) {
    void cleanupStore.scanCandidates(STANDARD_CLEANUP_SCAN_SCOPE);
  }
  void refreshStartupCards();
}

async function startBoost() {
  if (boostRunning.value) return;
  if (cleanupStore.loading && cleanupStore.operation === CLEANUP_OPERATION_IDS.scanning) {
    // Smart boost performs its own fresh cleanup scan; stop the background
    // candidate scan so it cannot hold the cleanup operation lock or report a
    // stale exclusion state while boost is running.
    await cleanupStore.cancelScan();
  }
  await smartBoostStore.run();
  if (smartBoostStore.status === 'completed' || smartBoostStore.status === 'cancelled') {
    if (!cleanupStore.loading) {
      void cleanupStore.scanCandidates(STANDARD_CLEANUP_SCAN_SCOPE);
    }
    if (!startupStore.scanning) await startupStore.scan();
    await loadCards();
  }
}

async function cancelBoost() {
  await smartBoostStore.cancel();
}

onMounted(() => {
  startUptimeTimer();
  void connectReading();
  void trayStore.load();
  startDiscovery();
});

onActivated(() => {
  startUptimeTimer();
  void connectReading();
  void trayStore.load();
  startDiscovery();
});

onDeactivated(() => {
  stopUptimeTimer();
  disconnectReading();
});

onBeforeUnmount(() => {
  disposed = true;
  stopUptimeTimer();
  disconnectReading();
});
</script>

<template>
  <MdPageShell content-width="wide" :title="t('navigation.overview')">
    <div class="overview-page">
      <section
        class="overview-hero"
        :class="{ 'is-running': boostRunning, 'is-completed': boostCompleted }"
        :aria-label="t('overview.boostTitle')"
      >
        <img class="hero-art" :src="heroImage" alt="" aria-hidden="true" />
        <div class="hero-content">
          <template v-if="boostCompleted && boostResult">
            <div class="hero-heading">
              <span class="hero-check" aria-hidden="true">
                <MdIcon :name="ICON_NAMES.check" :size="22" />
              </span>
              <h2>{{ t('overview.boost.completedTitle') }}</h2>
            </div>
            <p class="hero-summary">{{ completedSummary }}</p>
            <ul class="hero-scopes">
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.memory" :size="18" /></span>
                {{
                  t('overview.boost.scopeCount', {
                    name: t('overview.boost.memoryScope'),
                    count: boostResult.memoryItems,
                  })
                }}
              </li>
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.deepCleanup" :size="18" /></span>
                {{
                  t('overview.boost.scopeCount', {
                    name: t('overview.boost.deepScope'),
                    count: boostResult.deepItems,
                  })
                }}
              </li>
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.startup" :size="18" /></span>
                {{
                  t('overview.boost.scopeCount', {
                    name: t('overview.boost.startupScope'),
                    count: boostResult.startupItems,
                  })
                }}
              </li>
            </ul>
            <div class="hero-actions">
              <button type="button" class="boost-button" :disabled="boostRunning" @click="startBoost">
                <MdIcon :name="ICON_NAMES.systemOptimization" :size="22" />
                {{ t('overview.boost.boostAgain') }}
              </button>
            </div>
          </template>

          <template v-else-if="boostRunning">
            <div class="hero-heading hero-heading--running">
              <h2>{{ t('overview.boost.runningTitle') }}</h2>
              <strong class="hero-percent">{{ smartBoostStore.progress }}%</strong>
            </div>
            <div
              class="hero-progress"
              role="progressbar"
              :aria-label="t('overview.boost.runningTitle')"
              :aria-valuenow="smartBoostStore.progress"
              aria-valuemin="0"
              aria-valuemax="100"
            >
              <i :style="{ width: `${smartBoostStore.progress}%` }" />
              <span class="hero-progress-knob" :style="{ left: `${smartBoostStore.progress}%` }" aria-hidden="true" />
            </div>
            <ul class="hero-scopes">
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.memory" :size="18" /></span>
                {{ t('overview.boost.memoryScope') }}
              </li>
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.deepCleanup" :size="18" /></span>
                {{ t('overview.boost.deepScope') }}
              </li>
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.startup" :size="18" /></span>
                {{ t('overview.boost.startupScope') }}
              </li>
            </ul>
            <div class="hero-actions">
              <button type="button" class="boost-button boost-button--cancel" @click="cancelBoost">
                {{ t('overview.boost.cancelAction') }}
              </button>
              <span class="hero-hint">{{ t('overview.boost.runningHint') }}</span>
            </div>
          </template>

          <template v-else>
            <h2 class="hero-title">{{ t('overview.boost.idleTitle', { count: discovered.total }) }}</h2>
            <p class="hero-summary">{{ idleSummary }}</p>
            <ul class="hero-scopes">
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.memory" :size="18" /></span>
                {{ t('overview.boost.memoryScope') }}
              </li>
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.deepCleanup" :size="18" /></span>
                {{ t('overview.boost.deepScope') }}
              </li>
              <li>
                <span class="scope-icon"><MdIcon :name="ICON_NAMES.startup" :size="18" /></span>
                {{ t('overview.boost.startupScope') }}
              </li>
            </ul>
            <div class="hero-actions">
              <button type="button" class="boost-button" :disabled="boostRunning" @click="startBoost">
                <MdIcon :name="ICON_NAMES.systemOptimization" :size="22" />
                {{ t('overview.boostAction') }}
              </button>
              <span class="hero-hint">{{ t('overview.boost.smartHint') }}</span>
            </div>
          </template>
        </div>
      </section>

      <div class="overview-grid">
        <section class="overview-card" :aria-label="t('overview.deviceStatus')">
          <header class="card-heading">
            <span class="card-title">
              <span class="card-icon" aria-hidden="true"><MdIcon :name="ICON_NAMES.cpu" :size="18" /></span>
              <h2>{{ t('overview.deviceStatus') }}</h2>
            </span>
            <MdTooltip :text="t('systemStatus.details')">
              <button
                type="button"
                class="icon-button"
                :aria-label="t('systemStatus.details')"
                @click="openSystemStatus"
              >
                <MdIcon :name="ICON_NAMES.external" :size="17" />
              </button>
            </MdTooltip>
          </header>

          <div class="status-metrics">
            <div
              v-for="metric in statusMetrics"
              :key="metric.key"
              class="status-metric"
              :class="`metric-${metric.key}`"
            >
              <span class="status-metric-label">{{ metric.label }}</span>
              <strong class="status-metric-value">{{ metric.value }}</strong>
              <span class="status-track" aria-hidden="true">
                <i :style="{ width: `${metric.percent ?? 0}%` }" />
              </span>
            </div>
          </div>

          <div class="activity-list">
            <div class="activity-row">
              <span class="activity-label">
                <MdIcon :name="ICON_NAMES.network" :size="16" />
                {{ t('overview.currentNetwork') }}
              </span>
              <span class="activity-values">
                <span
                  >{{ t('systemStatus.download') }}<strong>{{ networkValues.download }}</strong></span
                >
                <span
                  >{{ t('systemStatus.upload') }}<strong>{{ networkValues.upload }}</strong></span
                >
              </span>
            </div>
            <div class="activity-row">
              <span class="activity-label">
                <MdIcon :name="ICON_NAMES.hardDrive" :size="16" />
                {{ t('overview.diskActivity') }}
              </span>
              <span class="activity-values">
                <span
                  >{{ t('systemStatus.read') }}<strong>{{ diskValues.read }}</strong></span
                >
                <span
                  >{{ t('systemStatus.write') }}<strong>{{ diskValues.write }}</strong></span
                >
              </span>
            </div>
          </div>
        </section>

        <section class="overview-card" :aria-label="t('overview.deviceInfo')">
          <header class="card-heading">
            <span class="card-title">
              <span class="card-icon" aria-hidden="true"><MdIcon :name="ICON_NAMES.home" :size="18" /></span>
              <h2>{{ t('overview.deviceInfo') }}</h2>
            </span>
            <MdCopyButton :text="deviceInfoText" :active="!cardsLoading" />
          </header>
          <dl class="device-info">
            <div class="info-cell">
              <dt>{{ t('overview.deviceName') }}</dt>
              <dd>{{ deviceName }}</dd>
            </div>
            <div class="info-cell">
              <dt>{{ t('systemStatus.memory') }}</dt>
              <dd>{{ deviceMemory }}</dd>
            </div>
            <div class="info-cell">
              <dt>{{ t('systemStatus.cpu') }}</dt>
              <dd>{{ deviceCpu }}</dd>
            </div>
            <div class="info-cell">
              <dt>{{ t('systemStatus.gpu') }}</dt>
              <dd>{{ deviceGpu }}</dd>
            </div>
            <div class="info-cell info-cell--wide">
              <dt>{{ t('overview.system') }}</dt>
              <dd>{{ deviceSystem }}</dd>
            </div>
            <div class="info-cell info-cell--wide">
              <dt>{{ t('overview.uptime') }}</dt>
              <dd>{{ deviceUptime }}</dd>
            </div>
          </dl>
        </section>

        <section class="overview-card" :aria-label="t('overview.startupCard')">
          <header class="card-heading">
            <span class="card-title">
              <span class="card-icon" aria-hidden="true"><MdIcon :name="ICON_NAMES.startup" :size="18" /></span>
              <h2>{{ t('overview.startupCard') }}</h2>
            </span>
            <MdTooltip :text="t('overview.startupCard')">
              <button
                type="button"
                class="icon-button"
                :aria-label="t('overview.startupCard')"
                @click="openPage(PAGE_IDS.startup)"
              >
                <MdIcon :name="ICON_NAMES.external" :size="17" />
              </button>
            </MdTooltip>
          </header>
          <div class="startup-overview">
            <div
              class="startup-donut"
              :style="{
                '--startup-enabled-stop': startupStats.enabledStop,
                '--startup-disabled-stop': startupStats.disabledStop,
              }"
            >
              <strong>{{ FormatService.integer(startupStats.total) }}</strong>
              <span>{{ t('overview.startupTotal') }}</span>
            </div>
            <ul class="startup-legend">
              <li>
                <span class="legend-dot legend-enabled" aria-hidden="true" />
                <span>{{ t('startup.filters.enabled') }}</span>
                <strong>{{ t('startup.itemCount', { count: startupStats.enabled }, startupStats.enabled) }}</strong>
              </li>
              <li>
                <span class="legend-dot legend-disabled" aria-hidden="true" />
                <span>{{ t('startup.filters.disabled') }}</span>
                <strong>{{ t('startup.itemCount', { count: startupStats.disabled }, startupStats.disabled) }}</strong>
              </li>
              <li>
                <span class="legend-dot legend-leftover" aria-hidden="true" />
                <span>{{ t('startup.filters.leftover') }}</span>
                <strong>{{ t('startup.itemCount', { count: startupStats.leftover }, startupStats.leftover) }}</strong>
              </li>
            </ul>
          </div>
        </section>

        <section class="overview-card" :aria-label="t('overview.diskSpace')">
          <header class="card-heading">
            <span class="card-title">
              <span class="card-icon" aria-hidden="true"><MdIcon :name="ICON_NAMES.hardDrive" :size="18" /></span>
              <h2>{{ t('overview.diskSpace') }}</h2>
            </span>
            <MdTooltip :text="t('overview.analyzeSpace')">
              <button
                type="button"
                class="icon-button"
                :aria-label="t('overview.analyzeSpace')"
                @click="openPage(PAGE_IDS.analysis)"
              >
                <MdIcon :name="ICON_NAMES.external" :size="17" />
              </button>
            </MdTooltip>
          </header>
          <template v-if="selectedDisk">
            <div class="disk-heading">
              <span class="disk-name">
                <strong>{{ selectedDisk.name }}</strong>
                <span class="system-badge">{{ t('systemStatus.systemDisk') }}</span>
              </span>
              <strong class="disk-percent">{{ diskUsedPercent.toFixed(1) }}%</strong>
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
            <div class="disk-summary">
              <div>
                <span>{{ t('overview.used') }}</span>
                <strong>{{ ByteSizeService.diskCapacity(selectedDisk.usedBytes) }}</strong>
              </div>
              <div>
                <span>{{ t('systemStatus.available') }}</span>
                <strong>{{ ByteSizeService.diskCapacity(selectedDisk.availableBytes) }}</strong>
              </div>
              <div>
                <span>{{ t('overview.totalCapacity') }}</span>
                <strong>{{ ByteSizeService.diskCapacity(selectedDisk.totalBytes) }}</strong>
              </div>
            </div>
          </template>
          <div v-else class="card-empty">{{ t('overview.notScanned') }}</div>
        </section>
      </div>
    </div>
  </MdPageShell>
</template>

<style scoped>
@reference "@assets/main.css";

.overview-page {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  gap: 16px;
  overflow-y: auto;
  padding-bottom: 8px;
}

.overview-hero {
  position: relative;
  min-height: 244px;
  flex: none;
  overflow: hidden;
  border: 1px solid color-mix(in srgb, var(--control-primary) 16%, var(--border));
  border-radius: 16px;
  background: linear-gradient(
    105deg,
    color-mix(in srgb, var(--control-primary) 12%, var(--card)) 0%,
    color-mix(in srgb, var(--control-primary) 5%, var(--card)) 52%,
    var(--card) 100%
  );
  box-shadow: 0 6px 18px var(--shadow-subtle);
}

.hero-art {
  position: absolute;
  top: 0;
  right: 0;
  width: 59%;
  height: 100%;
  object-fit: cover;
  object-position: right center;
  pointer-events: none;
  user-select: none;
  -webkit-mask-image: linear-gradient(to right, transparent 0%, black 26%, black 100%);
  mask-image: linear-gradient(to right, transparent 0%, black 26%, black 100%);
}

.hero-content {
  position: relative;
  z-index: 1;
  display: flex;
  min-height: 244px;
  max-width: 560px;
  flex-direction: column;
  justify-content: center;
  padding: 22px 36px;
  box-sizing: border-box;
}

.hero-title {
  margin: 0;
  color: var(--card-foreground);
  font-size: 30px;
  font-weight: 600;
  line-height: 38px;
  letter-spacing: -0.01em;
}

.hero-heading {
  display: flex;
  align-items: center;
  gap: 12px;
}

.hero-heading h2 {
  margin: 0;
  color: var(--card-foreground);
  font-size: 30px;
  font-weight: 600;
  line-height: 38px;
}

.hero-heading--running {
  max-width: 460px;
  justify-content: space-between;
}

.hero-percent {
  color: var(--control-primary);
  font-size: 26px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 36px;
}

.hero-check {
  display: inline-grid;
  width: 36px;
  height: 36px;
  flex: none;
  place-items: center;
  border-radius: 50%;
  background: var(--success);
  color: var(--control-primary-foreground);
}

.hero-summary {
  margin: 4px 0 0;
  color: var(--muted-foreground);
  font-size: 15px;
  line-height: 23px;
}

.hero-progress {
  position: relative;
  max-width: 460px;
  height: 8px;
  margin: 16px 0 8px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--control-primary) 14%, var(--muted));
}

.hero-progress i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--control-primary);
  transition: width 200ms ease;
}

.hero-progress-knob {
  position: absolute;
  top: 50%;
  width: 14px;
  height: 14px;
  transform: translate(-50%, -50%);
  border: 2px solid var(--control-primary);
  border-radius: 50%;
  background: var(--card);
  box-sizing: border-box;
  transition: left 200ms ease;
}

.hero-scopes {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 18px;
  margin: 14px 0 0;
  padding: 0;
  list-style: none;
  color: color-mix(in srgb, var(--card-foreground) 78%, var(--control-primary));
  font-size: 14px;
  line-height: 24px;
}

.hero-scopes li {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  white-space: nowrap;
}

.scope-icon {
  display: inline-grid;
  width: 18px;
  height: 18px;
  place-items: center;
  color: var(--control-primary);
}

.hero-actions {
  display: flex;
  min-height: 46px;
  align-items: center;
  gap: 24px;
  margin-top: 18px;
}

.boost-button {
  display: inline-flex;
  min-width: 164px;
  height: 46px;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border: 0;
  border-radius: 10px;
  padding: 0 20px;
  background: linear-gradient(
    90deg,
    color-mix(in srgb, var(--control-primary) 82%, var(--control-primary-foreground)) 0%,
    var(--control-primary) 100%
  );
  box-shadow: 0 5px 14px color-mix(in srgb, var(--control-primary) 22%, transparent);
  /* Control primary is fixed brand blue in every theme; pair it with its fixed foreground. */
  color: var(--control-primary-foreground);
  font: inherit;
  font-size: 17px;
  font-weight: 600;
  cursor: pointer;
  transition:
    filter 140ms ease,
    box-shadow 140ms ease;
}

.boost-button:hover:not(:disabled) {
  filter: brightness(1.04);
}

.boost-button:disabled {
  cursor: progress;
  opacity: 0.7;
}

.boost-button--cancel {
  min-width: 128px;
  border: 1px solid color-mix(in srgb, var(--control-primary) 55%, var(--border));
  background: var(--card);
  box-shadow: none;
  color: var(--control-primary);
  font-size: 15px;
  font-weight: 500;
}

.hero-hint {
  color: var(--muted-foreground);
  font-size: 13px;
}

.overview-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

.overview-card {
  display: flex;
  min-width: 0;
  min-height: 202px;
  flex-direction: column;
  gap: 12px;
  border: 1px solid var(--border);
  border-radius: 14px;
  padding: 17px 22px 16px;
  background: var(--card);
  color: var(--card-foreground);
  box-shadow: 0 6px 20px var(--shadow-subtle);
  box-sizing: border-box;
}

.card-heading {
  display: flex;
  min-height: 32px;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.card-title {
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 10px;
}

.card-icon {
  display: inline-grid;
  width: 32px;
  height: 32px;
  flex: none;
  place-items: center;
  border-radius: 9px;
  background: color-mix(in srgb, var(--control-primary) 12%, transparent);
  color: var(--control-primary);
}

.card-heading h2 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  line-height: 24px;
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

.icon-button:hover {
  background: var(--surface-muted-subtle);
  color: var(--foreground);
}

.icon-button:focus-visible,
.boost-button:focus-visible {
  outline: 2px solid var(--ring);
  outline-offset: 2px;
}

.status-metrics {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0;
}

.status-metric {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 4px;
}

.status-metric-label {
  color: var(--muted-foreground);
  font-size: 12px;
  line-height: 20px;
}

.status-metric-value {
  color: var(--card-foreground);
  font-size: 20px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 28px;
}

.status-track {
  display: block;
  width: 94px;
  max-width: 100%;
  height: 5px;
  overflow: hidden;
  border-radius: 3px;
  background: var(--muted);
}

.status-track i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--overview-metric-cpu);
  transition: width 220ms ease;
}

.metric-cpu .status-track i {
  background: var(--overview-metric-cpu);
}

.metric-gpu .status-track i {
  background: var(--overview-metric-gpu);
}

.metric-memory .status-track i {
  background: var(--overview-metric-memory);
}

.metric-temperature .status-track i {
  background: var(--overview-metric-temperature);
}

.activity-list {
  display: flex;
  flex-direction: column;
  margin-top: 2px;
  border-top: 1px solid var(--border);
  padding-top: 2px;
}

.activity-row {
  display: flex;
  min-width: 0;
  height: 30px;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  line-height: 21px;
}

.activity-label {
  display: inline-flex;
  width: 133px;
  flex: none;
  align-items: center;
  gap: 8px;
  color: var(--muted-foreground);
  white-space: nowrap;
}

.activity-values {
  display: flex;
  min-width: 0;
  flex: 1;
  align-items: center;
  gap: 16px;
}

.activity-values span {
  display: inline-flex;
  min-width: 0;
  align-items: baseline;
  gap: 6px;
  color: var(--card-foreground);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.activity-values span:first-child {
  width: 150px;
}

.activity-values strong {
  font-weight: 400;
}

.device-info {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 7px 0;
  margin: 0;
}

.info-cell {
  display: flex;
  min-width: 0;
  min-height: 23px;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  line-height: 21px;
}

.info-cell--wide {
  grid-column: 1 / -1;
}

.info-cell dt {
  width: 60px;
  flex: none;
  color: var(--muted-foreground);
}

.info-cell dd {
  min-width: 0;
  margin: 0;
  overflow: hidden;
  color: var(--card-foreground);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.startup-overview {
  display: flex;
  min-height: 138px;
  align-items: center;
  gap: 32px;
}

.startup-donut {
  position: relative;
  display: flex;
  width: 112px;
  height: 112px;
  flex: none;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  background: conic-gradient(
    var(--overview-startup-enabled) 0 var(--startup-enabled-stop, 0%),
    var(--overview-startup-disabled) var(--startup-enabled-stop, 0%) var(--startup-disabled-stop, 0%),
    var(--overview-startup-leftover) var(--startup-disabled-stop, 0%) 100%
  );
  color: var(--card-foreground);
  text-align: center;
}

.startup-donut::before {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: var(--card);
  content: '';
  opacity: 0.86;
}

.startup-donut strong,
.startup-donut span {
  position: relative;
  z-index: 1;
}

.startup-donut strong {
  font-size: 25px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 33px;
}

.startup-donut span {
  color: var(--muted-foreground);
  font-size: 12px;
  line-height: 20px;
}

.startup-legend {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 0;
  margin: 0;
  padding: 0;
  list-style: none;
}

.startup-legend li {
  display: flex;
  height: 36px;
  align-items: center;
  gap: 9px;
  color: var(--muted-foreground);
  font-size: 14px;
}

.startup-legend li strong {
  margin-left: auto;
  color: var(--card-foreground);
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.legend-dot {
  width: 9px;
  height: 9px;
  flex: none;
  border-radius: 50%;
}

.legend-enabled {
  background: var(--overview-startup-enabled);
}

.legend-disabled {
  background: var(--overview-startup-disabled);
}

.legend-leftover {
  background: var(--overview-startup-leftover);
}

.disk-heading {
  display: flex;
  min-height: 44px;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.disk-name {
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 12px;
}

.disk-name strong {
  font-size: 16px;
  font-weight: 500;
  line-height: 24px;
}

.system-badge {
  border-radius: 5px;
  padding: 2px 9px;
  background: var(--surface-primary-subtle);
  color: var(--control-primary);
  font-size: 12px;
  line-height: 20px;
}

.disk-percent {
  color: var(--control-primary);
  font-size: 22px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 32px;
}

.disk-track {
  display: block;
  width: 100%;
  height: 12px;
  overflow: hidden;
  border-radius: 6px;
  background: var(--muted);
}

.disk-track i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--control-primary);
  transition: width 220ms ease;
}

.disk-summary {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
  margin-top: 10px;
}

.disk-summary div {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 2px;
}

.disk-summary span {
  color: var(--muted-foreground);
  font-size: 12px;
  line-height: 20px;
}

.disk-summary strong {
  color: var(--card-foreground);
  font-size: 13px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  line-height: 23px;
}

.card-empty {
  display: grid;
  min-height: 120px;
  flex: 1;
  place-items: center;
  color: var(--muted-foreground);
  font-size: 12px;
}

@container (max-width: 820px) {
  .overview-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .hero-art {
    opacity: 0.35;
  }
}

@container (max-width: 560px) {
  .hero-content {
    padding: 20px;
  }

  .status-metrics {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    row-gap: 12px;
  }

  .activity-row {
    height: auto;
    min-height: 30px;
    align-items: flex-start;
    flex-direction: column;
    gap: 2px;
  }

  .activity-values {
    width: 100%;
    padding-left: 24px;
    box-sizing: border-box;
  }

  .device-info {
    grid-template-columns: minmax(0, 1fr);
  }

  .startup-overview {
    gap: 16px;
  }
}
</style>
