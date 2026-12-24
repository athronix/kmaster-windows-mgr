<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { toast } from 'vue-sonner';

import MdPageShell from '@/components/custom/md-page-shell.vue';
import MdSwitch from '@/components/custom/md-switch.vue';
import MdTooltip from '@/components/custom/md-tooltip.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import MdCleanupTabs from '@/layouts/components/md-cleanup-tabs.vue';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import type { ResidentReading } from '@/lib/models/resident/resident';
import type { ApplicationMemory } from '@/lib/models/system-resources/system-resources';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { LinkService } from '@/lib/services/shell/link-service';
import { readWebPanelStatus, setWebPanelEnabled } from '@/lib/services/web-panel/web-panel-service';
import type { WebPanelStatus } from '@/lib/services/web-panel/web-panel-service';
import { cachedMetricValue } from '@/lib/utils/system-resources/metric-reading';
import { estimateMemoryReclaimableBytes } from '@/lib/utils/system-resources/memory-release-estimate';
import { useTrayPanelStore } from '@/stores/tray-panel-store';

import { memoryCleanupRows, type MemoryCleanupRow } from './memory-cleanup-view';

const { t } = useI18n({ useScope: 'global' });
const trayStore = useTrayPanelStore();

const running = ref(false);
const webPanel = ref<WebPanelStatus | null>(null);
const webBusy = ref(false);
const selectedIds = ref<string[]>([]);
const applications = ref<ApplicationMemory[]>([]);
let stopReading: (() => void) | null = null;
let connecting = false;
let disposed = false;

const reading = computed(() => trayStore.reading);
const memoryOverview = computed(
  () => cachedMetricValue(reading.value.memory, reading.value.observedAtMs)?.memory ?? null
);
const memoryPercent = computed(() => formatPercent(memoryOverview.value?.usedPercent ?? null));
const rows = computed(() => memoryCleanupRows(applications.value));
const selectedRows = computed(() => rows.value.filter(row => row.selectable && selectedIds.value.includes(row.id)));
const selectedCount = computed(() => 1 + selectedRows.value.length);
const estimatedBytes = computed(() => {
  const trimEstimate = estimateMemoryReclaimableBytes(memoryOverview.value?.usedBytes ?? null);
  return trimEstimate + selectedRows.value.reduce((total, row) => total + (row.usedBytes ?? 0), 0);
});
const selectionText = computed(() =>
  t('memoryCleanup.selectionSummary', {
    count: selectedCount.value,
    size: ByteSizeService.diskCapacity(estimatedBytes.value),
  })
);

function formatPercent(value: number | null): string {
  return value === null || !Number.isFinite(value) ? '—' : `${Math.round(value)}%`;
}

function formatMemory(bytes: number | null): string {
  return bytes === null ? '—' : ByteSizeService.memory(bytes);
}

function suggestionText(row: MemoryCleanupRow): string {
  if (row.suggestion === 'currentApp') return t('memoryCleanup.suggestions.currentApp');
  if (row.suggestion === 'system') return t('memoryCleanup.suggestions.system');
  if (row.suggestion === 'highBackground') return t('memoryCleanup.suggestions.highBackground');
  return t('memoryCleanup.suggestions.background');
}

function acceptReading(value: ResidentReading) {
  if (disposed) return;
  trayStore.accept(value);
  const apps = value.memoryProcesses.value?.applications;
  if (apps) applications.value = apps;
}

async function refreshApplications() {
  try {
    const value = await ResidentService.reading();
    if (!disposed) acceptReading(value);
  } catch (error) {
    LoggerService.warn('memory_cleanup', 'memory_cleanup_applications_failed', { error });
  }
}

function setSelected(row: MemoryCleanupRow, selected: boolean) {
  if (!row.selectable || running.value) return;
  const ids = new Set(selectedIds.value);
  if (selected) ids.add(row.id);
  else ids.delete(row.id);
  selectedIds.value = [...ids];
}

async function cleanMemory() {
  if (running.value) return;
  running.value = true;
  const apps = selectedRows.value;
  try {
    if (apps.length) {
      await Promise.allSettled(apps.map(app => ResidentService.quitApplication(app.id)));
    }
    const result = await ResidentService.releaseMemory();
    selectedIds.value = [];
    await refreshApplications();
    toast.success(
      t('memoryCleanup.completed', {
        count: 1 + apps.length,
        size: ByteSizeService.diskCapacity(result.observedReductionBytes ?? 0),
      })
    );
  } catch (error) {
    LoggerService.warn('memory_cleanup', 'memory_cleanup_failed', { error });
    toast.error(t('memoryCleanup.failed'));
  } finally {
    running.value = false;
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
  } catch (error) {
    LoggerService.warn('memory_cleanup', 'web_panel_open_failed', { error });
    toast.error(t('boost.result.failed'));
  } finally {
    webBusy.value = false;
  }
}

