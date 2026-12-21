<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { readBoostSnapshot, runBoost } from '@/lib/services/boost/boost-service';
import type { BoostLevel, BoostMonitorSnapshot } from '@/lib/services/boost/boost-service';
import { readWebPanelStatus, setWebPanelEnabled } from '@/lib/services/web-panel/web-panel-service';
import type { WebPanelStatus } from '@/lib/services/web-panel/web-panel-service';

const { t } = useI18n({ useScope: 'global' });
const snapshot = ref<BoostMonitorSnapshot | null>(null);
const running = ref(false);
const message = ref('');
const advancedCleanup = ref(false);
const confirmingCleanup = ref(false);
const webPanel = ref<WebPanelStatus | null>(null);
const webBusy = ref(false);
let timer: ReturnType<typeof setInterval> | null = null;
let disposed = false;

function formatPercent(value: number | null): string {
  return value === null || !Number.isFinite(value) ? '--' : `${Math.round(value)}%`;
}

function levelText(level: BoostLevel): string {
  return t(`boost.level.${level}`);
}

async function refresh(): Promise<void> {
  try {
    const next = await readBoostSnapshot();
    if (!disposed) snapshot.value = next;
  } catch {
    if (!disposed) snapshot.value = null;
  }
}

async function refreshWebPanel(): Promise<void> {
  try {
    const next = await readWebPanelStatus();
    if (!disposed) webPanel.value = next;
  } catch {
    if (!disposed) webPanel.value = null;
  }
}

async function toggleWebPanel(): Promise<void> {
  if (webBusy.value) return;
  webBusy.value = true;
  try {
    const next = !(webPanel.value?.enabled ?? false);
    webPanel.value = await setWebPanelEnabled(next, next);
  } catch {
    message.value = t('boost.result.failed');
  } finally {
    webBusy.value = false;
  }
}

function toggleAdvancedCleanup(): void {
  confirmingCleanup.value = false;
}

