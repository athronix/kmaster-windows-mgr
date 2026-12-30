<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  cancelPrivilegedTask,
  getPrivilegedTaskResult,
  getPrivilegedTaskStatus,
  listPrivilegedTasks,
  PrivilegedTaskError,
  waitForPrivilegedTask,
} from '@/lib/services/privileged/privileged-task-service';
import MdTooltip from '@/components/custom/md-tooltip.vue';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import type {
  PrivilegedTaskResult,
  PrivilegedTaskSnapshot,
  PrivilegedTaskSummary,
} from '@/lib/services/privileged/privileged-task-service';

const { t } = useI18n({ useScope: 'global' });
const open = ref(false);
const loading = ref(false);
const tasks = ref<PrivilegedTaskSummary[]>([]);
const selected = ref<PrivilegedTaskSnapshot | null>(null);
const events = ref<{ seq: number; stage: string; progress: number | null }[]>([]);
const result = ref<PrivilegedTaskResult | null>(null);
const message = ref('');
let active = true;

const activeTask = computed(
  () => selected.value !== null && (selected.value.state === 'queued' || selected.value.state === 'running')
);

function errorMessage(error: unknown, fallbackKey: string): string {
  if (error instanceof PrivilegedTaskError) {
    return `${t(fallbackKey)}: ${error.message}`;
  }
  return t(fallbackKey);
}

async function refresh(): Promise<void> {
  if (loading.value) return;
  loading.value = true;
  try {
    const reply = await listPrivilegedTasks(0, 32);
    if (!active) return;
    tasks.value = reply.tasks;
    message.value = '';
  } catch (error) {
    if (!active) return;
    // The privileged service is optional; an unavailable service simply has no
    // service tasks to list. Show the normal empty state and keep refresh usable.
    tasks.value = [];
    message.value = '';
    LoggerService.warn(LOG_DOMAINS.applicationShell, LOG_EVENTS.operationFailed, {
      operation: 'privileged_task_list',
      error,
    });
  } finally {
    if (active) loading.value = false;
  }
}

async function toggle(): Promise<void> {
  open.value = !open.value;
  if (open.value) await refresh();
}

async function openTask(taskId: string): Promise<void> {
  message.value = '';
  result.value = null;
  try {
    const status = await getPrivilegedTaskStatus(taskId, 0);
    if (!active) return;
    selected.value = status.task;
    events.value = status.events.slice(-3);
    if (status.task.state !== 'queued' && status.task.state !== 'running') {
      const reply = await getPrivilegedTaskResult(taskId);
      if (active) result.value = reply.result;
      return;
    }
    const reply = await waitForPrivilegedTask(taskId, {
      timeoutMs: 60_000,
      onUpdate: update => {
        if (!active) return;
        selected.value = update.task;
        events.value = [...events.value, ...update.events].slice(-3);
      },
    });
    if (!active) return;
    selected.value = reply.task;
    result.value = reply.result;
  } catch (error) {
    if (active) message.value = errorMessage(error, 'taskCenter.loadFailed');
  }
}

async function cancelSelected(): Promise<void> {
  if (!selected.value) return;
  try {
    const status = await cancelPrivilegedTask(selected.value.taskId);
    if (!active) return;
    selected.value = status.task;
    events.value = status.events.slice(-3);
    await refresh();
  } catch (error) {
    if (active) message.value = errorMessage(error, 'taskCenter.cancelFailed');
  }
}

function resultSummary(value: PrivilegedTaskResult): string {
  switch (value.kind) {
    case 'cpuTemperature':
      return value.reading ? `${value.status} · ${value.reading.celsius.toFixed(1)}°C` : value.status;
    case 'boost': {
      const mb =
        value.totalObservedReductionBytes === null ? '—' : Math.round(value.totalObservedReductionBytes / 1024 / 1024);
      const load =
        value.beforeMemoryLoadPercent !== null && value.afterMemoryLoadPercent !== null
          ? ` · ${value.beforeMemoryLoadPercent}%→${value.afterMemoryLoadPercent}%`
          : '';
      const parts = [
        value.status,
        `${mb} MB${load}`,
        `trim ${value.memoryTrimmedProcesses}/${value.memoryTrimmedProcesses + value.memoryFailedProcesses}`,
        `proc ${value.processedCount}/${value.processMatchedCount}`,
        `${value.durationMs} ms`,
        value.verified ? 'verified' : 'unverified',
      ];
      if (value.message) parts.push(value.message);
      return parts.join(' · ');
    }
    case 'boostPreview': {
      const preview = value.candidates
        .slice(0, 3)
        .map(
          candidate => `${candidate.name}(${candidate.pid}) ${Math.round(candidate.workingSetBytes / 1024 / 1024)} MB`
        )
        .join(', ');
      return value.candidates.length === 0
        ? 'no candidates'
        : `${value.candidates.length} candidates${preview ? ` · ${preview}` : ''}`;
    }
    case 'optimization': {
      const applied = value.rules.filter(rule => rule.state === 'applied').length;
      const restored = value.rules.filter(rule => rule.state === 'restored').length;
      const failed = value.rules.filter(rule => rule.state === 'failed').length;
      const parts = [
        value.status,
        `${value.rules.length} rules`,
        `applied ${applied}`,
        `restored ${restored}`,
        `failed ${failed}`,
        value.verified ? 'verified' : 'unverified',
      ];
      if (value.backupId) parts.push(`backup ${value.backupId}`);
      if (value.message) parts.push(value.message);
      return parts.join(' · ');
    }
    case 'operation':
      return `${value.affectedCount}${value.message ? ` · ${value.message}` : ''}`;
  }
}