async function refreshWebPanel() {
  try {
    const status = await readWebPanelStatus();
    if (!disposed) webPanel.value = status;
  } catch {
    if (!disposed) webPanel.value = null;
  }
}

async function connectReading() {
  if (disposed || stopReading || connecting) return;
  connecting = true;
  try {
    const stop = await ResidentService.onReading(value => acceptReading(value));
    if (disposed) stop();
    else stopReading = stop;
  } catch (error) {
    LoggerService.warn('memory_cleanup', 'memory_cleanup_subscribe_failed', { error });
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
  void refreshApplications();
  void refreshWebPanel();
});

onActivated(() => {
  void connectReading();
  void refreshApplications();
});

onDeactivated(disconnectReading);

onBeforeUnmount(() => {
  disposed = true;
  disconnectReading();
});
</script>

<template>
  <MdPageShell class="@container/memory-cleanup" content-mode="workspace" :title="t('navigation.cleanupHub')">
    <template #tabs><MdCleanupTabs /></template>
    <div class="memory-panel">
      <section class="memory-summary">
        <span class="summary-icon" aria-hidden="true">
          <MdIcon :name="ICON_NAMES.memory" :size="26" />
        </span>
        <div class="summary-copy">
          <h2>{{ t('memoryCleanup.usageTitle', { percent: memoryPercent }) }}</h2>
          <p>{{ t('memoryCleanup.description') }}</p>
        </div>
        <div class="summary-actions">
          <span class="summary-badge">{{ t('memoryCleanup.smartBadge') }}</span>
          <MdTooltip :text="t('boost.web')">
            <button
              type="button"
              class="web-panel-button"
              :class="{ active: webPanel?.enabled }"
              :disabled="webBusy"
              :aria-label="t('boost.web')"
              @click="openWebPanel"
            >
              W
            </button>
          </MdTooltip>
        </div>
      </section>

      <div class="process-table">
        <div class="table-head" role="row">
          <span>{{ t('memoryCleanup.columns.processName') }}</span>
          <span>{{ t('memoryCleanup.columns.memoryUsage') }}</span>
          <span>{{ t('memoryCleanup.columns.suggestion') }}</span>
          <span>{{ t('memoryCleanup.columns.cleanSwitch') }}</span>
        </div>
        <div class="table-body">
          <div v-for="row in rows" :key="row.id" class="process-row" role="row">
            <div class="process-name">
              <span class="process-icon" aria-hidden="true">
                <MdIcon :name="ICON_NAMES.process" :size="18" />
              </span>
              <strong>{{ row.name }}</strong>
            </div>
            <span class="process-memory">{{ formatMemory(row.usedBytes) }}</span>
            <span class="process-suggestion">{{ suggestionText(row) }}</span>
            <span class="process-switch">
              <MdSwitch
                v-if="row.selectable"
                :model-value="selectedIds.includes(row.id)"
                :disabled="running"
                :aria-label="row.name"
                @update:model-value="setSelected(row, $event)"
              />
              <span v-else aria-hidden="true">—</span>
            </span>
          </div>
          <div v-if="!rows.length" class="table-empty">{{ t('memoryCleanup.noProcesses') }}</div>
        </div>
        <div class="memory-note">{{ t('memoryCleanup.note') }}</div>
      </div>

      <footer class="memory-footer">
        <span class="selection-text">{{ selectionText }}</span>
        <div class="cleanup-actions">
          <span class="scheme-label">{{ t('memoryCleanup.schemeLabel') }}</span>
          <Select model-value="smart" :disabled="running">
            <SelectTrigger class="scheme-select" :aria-label="t('memoryCleanup.schemeLabel')">
              <SelectValue>{{ t('memoryCleanup.schemeSmart') }}</SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="smart">{{ t('memoryCleanup.schemeSmart') }}</SelectItem>
            </SelectContent>
          </Select>
          <button type="button" class="clean-button" :disabled="running" :aria-busy="running" @click="cleanMemory">
            {{ running ? t('memoryCleanup.cleaning') : t('memoryCleanup.cleanAction') }}
          </button>
        </div>
      </footer>
    </div>
  </MdPageShell>
</template>

<style scoped>
@reference "@assets/main.css";

.memory-panel {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  gap: 0;
  overflow: hidden;
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 0 24px 16px;
  background: var(--card);
  color: var(--card-foreground);
  box-sizing: border-box;
}

.memory-summary {
  display: flex;
  min-height: 104px;
  flex: none;
  align-items: center;
  gap: 16px;
  border-radius: 12px;
  padding: 12px 16px;
  background: color-mix(in srgb, var(--control-primary) 7%, var(--card));
  box-sizing: border-box;
}

.summary-icon {
  display: inline-grid;
  width: 48px;
  height: 48px;
  flex: none;
  place-items: center;
  border-radius: 13px;
  background: var(--control-primary);
  color: var(--primary-foreground);
}

