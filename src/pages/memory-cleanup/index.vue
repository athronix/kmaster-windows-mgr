<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdPageShell from '@/components/custom/md-page-shell.vue';
import MdTooltip from '@/components/custom/md-tooltip.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import MdCleanupTabs from '@/layouts/components/md-cleanup-tabs.vue';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import {
  readBoostSnapshot,
  runBoost,
  type BoostLevel,
  type BoostMonitorSnapshot,
} from '@/lib/services/boost/boost-service';
import { LinkService } from '@/lib/services/shell/link-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { readWebPanelStatus, setWebPanelEnabled } from '@/lib/services/web-panel/web-panel-service';
import type { WebPanelStatus } from '@/lib/services/web-panel/web-panel-service';

const { t } = useI18n({ useScope: 'global' });
const snapshot = ref<BoostMonitorSnapshot | null>(null);
const running = ref(false);
const message = ref('');
const processCleanup = ref(false);
const confirmingCleanup = ref(false);
const webPanel = ref<WebPanelStatus | null>(null);
const webBusy = ref(false);
let timer: ReturnType<typeof setInterval> | undefined;
let disposed = false;

const memoryPercent = computed(() => formatPercent(snapshot.value?.memoryPercent ?? null));
const cpuPercent = computed(() => formatPercent(snapshot.value?.cpuPercent ?? null));
const diskPercent = computed(() => formatPercent(snapshot.value?.systemDiskPercent ?? null));
const memoryLevel = computed<BoostLevel>(() => snapshot.value?.memoryLevel ?? 'unknown');
const memoryDetail = computed(() => {
  const current = snapshot.value;
  if (!current || current.memoryUsedBytes === null || current.memoryTotalBytes === null) return '';
  return `${ByteSizeService.memory(current.memoryUsedBytes)} / ${ByteSizeService.memory(current.memoryTotalBytes)}`;
});
const networkText = computed(() => {
  const current = snapshot.value;
  if (!current || current.networkReceivedBytesPerSecond === null) return '—';
  return `${ByteSizeService.bytes(current.networkReceivedBytesPerSecond)}/s ↓ · ${ByteSizeService.bytes(
    current.networkTransmittedBytesPerSecond ?? 0
  )}/s ↑`;
});

function formatPercent(value: number | null): string {
  return value === null || !Number.isFinite(value) ? '—' : `${Math.round(value)}%`;
}

async function refresh() {
  try {
    const next = await readBoostSnapshot();
    if (!disposed) snapshot.value = next;
  } catch {
    if (!disposed) snapshot.value = null;
  }
}

async function refreshWebPanel() {
  try {
    const next = await readWebPanelStatus();
    if (!disposed) webPanel.value = next;
  } catch {
    if (!disposed) webPanel.value = null;
  }
}

async function openWebPanel() {
  if (webBusy.value) return;
  webBusy.value = true;
  try {
    let status = webPanel.value;
    if (!status?.enabled || !status.accessUrl) {
      status = await setWebPanelEnabled(true, true);
      webPanel.value = status;
    }
    if (!status.accessUrl) throw new Error('web panel URL unavailable');
    await LinkService.open(status.accessUrl);
  } catch {
    message.value = t('boost.result.failed');
  } finally {
    webBusy.value = false;
  }
}

function toggleProcessCleanup() {
  confirmingCleanup.value = false;
}

function setProcessCleanup(event: Event) {
  processCleanup.value = (event.target as HTMLInputElement).checked;
  toggleProcessCleanup();
}

async function accelerate() {
  if (running.value) return;
  if (processCleanup.value && !confirmingCleanup.value) {
    confirmingCleanup.value = true;
    return;
  }
  confirmingCleanup.value = false;
  running.value = true;
  message.value = '';
  try {
    const outcome = await runBoost({ memoryRelease: true, processCleanup: processCleanup.value });
    if (outcome.monitor) snapshot.value = outcome.monitor;
    const cleaned = outcome.steps
      .filter(step => step.kind === 'processCleanup')
      .reduce((sum, step) => sum + (step.processedCount ?? 0), 0);
    const freed = outcome.totalObservedReductionBytes;
    const parts = [t(`boost.result.${outcome.status}`)];
    if (typeof freed === 'number' && freed > 0) {
      parts.push(t('boost.result.freed', { mb: (freed / 1048576).toFixed(1) }));
    }
    if (cleaned > 0) parts.push(t('boost.result.cleaned', { count: cleaned }));
    message.value = parts.join(' · ');
  } catch {
    message.value = t('boost.result.failed');
  } finally {
    running.value = false;
    await refresh();
    window.setTimeout(() => void refresh(), 1200);
  }
}