onBeforeUnmount(() => {
  active = false;
});

function formatProgress(value: number | null): string {
  return value === null ? '' : `${value}%`;
}
</script>

<template>
  <section class="task-center">
    <MdTooltip :text="t('taskCenter.title')">
      <button
        type="button"
        class="task-toggle"
        :aria-expanded="open"
        :aria-label="t('taskCenter.title')"
        @click="toggle"
      >
        {{ t('taskCenter.title') }}
      </button>
    </MdTooltip>
    <div v-if="open" class="task-panel" role="region" :aria-label="t('taskCenter.title')">
      <div class="task-head">
        <strong>{{ t('taskCenter.title') }}</strong>
        <button type="button" :aria-busy="loading" @click="refresh">{{ t('taskCenter.refresh') }}</button>
      </div>
      <p v-if="message" class="task-message" role="status">{{ message }}</p>
      <p v-else-if="!tasks.length" class="task-empty">{{ t('taskCenter.empty') }}</p>
      <ul v-if="tasks.length" class="task-list">
        <li v-for="task in tasks" :key="task.taskId">
          <button
            type="button"
            class="task-row"
            :class="{ selected: selected?.taskId === task.taskId }"
            @click="openTask(task.taskId)"
          >
            <span>{{ task.taskId }} · {{ task.capability }}</span>
            <span class="task-state"
              >{{ t(`taskCenter.state.${task.state}`) }} {{ formatProgress(task.progress) }}</span
            >
          </button>
        </li>
      </ul>
      <div v-if="selected" class="task-detail">
        <p class="task-detail-title">
          {{ selected.taskId }} · {{ t(`taskCenter.state.${selected.state}`) }} {{ formatProgress(selected.progress) }}
        </p>
        <ul v-if="events.length" class="task-events">
          <li v-for="event in events" :key="event.seq">
            {{ event.stage }} <span v-if="event.progress !== null">{{ event.progress }}%</span>
          </li>
        </ul>
        <p v-if="result" class="task-result">{{ t('taskCenter.resultLabel') }}: {{ resultSummary(result) }}</p>
        <button
          v-if="activeTask && !selected.cancelRequested"
          type="button"
          class="task-cancel"
          @click="cancelSelected"
        >
          {{ t('taskCenter.cancel') }}
        </button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.task-center {
  font-size: 12px;
}
.task-toggle {
  width: 100%;
  padding: 4px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
}
.task-panel {
  margin-top: 6px;
  padding: 8px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--background);
}
.task-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.task-head button,
.task-cancel {
  border: 1px solid var(--control-primary);
  border-radius: 5px;
  background: transparent;
  color: var(--control-primary);
  cursor: pointer;
}
.task-message,
.task-empty {
  margin: 6px 0 0;
  color: var(--muted-foreground);
}
.task-list,
.task-events {
  margin: 6px 0 0;
  padding: 0;
  list-style: none;
}
.task-row {
  display: flex;
  width: 100%;
  justify-content: space-between;
  gap: 4px;
  padding: 4px 2px;
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  text-align: left;
}
.task-row.selected {
  color: var(--primary-text);
  font-weight: 600;
}
.task-state {
  color: var(--muted-foreground);
}
.task-detail {
  margin-top: 8px;
  padding-top: 6px;
  border-top: 1px solid var(--border);
}
.task-detail-title,
.task-result {
  margin: 4px 0;
}
.task-cancel {
  margin-top: 4px;
  padding: 3px 8px;
}
</style>