.summary-copy {
  min-width: 0;
  flex: 1;
  padding: 6px 0;
}

.summary-copy h2 {
  margin: 0;
  font-size: 20px;
  font-weight: 600;
  line-height: 28px;
}

.summary-copy p {
  margin: 5px 0 0;
  color: var(--muted-foreground);
  font-size: 13px;
  line-height: 22px;
}

.summary-actions {
  display: flex;
  flex: none;
  align-items: center;
  gap: 8px;
}

.summary-badge {
  border-radius: 5px;
  padding: 2px 13px;
  background: color-mix(in srgb, var(--success) 16%, var(--card));
  color: var(--success-foreground);
  font-size: 12px;
  font-weight: 500;
  line-height: 20px;
  white-space: nowrap;
}

.web-panel-button {
  display: inline-grid;
  width: 26px;
  height: 26px;
  place-items: center;
  border: 1px solid color-mix(in srgb, var(--control-primary) 34%, var(--border));
  border-radius: 6px;
  padding: 0;
  background: transparent;
  color: var(--control-primary);
  font-size: 11px;
  font-weight: 700;
  cursor: pointer;
}

.web-panel-button:hover:not(:disabled),
.web-panel-button.active {
  background: color-mix(in srgb, var(--control-primary) 10%, transparent);
}

.web-panel-button:disabled {
  cursor: progress;
  opacity: 0.65;
}

.process-table {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  margin-top: 1px;
  overflow-y: auto;
}

.table-head,
.process-row {
  display: grid;
  grid-template-columns: minmax(200px, 336fr) minmax(100px, 164fr) minmax(160px, 332fr) minmax(88px, 88fr);
  align-items: center;
  padding: 0 16px;
  box-sizing: border-box;
}

.table-head {
  min-height: 44px;
  flex: none;
  border-radius: 7px;
  background: color-mix(in srgb, var(--control-primary) 4%, var(--card));
  color: var(--muted-foreground);
  font-size: 14px;
}

.process-row {
  min-height: 88px;
  flex: none;
  border-bottom: 1px solid var(--border);
  font-size: 14px;
}

.process-name {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 12px;
}

.process-name strong {
  overflow: hidden;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.process-icon {
  display: inline-grid;
  width: 32px;
  height: 32px;
  flex: none;
  place-items: center;
  border-radius: 9px;
  background: var(--surface-primary-subtle);
  color: var(--control-primary);
}

.process-memory,
.process-suggestion {
  overflow: hidden;
  color: var(--muted-foreground);
  font-variant-numeric: tabular-nums;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.process-switch {
  display: flex;
  align-items: center;
  color: var(--muted-foreground);
}

.table-empty {
  display: grid;
  min-height: 200px;
  flex: 1;
  place-items: center;
  color: var(--muted-foreground);
  font-size: 13px;
}

.memory-note {
  display: flex;
  min-height: 48px;
  flex: none;
  align-items: center;
  border-radius: 6px;
  padding: 0 16px;
  background: color-mix(in srgb, var(--control-primary) 4%, var(--card));
  color: var(--muted-foreground);
  font-size: 13px;
}

.memory-footer {
  display: flex;
  min-height: 72px;
  flex: none;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding-top: 12px;
}

.selection-text {
  color: var(--muted-foreground);
  font-size: 14px;
  font-variant-numeric: tabular-nums;
}

.cleanup-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.scheme-label {
  color: var(--muted-foreground);
  font-size: 14px;
  white-space: nowrap;
}

.scheme-select {
  width: 238px;
  height: 36px;
}

.clean-button {
  min-width: 112px;
  height: 36px;
  border: 0;
  border-radius: 6px;
  padding: 0 18px;
  background: var(--control-primary);
  color: var(--control-primary-foreground);
  font: inherit;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: filter 140ms ease;
}

.clean-button:hover:not(:disabled) {
  filter: brightness(1.05);
}

.clean-button:disabled {
  cursor: progress;
  opacity: 0.68;
}

.clean-button:focus-visible,
.web-panel-button:focus-visible {
  outline: 2px solid var(--ring);
  outline-offset: 2px;
}

@container (max-width: 720px) {
  .table-head,
  .process-row {
    grid-template-columns: minmax(150px, 1.4fr) minmax(80px, 0.7fr) minmax(120px, 1.2fr) 64px;
  }

  .memory-footer {
    align-items: flex-start;
    flex-direction: column;
  }

  .cleanup-actions {
    width: 100%;
    flex-wrap: wrap;
  }
}

@container (max-width: 520px) {
  .table-head {
    display: none;
  }

  .process-row {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 6px 12px;
    padding-block: 12px;
  }

  .process-suggestion {
    grid-column: 1 / 2;
  }

  .process-switch {
    grid-column: 2 / 3;
    grid-row: 1 / 3;
    justify-content: flex-end;
  }
}
</style>
