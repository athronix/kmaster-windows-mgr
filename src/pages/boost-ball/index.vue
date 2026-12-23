<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdIcon from '@/components/icons/md-icon.vue';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { readBoostSnapshot, runBoost, type BoostMonitorSnapshot } from '@/lib/services/boost/boost-service';
import { BoostBallService } from '@/lib/services/boost/boost-ball-service';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';

const { t } = useI18n({ useScope: 'global' });
const snapshot = ref<BoostMonitorSnapshot | null>(null);
const running = ref(false);
const message = ref('');
let timer: ReturnType<typeof setInterval> | undefined;
let messageTimer: ReturnType<typeof setTimeout> | undefined;
let disposed = false;

const memoryPercent = computed(() => {
  const value = snapshot.value?.memoryPercent;
  return typeof value === 'number' && Number.isFinite(value) ? Math.round(value) : null;
});
const cpuPercent = computed(() => {
  const value = snapshot.value?.cpuPercent;
  return typeof value === 'number' && Number.isFinite(value) ? Math.round(value) : null;
});

async function refresh() {
  try {
    const next = await readBoostSnapshot();
    if (!disposed) snapshot.value = next;
  } catch (error) {
    LoggerService.warn('boost-ball', 'snapshot_refresh_failed', { error });
  }
}

async function boost() {
  if (running.value) return;
  running.value = true;
  message.value = '';
  try {
    const outcome = await runBoost({ memoryRelease: true, processCleanup: false });
    const freed = outcome.totalObservedReductionBytes;
    const status = t(`boost.result.${outcome.status}`);
    const freedText =
      typeof freed === 'number' && freed > 0 ? t('boost.result.freed', { mb: (freed / 1048576).toFixed(1) }) : '';
    message.value = freedText ? `${status} · ${freedText}` : status;
    await refresh();
  } catch (error) {
    LoggerService.warn('boost-ball', 'boost_failed', { error });
    message.value = t('boost.result.failed');
  } finally {
    running.value = false;
    if (messageTimer) clearTimeout(messageTimer);
    messageTimer = setTimeout(() => {
      if (!disposed) message.value = '';
    }, 4200);
  }
}

function startDrag(event: MouseEvent) {
  if (event.button !== 0) return;
  void BoostBallService.startDrag().catch((error: unknown) =>
    LoggerService.warn('boost-ball', 'drag_failed', { error })
  );
}

function openMain() {
  void BoostBallService.openMain().catch(error => LoggerService.warn('boost-ball', 'open_main_failed', { error }));
}

onMounted(() => {
  void refresh();
  timer = setInterval(() => void refresh(), 3000);
});

onBeforeUnmount(() => {
  disposed = true;
  if (timer) clearInterval(timer);
  if (messageTimer) clearTimeout(messageTimer);
});
</script>

<template>
  <main class="boost-ball-shell" :aria-label="t('boostBall.title')">
    <div class="boost-ball" :class="{ running }">
      <button type="button" class="drag-grip" :aria-label="t('boostBall.dragHint')" @mousedown="startDrag">
        <MdIcon :name="ICON_NAMES.grip" :size="14" />
      </button>
      <button
        type="button"
        class="ball-button"
        :disabled="running"
        :aria-label="t('boost.action')"
        :aria-busy="running"
        @click="boost"
      >
        <span class="ball-ring" aria-hidden="true" />
        <span class="ball-label">{{ t('boost.memory') }}</span>
        <strong class="ball-value">{{ memoryPercent === null ? '—' : `${memoryPercent}%` }}</strong>
        <span class="ball-action">{{ running ? t('boostBall.boosting') : t('boost.action') }}</span>
      </button>
      <div class="ball-meta">
        <span>{{ t('boost.cpu') }} {{ cpuPercent === null ? '—' : `${cpuPercent}%` }}</span>
        <button type="button" class="main-button" :aria-label="t('boostBall.openMain')" @click="openMain">
          <MdIcon :name="ICON_NAMES.home" :size="12" />
        </button>
      </div>
    </div>
    <p v-if="message" class="ball-message" role="status">{{ message }}</p>
  </main>
</template>

<style scoped>
@reference "@assets/main.css";

:global(html.boost-ball-document),
:global(html.boost-ball-document body),
:global(html.boost-ball-document #app) {
  width: 100%;
  height: 100%;
  margin: 0;
  overflow: hidden;
  background: transparent;
}

