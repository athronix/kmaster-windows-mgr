<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';

import rocketGif from '@/assets/images/boost-ball-rocket.gif';
import MdBoostShieldIcon from '@/components/icons/md-boost-shield-icon.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import type { MemoryReleaseResult } from '@/lib/models/resident/resident';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { PreferenceStorageService } from '@/lib/services/settings/preference-storage-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { BoostBallService } from '@/lib/services/boost/boost-ball-service';
import { cachedMetricValue } from '@/lib/utils/system-resources/metric-reading';
import { useAppStore } from '@/stores/app-store';
import { useTrayPanelStore } from '@/stores/tray-panel-store';

const { t } = useI18n({ useScope: 'global' });
const appStore = useAppStore();
const trayStore = useTrayPanelStore();

const memoryRunning = ref(false);
const memoryResult = ref<MemoryReleaseResult | null>(null);
const showMemoryToast = ref(false);
let memoryToastTimer: ReturnType<typeof setTimeout> | undefined;
let stopReading: (() => void) | null = null;
let stopMenuAction: (() => void) | null = null;
let disposed = false;
let dragOrigin: { x: number; y: number } | null = null;

const reading = computed(() => trayStore.reading);
const memoryPercent = computed(() => {
  const memory = cachedMetricValue(reading.value.memory, reading.value.observedAtMs)?.memory;
  return memory ? Math.min(100, Math.max(0, Math.round(memory.usedPercent))) : 0;
});
const cpuPercent = computed(() => {
  const value = cachedMetricValue(reading.value.cpu, reading.value.observedAtMs)?.usedPercent;
  return typeof value === 'number' && Number.isFinite(value) ? Math.round(value) : null;
});
const cpuTemperature = computed(() => {
  const value = cachedMetricValue(reading.value.cpuTemperature, reading.value.observedAtMs)?.celsius;
  return typeof value === 'number' && Number.isFinite(value) ? Math.round(value) : null;
});
const networkRates = computed(() => {
  const value = cachedMetricValue(reading.value.network, reading.value.observedAtMs);
  return {
    download: rateParts(value?.receivedBytesPerSecond ?? null),
    upload: rateParts(value?.transmittedBytesPerSecond ?? null),
  };
});
const running = computed(() => memoryRunning.value);
const toasting = computed(() => memoryRunning.value || showMemoryToast.value);
const formattedFreedMemory = computed(() =>
  ByteSizeService.diskCapacity(memoryResult.value?.observedReductionBytes ?? 0)
);
const memoryCompleted = computed(() => memoryResult.value?.status === 'completed');

function rateParts(bytesPerSecond: number | null): { value: string; unit: string } {
  if (bytesPerSecond === null || !Number.isFinite(bytesPerSecond) || bytesPerSecond < 0) {
    return { value: '0.0', unit: 'K/s' };
  }
  const kilobytes = bytesPerSecond / 1024;
  if (kilobytes >= 1024) {
    const megabytes = kilobytes / 1024;
    return { value: megabytes >= 100 ? megabytes.toFixed(0) : megabytes.toFixed(1), unit: 'M/s' };
  }
  return { value: kilobytes >= 100 ? kilobytes.toFixed(0) : kilobytes.toFixed(1), unit: 'K/s' };
}

async function boostMemory() {
  if (memoryRunning.value) return;
  memoryRunning.value = true;
  memoryResult.value = null;
  showMemoryToast.value = false;
  if (memoryToastTimer) {
    clearTimeout(memoryToastTimer);
    memoryToastTimer = undefined;
  }
  try {
    const result = await ResidentService.releaseMemory();
    memoryResult.value = result;
    showMemoryToast.value = true;
    void trayStore.load();
    memoryToastTimer = setTimeout(() => {
      showMemoryToast.value = false;
      memoryToastTimer = undefined;
    }, 5000);
  } catch (error) {
    LoggerService.warn('boost-ball', 'memory_boost_failed', { error });
    memoryResult.value = { schemaVersion: 1, status: 'failed', observedReductionBytes: null };
    showMemoryToast.value = true;
    memoryToastTimer = setTimeout(() => {
      showMemoryToast.value = false;
      memoryToastTimer = undefined;
    }, 5000);
  } finally {
    memoryRunning.value = false;
  }
}