async function accelerate(): Promise<void> {
  if (running.value) return;
  if (advancedCleanup.value && !confirmingCleanup.value) {
    confirmingCleanup.value = true;
    return;
  }
  confirmingCleanup.value = false;
  running.value = true;
  message.value = '';
  try {
    const outcome = await runBoost({ memoryRelease: true, processCleanup: advancedCleanup.value });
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

function cancelCleanup(): void {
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
  <section class="boost-strip" :aria-label="t('boost.title')">
    <div class="boost-metrics">
      <div class="metric" :class="`level-${snapshot?.cpuLevel ?? 'unknown'}`" :title="levelText(snapshot?.cpuLevel ?? 'unknown')">
        <span class="metric-label">{{ t('boost.cpu') }}</span>
        <span class="metric-value">{{ formatPercent(snapshot?.cpuPercent ?? null) }}</span>
      </div>
      <div class="metric" :class="`level-${snapshot?.memoryLevel ?? 'unknown'}`" :title="levelText(snapshot?.memoryLevel ?? 'unknown')">
        <span class="metric-label">{{ t('boost.memory') }}</span>
        <span class="metric-value">{{ formatPercent(snapshot?.memoryPercent ?? null) }}</span>
      </div>
      <div class="metric" :class="`level-${snapshot?.systemDiskLevel ?? 'unknown'}`" :title="levelText(snapshot?.systemDiskLevel ?? 'unknown')">
        <span class="metric-label">{{ t('boost.disk') }}</span>
        <span class="metric-value">{{ formatPercent(snapshot?.systemDiskPercent ?? null) }}</span>
      </div>
    </div>
    <button
      type="button"
      class="boost-action"
      :disabled="running || confirmingCleanup"
      :aria-busy="running"
      :title="t('boost.action')"
      :aria-label="t('boost.action')"
      @click="accelerate"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
        <path fill="currentColor" d="M21 16v-2l-8-5V3.5A1.5 1.5 0 0 0 11.5 2A1.5 1.5 0 0 0 10 3.5V9l-8 5v2l8-2.5V19l-2 1.5V22l3.5-1l3.5 1v-1.5L13 19v-5.5z" />
      </svg>
    </button>
    <button
      type="button"
      class="web-action"
      :class="{ active: webPanel?.enabled }"
      :disabled="webBusy"
      :title="t('boost.web')"
      :aria-label="t('boost.web')"
      @click="toggleWebPanel"
    >W</button>
  </section>
  <label class="boost-advanced">
    <input v-model="advancedCleanup" type="checkbox" :disabled="running" @change="toggleAdvancedCleanup" />
    <span>{{ t('boost.advanced') }}</span>
  </label>
  <div v-if="confirmingCleanup" class="boost-confirm" role="alertdialog">
    <span>{{ t('boost.cleanupWarning') }}</span>
    <div class="boost-confirm-actions">
      <button type="button" class="confirm" @click="accelerate">{{ t('boost.confirm') }}</button>
      <button type="button" @click="cancelCleanup">{{ t('boost.cancel') }}</button>
    </div>
  </div>
  <p v-if="webPanel?.enabled && webPanel.accessUrl" class="boost-message web">{{ webPanel.accessUrl }} · {{ webPanel.token }}</p>
  <p v-if="message" class="boost-message" role="status" aria-live="polite">{{ message }}</p>
</template>

<style scoped>
.boost-strip {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px;
  border-radius: 8px;
  background: var(--sidebar-accent, #e6eeff);
}
.boost-metrics {
  display: flex;
  flex: 1;
  gap: 6px;
}
.metric {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  padding: 4px 2px;
  border-radius: 6px;
  border-bottom: 3px solid var(--muted-foreground, #999);
  background: var(--background, #fff);
  font-size: 11px;
  line-height: 1.2;
}
.metric.level-green { border-bottom-color: #22a06b; color: #16794f; }
.metric.level-yellow { border-bottom-color: #e2a400; color: #9a6b00; }
.metric.level-red { border-bottom-color: #d93025; color: #b3261e; }
.metric-label { color: var(--muted-foreground, #777); }
.metric-value { font-weight: 600; font-variant-numeric: tabular-nums; }
.boost-action {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  flex: none;
  border: none;
  border-radius: 50%;
  background: var(--primary, #3871ff);
  color: #fff;
  cursor: pointer;
  transition: transform 0.15s ease, background 0.15s ease;
}
.boost-action:hover:not(:disabled) { transform: translateY(-1px); }
.boost-action:disabled { opacity: 0.6; cursor: progress; }
.web-action {
  width: 26px;
  height: 26px;
  flex: none;
  border: 1px solid var(--primary, #3871ff);
  border-radius: 6px;
  background: transparent;
  color: var(--primary, #3871ff);
  font-size: 11px;
  font-weight: 700;
  cursor: pointer;
}
.web-action.active { background: var(--primary, #3871ff); color: #fff; }
.boost-advanced {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  margin: 4px 4px 0;
  font-size: 11px;
  line-height: 1.4;
  color: var(--muted-foreground, #777);
  cursor: pointer;
}
.boost-advanced input { flex: none; margin: 2px 0 0; }
.boost-confirm {
  margin: 4px 4px 0;
  padding: 6px;
  border-radius: 6px;
  background: var(--background, #fff);
  font-size: 11px;
  line-height: 1.4;
  color: var(--foreground, #333);
}
.boost-confirm-actions { display: flex; gap: 6px; margin-top: 6px; }
.boost-confirm-actions button {
  border: 1px solid var(--border, #dcdfe6);
  border-radius: 4px;
  background: transparent;
  color: inherit;
  font-size: 11px;
  padding: 2px 6px;
  cursor: pointer;
}
.boost-confirm-actions button.confirm {
  border-color: var(--primary, #3871ff);
  background: var(--primary, #3871ff);
  color: #fff;
}
.boost-message.web { word-break: break-all; user-select: all; }
.boost-message { margin: 4px 8px 0; font-size: 11px; color: var(--muted-foreground, #777); }
</style>