function cancelCleanup() {
  confirmingCleanup.value = false;
}

onMounted(() => {
  void refresh();
  void refreshWebPanel();
  timer = setInterval(() => void refresh(), 2000);
});

onBeforeUnmount(() => {
  disposed = true;
  if (timer) clearInterval(timer);
});
</script>

<template>
  <MdPageShell class="@container/memory-cleanup" content-mode="workspace" :title="t('navigation.cleanupHub')">
    <template #tabs><MdCleanupTabs /></template>
    <div class="memory-cleanup-page">
      <section class="memory-hero" :class="`level-${memoryLevel}`">
        <div class="hero-icon" aria-hidden="true">
          <MdIcon :name="ICON_NAMES.memory" :size="26" />
        </div>
        <div class="hero-copy">
          <div class="hero-title-line">
            <h2>{{ t('memoryCleanup.usageTitle', { percent: memoryPercent }) }}</h2>
            <span class="hero-badge">{{ t('memoryCleanup.smartBadge') }}</span>
          </div>
          <p>{{ t('memoryCleanup.description') }}</p>
        </div>
        <MdTooltip :text="t('boost.web')">
          <button
            type="button"
            class="hero-action"
            :disabled="webBusy"
            :aria-label="t('boost.web')"
            @click="openWebPanel"
          >
            W
          </button>
        </MdTooltip>
      </section>

      <section class="memory-metrics" :aria-label="t('memoryCleanup.metricsLabel')">
        <div class="metric-card">
          <span class="metric-label">{{ t('boost.memory') }}</span>
          <strong>{{ memoryPercent }}</strong>
          <small>{{ memoryDetail || t('memoryCleanup.unknown') }}</small>
        </div>
        <div class="metric-card">
          <span class="metric-label">{{ t('boost.cpu') }}</span>
          <strong>{{ cpuPercent }}</strong>
          <small>{{ t('memoryCleanup.cpuHint') }}</small>
        </div>
        <div class="metric-card">
          <span class="metric-label">{{ t('boost.disk') }}</span>
          <strong>{{ diskPercent }}</strong>
          <small>{{ t('memoryCleanup.diskHint') }}</small>
        </div>
        <div class="metric-card metric-card--wide">
          <span class="metric-label">{{ t('systemStatus.network') }}</span>
          <strong class="network-value">{{ networkText }}</strong>
        </div>
      </section>

      <section class="memory-plan-panel">
        <div class="plan-description">
          <h3>{{ t('memoryCleanup.planTitle') }}</h3>
          <p>{{ t('memoryCleanup.planDescription') }}</p>
        </div>
        <label class="plan-option">
          <input type="checkbox" :checked="processCleanup" :disabled="running" @change="setProcessCleanup" />
          <span>
            <strong>{{ t('boost.advanced') }}</strong>
            <small>{{ t('boost.cleanupWarning') }}</small>
          </span>
        </label>
        <div v-if="confirmingCleanup" class="confirm-bar" role="alert">
          <span>{{ t('memoryCleanup.confirmHint') }}</span>
          <button type="button" class="confirm-button" @click="accelerate">{{ t('boost.confirm') }}</button>
          <button type="button" class="ghost-button" @click="cancelCleanup">{{ t('boost.cancel') }}</button>
        </div>
        <div class="plan-actions">
          <span class="plan-selection">{{ t('memoryCleanup.smartPlan') }}</span>
          <span v-if="message" class="plan-message" role="status">{{ message }}</span>
          <button type="button" class="boost-button" :disabled="running" :aria-busy="running" @click="accelerate">
            <MdIcon :name="ICON_NAMES.sparkles" :size="16" />
            {{ running ? t('memoryCleanup.cleaning') : t('memoryCleanup.cleanAction') }}
          </button>
        </div>
      </section>
    </div>
  </MdPageShell>