function beginDragCandidate(event: PointerEvent) {
  if (event.button !== 0) return;
  dragOrigin = { x: event.screenX, y: event.screenY };
}

function trackDrag(event: PointerEvent) {
  if (!dragOrigin || (event.buttons & 1) === 0) return;
  if (Math.hypot(event.screenX - dragOrigin.x, event.screenY - dragOrigin.y) < 4) return;
  dragOrigin = null;
  void BoostBallService.startDrag().catch((error: unknown) =>
    LoggerService.warn('boost-ball', 'drag_failed', { error })
  );
}

function endDragCandidate() {
  dragOrigin = null;
}

function openMain() {
  void BoostBallService.setExpanded(false).catch(() => undefined);
  void BoostBallService.openMain().catch(error => LoggerService.warn('boost-ball', 'open_main_failed', { error }));
}

function showMenu() {
  dragOrigin = null;
  void BoostBallService.showMenu().catch(error => LoggerService.warn('boost-ball', 'menu_failed', { error }));
}

async function hideBall() {
  const settings = { ...appStore.settings, hideFloatingBoostBall: true };
  appStore.saveSettings(settings);
  try {
    await PreferenceStorageService.saveSettings(appStore.settings);
    await BoostBallService.notifySettingsChanged();
  } catch (error) {
    LoggerService.warn('boost-ball', 'settings_sync_failed', { error });
  }
  await BoostBallService.setVisible(false).catch(error => LoggerService.warn('boost-ball', 'hide_failed', { error }));
}

async function connectReading() {
  if (disposed || stopReading) return;
  try {
    const stop = await ResidentService.onReading(value => {
      if (!disposed) trayStore.accept(value);
    });
    if (disposed) stop();
    else stopReading = stop;
  } catch (error) {
    LoggerService.warn('boost-ball', 'subscribe_failed', { error });
  }
}

async function connectMenuActions() {
  if (disposed || stopMenuAction) return;
  try {
    const stop = await BoostBallService.onMenuAction(action => {
      if (action === 'hide') void hideBall();
    });
    if (disposed) stop();
    else stopMenuAction = stop;
  } catch (error) {
    LoggerService.warn('boost-ball', 'menu_subscribe_failed', { error });
  }
}

watch(
  toasting,
  expanded => {
    void BoostBallService.setExpanded(expanded).catch(error =>
      LoggerService.warn('boost-ball', 'layout_expand_failed', { error })
    );
  },
  { immediate: true }
);

onMounted(() => {
  void connectReading();
  void connectMenuActions();
  void trayStore.load();
  window.addEventListener('pointermove', trackDrag);
  window.addEventListener('pointerup', endDragCandidate);
  window.addEventListener('pointercancel', endDragCandidate);
});

onBeforeUnmount(() => {
  disposed = true;
  stopReading?.();
  stopReading = null;
  stopMenuAction?.();
  stopMenuAction = null;
  if (memoryToastTimer) clearTimeout(memoryToastTimer);
  window.removeEventListener('pointermove', trackDrag);
  window.removeEventListener('pointerup', endDragCandidate);
  window.removeEventListener('pointercancel', endDragCandidate);
  void BoostBallService.setExpanded(false).catch(() => undefined);
});
</script>