.boost-ball-shell {
  display: flex;
  width: 100%;
  height: 100%;
  align-items: center;
  justify-content: flex-end;
  flex-direction: column;
  padding: 4px;
  box-sizing: border-box;
  color: var(--foreground);
  font-family: inherit;
}

.boost-ball {
  position: relative;
  display: flex;
  width: 92px;
  align-items: center;
  flex-direction: column;
  gap: 4px;
  border: 1px solid color-mix(in srgb, var(--control-primary) 34%, transparent);
  border-radius: 18px;
  padding: 14px 6px 8px;
  background: color-mix(in srgb, var(--card) 92%, transparent);
  box-shadow: 0 10px 28px color-mix(in srgb, var(--foreground) 24%, transparent);
  backdrop-filter: blur(14px);
}

.drag-grip {
  position: absolute;
  top: 2px;
  left: 50%;
  display: grid;
  width: 44px;
  height: 12px;
  transform: translateX(-50%);
  place-items: center;
  border: 0;
  padding: 0;
  background: transparent;
  color: var(--muted-foreground);
  cursor: grab;
}

.ball-button {
  position: relative;
  display: flex;
  width: 78px;
  height: 110px;
  align-items: center;
  justify-content: center;
  flex-direction: column;
  gap: 2px;
  border: 0;
  border-radius: 16px;
  padding: 0;
  background: transparent;
  color: var(--foreground);
  cursor: pointer;
}

.ball-ring {
  position: absolute;
  width: 68px;
  height: 68px;
  border-radius: 50%;
  background:
    radial-gradient(circle at 32% 28%, color-mix(in srgb, var(--primary-foreground) 42%, transparent), transparent 42%),
    conic-gradient(
      from 220deg,
      var(--control-primary) 0deg,
      var(--control-primary) 240deg,
      color-mix(in srgb, var(--control-primary) 22%, transparent) 240deg 360deg
    );
  filter: drop-shadow(0 4px 10px color-mix(in srgb, var(--control-primary) 36%, transparent));
  transition: transform 0.18s ease;
}

.ball-button:hover .ball-ring {
  transform: scale(1.03);
}

.ball-button:active .ball-ring {
  transform: scale(0.97);
}

.ball-button:disabled {
  cursor: progress;
}

.ball-label,
.ball-value,
.ball-action {
  position: relative;
  z-index: 1;
}

.ball-label {
  color: var(--primary-foreground);
  font-size: 9px;
  font-weight: 600;
  line-height: 1.1;
}

.ball-value {
  color: var(--primary-foreground);
  font-size: 18px;
  font-weight: 700;
  line-height: 1.1;
  font-variant-numeric: tabular-nums;
}

.ball-action {
  margin-top: 4px;
  border-radius: 999px;
  padding: 2px 8px;
  background: var(--control-primary);
  color: var(--control-primary-foreground);
  font-size: 10px;
  font-weight: 600;
  line-height: 1.4;
}

.boost-ball.running .ball-ring {
  animation: boost-ball-pulse 1.1s ease-in-out infinite;
}

.ball-meta {
  display: flex;
  width: 78px;
  align-items: center;
  justify-content: space-between;
  color: var(--muted-foreground);
  font-size: 9px;
  font-variant-numeric: tabular-nums;
}

.main-button {
  display: grid;
  width: 20px;
  height: 20px;
  place-items: center;
  border: 0;
  border-radius: 50%;
  padding: 0;
  background: var(--surface-muted-subtle);
  color: var(--muted-foreground);
  cursor: pointer;
}

.main-button:hover {
  color: var(--primary-text);
}

.ball-message {
  max-width: 96px;
  margin: 2px 0 0;
  border-radius: 8px;
  padding: 3px 6px;
  background: var(--card);
  color: var(--foreground);
  font-size: 9px;
  line-height: 1.3;
  text-align: center;
  box-shadow: 0 4px 12px color-mix(in srgb, var(--foreground) 18%, transparent);
}

@keyframes boost-ball-pulse {
  0%,
  100% {
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--control-primary) 48%, transparent);
  }
  50% {
    box-shadow: 0 0 0 8px transparent;
  }
}

@media (prefers-reduced-motion: reduce) {
  .boost-ball.running .ball-ring {
    animation: none;
  }
}
</style>
