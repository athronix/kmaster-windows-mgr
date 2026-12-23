<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { readBoostSnapshot, runBoost } from '@/lib/services/boost/boost-service';
import type { BoostLevel, BoostMonitorSnapshot } from '@/lib/services/boost/boost-service';
import { LinkService } from '@/lib/services/shell/link-service';
import { readWebPanelStatus, setWebPanelEnabled } from '@/lib/services/web-panel/web-panel-service';
import type { WebPanelStatus } from '@/lib/services/web-panel/web-panel-service';
import MdTooltip from '@/components/custom/md-tooltip.vue';

const { t } = useI18n({ useScope: 'global' });
const snapshot = ref<BoostMonitorSnapshot | null>(null);
const running = ref(false);
const message = ref('');
const advancedCleanup = ref(false);
const confirmingCleanup = ref(false);
const webPanel = ref<WebPanelStatus | null>(null);
const webBusy = ref(false);
const launching = ref(false);
let timer: ReturnType<typeof setInterval> | null = null;
let launchTimer: ReturnType<typeof setTimeout> | null = null;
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

async function openWebPanel(): Promise<void> {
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

function playLaunchAnimation(): void {
  launching.value = true;
  if (launchTimer) clearTimeout(launchTimer);
  launchTimer = window.setTimeout(() => {
    if (!running.value) launching.value = false;
  }, 1150);
}

function toggleAdvancedCleanup(): void {
  confirmingCleanup.value = false;
}

async function accelerate(): Promise<void> {
  if (running.value) return;
  playLaunchAnimation();
  if (advancedCleanup.value && !confirmingCleanup.value) {
    confirmingCleanup.value = true;
    return;
  }
  confirmingCleanup.value = false;
  running.value = true;
  launching.value = true;
  message.value = '';
  try {
    const outcome = await runBoost({ memoryRelease: true, processCleanup: advancedCleanup.value });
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
    if (launchTimer) clearTimeout(launchTimer);
    launchTimer = window.setTimeout(() => {
      if (!disposed) launching.value = false;
    }, 450);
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
  if (launchTimer) clearTimeout(launchTimer);
});
</script>

<template>
  <section class="boost-strip" :aria-label="t('boost.title')">
    <div class="boost-metrics">
      <MdTooltip :text="levelText(snapshot?.cpuLevel ?? 'unknown')">
        <div class="metric" :class="`level-${snapshot?.cpuLevel ?? 'unknown'}`">
          <span class="metric-label">{{ t('boost.cpu') }}</span>
          <span class="metric-value">{{ formatPercent(snapshot?.cpuPercent ?? null) }}</span>
        </div>
      </MdTooltip>
      <MdTooltip :text="levelText(snapshot?.memoryLevel ?? 'unknown')">
        <div class="metric" :class="`level-${snapshot?.memoryLevel ?? 'unknown'}`">
          <span class="metric-label">{{ t('boost.memory') }}</span>
          <span class="metric-value">{{ formatPercent(snapshot?.memoryPercent ?? null) }}</span>
        </div>
      </MdTooltip>
      <MdTooltip :text="levelText(snapshot?.systemDiskLevel ?? 'unknown')">
        <div class="metric" :class="`level-${snapshot?.systemDiskLevel ?? 'unknown'}`">
          <span class="metric-label">{{ t('boost.disk') }}</span>
          <span class="metric-value">{{ formatPercent(snapshot?.systemDiskPercent ?? null) }}</span>
        </div>
      </MdTooltip>
    </div>
    <MdTooltip :text="t('boost.action')">
      <button
        type="button"
        class="boost-action"
        :class="{ launching }"
        :disabled="running || confirmingCleanup"
        :aria-busy="running"
        :aria-label="t('boost.action')"
        @click="accelerate"
      >
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <path
            fill="currentColor"
            d="M21 16v-2l-8-5V3.5A1.5 1.5 0 0 0 11.5 2A1.5 1.5 0 0 0 10 3.5V9l-8 5v2l8-2.5V19l-2 1.5V22l3.5-1l3.5 1v-1.5L13 19v-5.5z"
          />
        </svg>
      </button>
    </MdTooltip>
    <MdTooltip :text="t('boost.web')">
      <button
        type="button"
        class="web-action"
        :class="{ active: webPanel?.enabled }"
        :disabled="webBusy"
        :aria-label="t('boost.web')"
        @click="openWebPanel"
      >
        W
      </button>
    </MdTooltip>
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
  <p v-if="webPanel?.enabled && webPanel.accessUrl" class="boost-message web">{{ webPanel.accessUrl }}</p>
  <p v-if="message" class="boost-message" role="status" aria-live="polite">{{ message }}</p>
</template>

<style scoped>
.boost-strip {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px;
  border-radius: 8px;
  background: var(--sidebar-accent);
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
  border-bottom: 3px solid var(--muted-foreground);
  background: var(--background);
  font-size: 11px;
  line-height: 1.2;
}
.metric.level-green {
  border-bottom-color: var(--success);
  color: var(--success-foreground);
}
.metric.level-yellow {
  border-bottom-color: var(--warning);
  color: var(--warning-foreground);
}
.metric.level-red {
  border-bottom-color: var(--destructive);
  color: var(--destructive-text);
}
.metric-label {
  color: var(--muted-foreground);
}
.metric-value {
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.boost-action {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  flex: none;
  border: none;
  border-radius: 50%;
  background: var(--primary);
  color: var(--primary-foreground);
  cursor: pointer;
  transition:
    transform 0.15s ease,
    background 0.15s ease;
}
.boost-action:hover:not(:disabled) {
  transform: translateY(-1px);
}
.boost-action:disabled {
  opacity: 0.6;
  cursor: progress;
}
.boost-action svg {
  position: relative;
  z-index: 1;
}
.boost-action.launching {
  animation: boost-launch-ring 1.15s ease-out infinite;
}
.boost-action.launching svg {
  animation: boost-plane-launch 1.15s ease-in-out infinite;
}
@keyframes boost-plane-launch {
  0% {
    transform: translate(0, 0) rotate(0deg);
    opacity: 1;
  }
  18% {
    transform: translate(-2px, 2px) rotate(-12deg) scale(0.94);
    opacity: 1;
  }
  55% {
    transform: translate(7px, -7px) rotate(-38deg) scale(0.72);
    opacity: 0.65;
  }
  78%,
  100% {
    transform: translate(15px, -15px) rotate(-45deg) scale(0.2);
    opacity: 0;
  }
}
@keyframes boost-launch-ring {
  0% {
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--primary) 60%, transparent);
  }
  70% {
    box-shadow: 0 0 0 10px color-mix(in srgb, var(--primary) 0%, transparent);
  }
  100% {
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--primary) 0%, transparent);
  }
}
@media (prefers-reduced-motion: reduce) {
  .boost-action.launching,
  .boost-action.launching svg {
    animation: none;
  }
}
.web-action {
  width: 26px;
  height: 26px;
  flex: none;
  border: 1px solid var(--primary);
  border-radius: 6px;
  background: transparent;
  color: var(--primary-text);
  font-size: 11px;
  font-weight: 700;
  cursor: pointer;
}
.web-action.active {
  background: var(--primary);
  color: var(--primary-foreground);
}
.boost-advanced {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  margin: 4px 4px 0;
  font-size: 11px;
  line-height: 1.4;
  color: var(--muted-foreground);
  cursor: pointer;
}
.boost-advanced input {
  flex: none;
  margin: 2px 0 0;
}
.boost-confirm {
  margin: 4px 4px 0;
  padding: 6px;
  border-radius: 6px;
  background: var(--background);
  font-size: 11px;
  line-height: 1.4;
  color: var(--foreground);
}
.boost-confirm-actions {
  display: flex;
  gap: 6px;
  margin-top: 6px;
}
.boost-confirm-actions button {
  border: 1px solid var(--border);
  border-radius: 4px;
  background: transparent;
  color: inherit;
  font-size: 11px;
  padding: 2px 6px;
  cursor: pointer;
}
.boost-confirm-actions button.confirm {
  border-color: var(--primary);
  background: var(--primary);
  color: var(--primary-foreground);
}
.boost-message.web {
  word-break: break-all;
  user-select: all;
}
.boost-message {
  margin: 4px 8px 0;
  font-size: 11px;
  color: var(--muted-foreground);
}
</style>