<template>
  <main class="boost-ball-shell" :class="{ expanded: toasting }" :aria-label="t('boostBall.title')">
    <div class="toast-anchor" aria-live="polite">
      <transition name="toast-fade">
        <section v-if="toasting" class="boost-toast" role="status">
          <template v-if="running">
            <strong>{{ t('boostBall.runningToast') }}</strong>
            <p>{{ t('boostBall.runningDetail') }}</p>
          </template>
          <template v-else-if="memoryResult">
            <strong>
              {{
                memoryCompleted
                  ? t('boostBall.completedToast', { size: formattedFreedMemory })
                  : t('boostBall.failedToast')
              }}
            </strong>
            <p>{{ t('boostBall.completedDetail') }}</p>
            <button type="button" class="toast-link" @click="openMain">
              {{ t('boostBall.openMain') }}
              <MdIcon :name="ICON_NAMES.chevronRight" :size="12" />
            </button>
          </template>
        </section>
      </transition>
    </div>

    <button
      type="button"
      class="boost-ball"
      :class="{ running }"
      :aria-label="running ? t('boostBall.boosting') : t('boostBall.title')"
      :aria-busy="running"
      @pointerdown="beginDragCandidate"
      @contextmenu.prevent="showMenu"
    >
      <span class="shield-drag" aria-hidden="true">
        <MdBoostShieldIcon :size="24" />
      </span>

      <span
        class="memory-ring"
        :style="{ '--memory-percent': memoryPercent }"
        :aria-label="t('boostBall.memoryOnlyHint')"
        @dblclick.stop="boostMemory"
      >
        <template v-if="!running">
          <strong class="memory-value">{{ memoryPercent }}</strong>
          <span class="memory-percent">%</span>
        </template>
        <img v-else class="rocket-gif" :src="rocketGif" alt="" draggable="false" />
      </span>

      <span class="rate rate--download" aria-hidden="true">
        <span class="rate-arrow"><MdIcon :name="ICON_NAMES.arrowDown" :size="14" /></span>
        <strong class="rate-value">{{ networkRates.download.value }}</strong>
        <span class="rate-unit">{{ networkRates.download.unit }}</span>
      </span>
      <span class="rate rate--upload" aria-hidden="true">
        <span class="rate-arrow"><MdIcon :name="ICON_NAMES.arrowUp" :size="14" /></span>
        <strong class="rate-value">{{ networkRates.upload.value }}</strong>
        <span class="rate-unit">{{ networkRates.upload.unit }}</span>
      </span>

      <span class="divider" aria-hidden="true" />
      <span class="cpu-badge" aria-hidden="true">CPU</span>
      <span class="cpu-row" aria-hidden="true">
        <strong>{{ cpuPercent === null ? '—' : cpuPercent }}</strong>
        <span class="unit">%</span>
      </span>
      <span class="temperature-row" aria-hidden="true">
        <strong>{{ cpuTemperature === null ? '—' : cpuTemperature }}</strong>
        <span class="unit">°C</span>
      </span>
    </button>
  </main>
</template>

<style scoped>
@reference "@assets/main.css";

:global(html.boost-ball-document),
:global(html.boost-ball-document body),
:global(html.boost-ball-document #app) {
  width: 100%;
  height: 100%;
  min-width: 0;
  margin: 0;
  overflow: hidden;
  background: transparent;
}

.boost-ball-shell {
  position: relative;
  display: flex;
  width: 100%;
  height: 100%;
  align-items: center;
  justify-content: flex-end;
  overflow: hidden;
  background: transparent;
  font-family: inherit;
  user-select: none;
}

.toast-anchor {
  position: absolute;
  top: 84px;
  right: 72px;
  width: 252px;
  pointer-events: none;
}

.boost-toast {
  display: flex;
  flex-direction: column;
  gap: 6px;
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 14px 16px;
  background: var(--card);
  color: var(--card-foreground);
  box-shadow: 0 8px 24px var(--shadow-subtle);
  pointer-events: auto;
  box-sizing: border-box;
}

.boost-toast strong {
  font-size: 14px;
  font-weight: 600;
  line-height: 20px;
}

.boost-toast p {
  margin: 0;
  color: var(--muted-foreground);
  font-size: 12px;
  line-height: 18px;
}

.toast-link {
  display: inline-flex;
  width: fit-content;
  align-items: center;
  gap: 2px;
  border: 0;
  padding: 0;
  background: transparent;
  color: var(--control-primary);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}

.toast-fade-enter-active,
.toast-fade-leave-active {
  transition: opacity 160ms ease;
}

.toast-fade-enter-from,
.toast-fade-leave-to {
  opacity: 0;
}

.boost-ball {
  position: relative;
  display: block;
  width: 56px;
  height: 280px;
  flex: none;
  border: 0;
  border-radius: 11px 11px 28px 28px;
  padding: 0;
  background: linear-gradient(
    180deg,
    var(--boost-ball-surface-top) 0%,
    var(--boost-ball-surface-mid) 50%,
    var(--boost-ball-surface-bottom) 100%
  );
  box-shadow: 0 4px 12px var(--boost-ball-shadow);
  color: var(--boost-ball-text);
  cursor: grab;
  transition: filter 140ms ease;
}