</template>

<style scoped>
@reference "@assets/main.css";

.memory-cleanup-page {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  gap: 14px;
  overflow-y: auto;
  padding-bottom: 8px;
}
.memory-hero {
  display: flex;
  align-items: center;
  gap: 16px;
  border: 1px solid var(--border);
  border-radius: 14px;
  padding: 18px 20px;
  background: linear-gradient(135deg, color-mix(in srgb, var(--control-primary) 8%, var(--card)), var(--card));
}
.hero-icon {
  display: grid;
  width: 52px;
  height: 52px;
  flex: none;
  place-items: center;
  border-radius: 14px;
  background: var(--control-primary);
  color: var(--control-primary-foreground);
}
.hero-copy {
  min-width: 0;
  flex: 1;
}
.hero-title-line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
.hero-title-line h2 {
  margin: 0;
  font-size: 20px;
  font-weight: 600;
}
.hero-copy p {
  margin: 6px 0 0;
  color: var(--muted-foreground);
  font-size: 13px;
  line-height: 1.6;
}
.hero-badge {
  border-radius: 6px;
  padding: 2px 8px;
  background: color-mix(in srgb, var(--success) 14%, transparent);
  color: var(--success-foreground);
  font-size: 11px;
  font-weight: 600;
}
.hero-action {
  display: grid;
  width: 32px;
  height: 32px;
  flex: none;
  place-items: center;
  border: 1px solid var(--control-primary);
  border-radius: 8px;
  background: transparent;
  color: var(--control-primary);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
}
.hero-action.active,
.hero-action:hover {
  background: color-mix(in srgb, var(--control-primary) 12%, transparent);
}
.memory-metrics {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
}
.metric-card {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 4px;
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 14px 16px;
  background: var(--card);
}
.metric-label {
  color: var(--muted-foreground);
  font-size: 12px;
}
.metric-card strong {
  font-size: 22px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.metric-card small {
  overflow: hidden;
  color: var(--muted-foreground);
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.network-value {
  font-size: 14px !important;
  line-height: 1.7;
}
.memory-plan-panel {
  display: flex;
  flex-direction: column;
  gap: 14px;
  border: 1px solid var(--border);
  border-radius: 14px;
  padding: 18px 20px;
  background: var(--card);
}
.plan-description h3 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
}
.plan-description p {
  margin: 4px 0 0;
  color: var(--muted-foreground);
  font-size: 12px;
}
.plan-option {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  border-radius: 10px;
  padding: 12px;
  background: var(--surface-muted-subtle);
  cursor: pointer;
}
.plan-option input {
  margin-top: 2px;
}
.plan-option span {
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.plan-option strong {
  font-size: 13px;
  font-weight: 600;
}
.plan-option small {
  color: var(--muted-foreground);
  font-size: 11px;
  line-height: 1.5;
}
.confirm-bar,
.plan-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
.confirm-bar {
  border-radius: 8px;
  padding: 8px 10px;
  background: color-mix(in srgb, var(--warning) 14%, transparent);
  color: var(--warning-foreground);
  font-size: 12px;
}
.plan-selection {
  color: var(--muted-foreground);
  font-size: 12px;
}
.plan-message {
  flex: 1;
  min-width: 180px;
  color: var(--primary-text);
  font-size: 12px;
}
.boost-button,
.confirm-button,
.ghost-button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border-radius: 8px;
  padding: 7px 14px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}
.boost-button {
  margin-left: auto;
  border: 1px solid var(--control-primary);
  background: var(--control-primary);
  color: var(--control-primary-foreground);
}
.boost-button:disabled {
  opacity: 0.65;
  cursor: progress;
}
.confirm-button {
  border: 1px solid var(--control-primary);
  background: var(--control-primary);
  color: var(--control-primary-foreground);
}
.ghost-button {
  border: 1px solid var(--border);
  background: transparent;
  color: inherit;
}
@media (max-width: 900px) {
  .memory-metrics {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
