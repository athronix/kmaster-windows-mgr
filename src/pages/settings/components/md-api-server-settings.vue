<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdSettingsRow from '@/components/custom/md-settings-row.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { readWebPanelStatus, setWebPanelConfig } from '@/lib/services/web-panel/web-panel-service';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import {
  API_SERVER_DEFAULT_BIND_IP,
  API_SERVER_DEFAULT_PORT,
  parseApiServerDraft,
} from '@/lib/utils/settings/api-server-config';

type ApiServerErrorCode = 'invalidIp' | 'invalidPort' | 'applyFailed' | 'loadFailed';

const { t } = useI18n({ useScope: 'global' });
const bindIp = ref(API_SERVER_DEFAULT_BIND_IP);
const portText = ref(String(API_SERVER_DEFAULT_PORT));
const loading = ref(true);
const busy = ref(false);
const errorCode = ref<ApiServerErrorCode | null>(null);
const applied = ref(false);

const errorMessage = computed(() => {
  if (!errorCode.value) return '';
  if (errorCode.value === 'invalidIp') return t('settings.apiServer.invalidIp');
  if (errorCode.value === 'invalidPort') return t('settings.apiServer.invalidPort');
  return t('settings.apiServer.failed');
});

async function load() {
  loading.value = true;
  errorCode.value = null;
  try {
    const status = await readWebPanelStatus();
    bindIp.value = status.bindIp.trim() || API_SERVER_DEFAULT_BIND_IP;
    portText.value = String(status.port || API_SERVER_DEFAULT_PORT);
    if (status.lastError) errorCode.value = 'applyFailed';
  } catch (error) {
    errorCode.value = 'loadFailed';
    LoggerService.warn('settings', 'api_server_config_read_failed', { error });
  } finally {
    loading.value = false;
  }
}

async function apply() {
  if (busy.value || loading.value) return;
  const parsed = parseApiServerDraft(bindIp.value, portText.value);
  if (!parsed.ok) {
    errorCode.value = parsed.code;
    applied.value = false;
    return;
  }
  busy.value = true;
  errorCode.value = null;
  applied.value = false;
  try {
    const status = await setWebPanelConfig(parsed.bindIp, parsed.port);
    bindIp.value = status.bindIp;
    portText.value = String(status.port);
    applied.value = true;
  } catch (error) {
    errorCode.value = 'applyFailed';
    LoggerService.warn('settings', 'api_server_config_apply_failed', {
      bindIp: parsed.bindIp,
      port: parsed.port,
      error,
    });
  } finally {
    busy.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="api-server-settings">
    <MdSettingsRow
      :title="t('settings.apiServer.bindIpTitle')"
      :description="t('settings.apiServer.bindIpDescription')"
      label-for="api-server-bind-ip"
      controls="field"
    >
      <template #icon><MdIcon :name="ICON_NAMES.globe" /></template>
      <Input
        id="api-server-bind-ip"
        v-model="bindIp"
        :disabled="loading || busy"
        :aria-label="t('settings.apiServer.bindIpTitle')"
        autocomplete="off"
        spellcheck="false"
      />
    </MdSettingsRow>
    <MdSettingsRow
      :title="t('settings.apiServer.portTitle')"
      :description="t('settings.apiServer.portDescription')"
      label-for="api-server-port"
      controls="field"
    >
      <template #icon><MdIcon :name="ICON_NAMES.network" /></template>
      <Input
        id="api-server-port"
        v-model="portText"
        :disabled="loading || busy"
        :aria-label="t('settings.apiServer.portTitle')"
        inputmode="numeric"
        autocomplete="off"
      />
    </MdSettingsRow>
    <div class="api-server-footer">
      <span v-if="errorCode" class="api-server-error" role="alert">{{ errorMessage }}</span>
      <span v-else-if="applied" class="api-server-success" role="status">
        {{ t('settings.apiServer.applied') }}
      </span>
      <span v-else class="api-server-hint">{{ t('settings.apiServer.restartHint') }}</span>
      <Button type="button" variant="outline" :disabled="loading || busy" @click="apply">
        {{ busy ? t('settings.apiServer.applying') : t('settings.apiServer.applyAction') }}
      </Button>
    </div>
  </div>
</template>

<style scoped>
@reference "@assets/main.css";

.api-server-footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 12px;
  padding: 4px 14px 14px;
  color: var(--muted-foreground);
  font-size: var(--font-content-secondary);
}

.api-server-hint {
  margin-right: auto;
}

.api-server-error {
  margin-right: auto;
  @apply text-destructive-text;
}

.api-server-success {
  margin-right: auto;
  @apply text-primary-text;
}
</style>