.boost-ball:hover {
  filter: brightness(1.04);
}

.boost-ball:active {
  cursor: grabbing;
}

.boost-ball:focus-visible {
  outline: 2px solid var(--ring);
  outline-offset: 2px;
}

.shield-drag {
  position: absolute;
  top: 11px;
  left: 16px;
  display: grid;
  width: 24px;
  height: 26px;
  place-items: center;
  color: var(--boost-ball-shield);
  pointer-events: none;
}

.memory-ring {
  position: absolute;
  top: 51px;
  left: 3px;
  display: grid;
  width: 50px;
  height: 50px;
  place-items: center;
  overflow: visible;
  border: 1.6px solid var(--boost-ball-ring-track);
  border-radius: 50%;
  background: conic-gradient(
    var(--boost-ball-ring-arc) calc(var(--memory-percent, 0) * 1%),
    var(--boost-ball-ring-core) 0
  );
  box-sizing: border-box;
}

.rocket-gif {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 56px;
  height: 56px;
  transform: translate(-50%, -50%);
  object-fit: cover;
  pointer-events: none;
}

.memory-value {
  position: absolute;
  top: 10px;
  left: 8px;
  width: 25px;
  color: var(--boost-ball-text);
  font-size: 22px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  line-height: 28px;
  text-align: right;
}

.memory-percent {
  position: absolute;
  top: 19px;
  left: 33px;
  color: var(--boost-ball-text-soft);
  font-size: 10px;
  font-weight: 600;
  line-height: 15px;
}

.rate {
  position: absolute;
  left: 0;
  width: 56px;
  height: 34px;
}

.rate--download {
  top: 111px;
}

.rate--upload {
  top: 152px;
}

.rate-arrow {
  position: absolute;
  top: 3px;
  left: 4px;
  display: grid;
  width: 15px;
  height: 19px;
  place-items: center;
}

.rate--download .rate-arrow {
  color: var(--boost-ball-download);
}

.rate--upload .rate-arrow {
  color: var(--boost-ball-upload);
}

.rate-value {
  position: absolute;
  top: 0;
  right: 6px;
  width: 36px;
  color: var(--boost-ball-text);
  font-size: 15px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  line-height: 20px;
  text-align: center;
}

.rate-unit {
  position: absolute;
  top: 18px;
  right: 6px;
  width: 36px;
  color: var(--boost-ball-text-dim);
  font-size: 10px;
  font-weight: 500;
  line-height: 14px;
  text-align: center;
}

.divider {
  position: absolute;
  bottom: 85px;
  left: 11px;
  width: 34px;
  height: 1px;
  background: var(--boost-ball-divider);
}

.cpu-badge {
  position: absolute;
  bottom: 63px;
  left: 11px;
  width: 34px;
  height: 16px;
  border-radius: 5px;
  background: var(--boost-ball-cpu-surface);
  color: var(--boost-ball-cpu-text);
  font-size: 11px;
  font-weight: 600;
  line-height: 16px;
  text-align: center;
}

.cpu-row,
.temperature-row {
  position: absolute;
  left: 0;
  display: inline-flex;
  width: 56px;
  align-items: baseline;
  justify-content: center;
  gap: 1px;
  font-variant-numeric: tabular-nums;
}

.cpu-row {
  bottom: 36px;
}

.temperature-row {
  bottom: 12px;
}

.cpu-row strong {
  font-size: 17px;
  font-weight: 600;
  line-height: 24px;
}

.temperature-row strong {
  font-size: 16px;
  font-weight: 600;
  line-height: 24px;
}

.cpu-row .unit {
  color: var(--boost-ball-text-soft);
  font-size: 11px;
  font-weight: 600;
  line-height: 19px;
}

.temperature-row .unit {
  color: var(--boost-ball-text-soft);
  font-size: 11px;
  font-weight: 500;
  line-height: 17px;
}
</style>
