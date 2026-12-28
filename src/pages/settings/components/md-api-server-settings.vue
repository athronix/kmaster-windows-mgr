<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdCopyButton from '@/components/custom/md-copy-button.vue';
import MdSettingsRow from '@/components/custom/md-settings-row.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import {
  readWebPanelStatus,
  rotateWebPanelToken,
  setWebPanelConfig,
  setWebPanelTokenConfig,
  type WebPanelStatus,
} from '@/lib/services/web-panel/web-panel-service';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import {
  API_SERVER_DEFAULT_BIND_IP,
  API_SERVER_DEFAULT_PORT,
  API_SERVER_DEFAULT_TOKEN_MODE,
  parseApiServerDraft,
  parseCustomTokenDraft,
  type ApiServerTokenMode,
} from '@/lib/utils/settings/api-server-config';

type ApiServerErrorCode = 'invalidIp' | 'invalidPort' | 'applyFailed' | 'loadFailed';
type ApiServerTokenErrorCode = 'invalidToken' | 'tokenApplyFailed' | 'rotateFailed';

const { t } = useI18n({ useScope: 'global' });
const bindIp = ref(API_SERVER_DEFAULT_BIND_IP);
const portText = ref(String(API_SERVER_DEFAULT_PORT));
const tokenMode = ref<ApiServerTokenMode>(API_SERVER_DEFAULT_TOKEN_MODE);
const customToken = ref('');
const status = ref<WebPanelStatus | null>(null);
const loading = ref(true);
const busy = ref(false);
const applied = ref(false);
const tokenBusy = ref(false);
const tokenApplied = ref(false);
const rotating = ref(false);
const errorCode = ref<ApiServerErrorCode | null>(null);
const tokenErrorCode = ref<ApiServerTokenErrorCode | null>(null);

const errorMessage = computed(() => {
  if (!errorCode.value) return '';
  if (errorCode.value === 'invalidIp') return t('settings.apiServer.invalidIp');
  if (errorCode.value === 'invalidPort') return t('settings.apiServer.invalidPort');
  return t('settings.apiServer.failed');
});
const tokenErrorMessage = computed(() => {
  if (!tokenErrorCode.value) return '';
  if (tokenErrorCode.value === 'invalidToken') return t('settings.apiServer.invalidToken');
  if (tokenErrorCode.value === 'rotateFailed') return t('settings.apiServer.rotateTokenFailed');
  return t('settings.apiServer.tokenApplyFailed');
});
const accessUrl = computed(() => status.value?.accessUrl ?? '');
const token = computed(() => status.value?.token ?? '');
const tokenModeLabel = computed(() =>
  tokenMode.value === 'dynamic' ? t('settings.apiServer.tokenModeDynamic') : t('settings.apiServer.tokenModeCustom')
);

function applyStatus(next: WebPanelStatus) {
  status.value = next;
  bindIp.value = next.bindIp.trim() || next.defaultBindIp.trim() || API_SERVER_DEFAULT_BIND_IP;
  portText.value = String(next.port || API_SERVER_DEFAULT_PORT);
  tokenMode.value = next.tokenMode === 'dynamic' ? 'dynamic' : 'custom';
  customToken.value = next.customToken;
}

function selectTokenMode(value: unknown) {
  if (value !== 'custom' && value !== 'dynamic') return;
  tokenMode.value = value;
  tokenApplied.value = false;
  tokenErrorCode.value = null;
}

async function load() {
  loading.value = true;
  errorCode.value = null;
  tokenErrorCode.value = null;
  try {
    const next = await readWebPanelStatus();
    applyStatus(next);
    if (next.lastError) errorCode.value = 'applyFailed';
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
    const next = await setWebPanelConfig(parsed.bindIp, parsed.port);
    applyStatus(next);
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

async function applyToken() {
  if (tokenBusy.value || loading.value) return;
  tokenApplied.value = false;
  let nextCustomToken: string | undefined;
  if (tokenMode.value === 'custom') {
    const parsed = parseCustomTokenDraft(customToken.value);
    if (!parsed.ok) {
      tokenErrorCode.value = parsed.code;
      return;
    }
    nextCustomToken = parsed.customToken;
  }
  tokenBusy.value = true;
  tokenErrorCode.value = null;
  try {
    const next = await setWebPanelTokenConfig(tokenMode.value, nextCustomToken);
    applyStatus(next);
    tokenApplied.value = true;
  } catch (error) {
    tokenErrorCode.value = 'tokenApplyFailed';
    LoggerService.warn('settings', 'api_server_token_config_apply_failed', {
      mode: tokenMode.value,
      error,
    });
  } finally {
    tokenBusy.value = false;
  }
}

async function rotateToken() {
  if (rotating.value || loading.value) return;
  rotating.value = true;
  tokenErrorCode.value = null;
  tokenApplied.value = false;
  try {
    applyStatus(await rotateWebPanelToken());
  } catch (error) {
    tokenErrorCode.value = 'rotateFailed';
    LoggerService.warn('settings', 'api_server_token_rotate_failed', { error });
  } finally {
    rotating.value = false;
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
    <MdSettingsRow
      :title="t('settings.apiServer.tokenModeTitle')"
      :description="t('settings.apiServer.tokenModeDescription')"
      label-for="api-server-token-mode"
      controls="field"
    >
      <template #icon><MdIcon :name="ICON_NAMES.lock" /></template>
      <Select :model-value="tokenMode" :disabled="loading || tokenBusy" @update:model-value="selectTokenMode">
        <SelectTrigger id="api-server-token-mode" class="w-full font-normal">
          <SelectValue>{{ tokenModeLabel }}</SelectValue>
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="custom">{{ t('settings.apiServer.tokenModeCustom') }}</SelectItem>
          <SelectItem value="dynamic">{{ t('settings.apiServer.tokenModeDynamic') }}</SelectItem>
        </SelectContent>
      </Select>
    </MdSettingsRow>
    <MdSettingsRow
      :title="t('settings.apiServer.customTokenTitle')"
      :description="t('settings.apiServer.customTokenDescription')"
      label-for="api-server-custom-token"
      controls="field"
    >
      <template #icon><MdIcon :name="ICON_NAMES.lock" /></template>
      <Input
        id="api-server-custom-token"
        v-model="customToken"
        :disabled="loading || tokenBusy || tokenMode !== 'custom'"
        :aria-label="t('settings.apiServer.customTokenTitle')"
        autocomplete="off"
        spellcheck="false"
      />
    </MdSettingsRow>
    <div class="api-server-footer">
      <span v-if="tokenErrorCode" class="api-server-error" role="alert">
        {{ tokenErrorMessage }}
      </span>
      <span v-else-if="tokenApplied" class="api-server-success" role="status">
        {{ t('settings.apiServer.tokenApplied') }}
      </span>
      <span v-else class="api-server-hint">{{ t('settings.apiServer.restartHint') }}</span>
      <Button
        id="api-server-apply-token"
        type="button"
        variant="outline"
        :disabled="loading || tokenBusy"
        @click="applyToken"
      >
        {{ tokenBusy ? t('settings.apiServer.applyingToken') : t('settings.apiServer.applyTokenAction') }}
      </Button>
    </div>
    <MdSettingsRow
      :title="t('settings.apiServer.accessUrlTitle')"
      :description="t('settings.apiServer.accessUrlDescription')"
      controls="responsive"
    >
      <template #icon><MdIcon :name="ICON_NAMES.globe" /></template>
      <span class="api-server-credential">
        <code id="api-server-access-url" class="api-server-value">{{ accessUrl || '—' }}</code>
        <MdCopyButton :text="accessUrl" :label="t('settings.apiServer.accessUrlTitle')" />
      </span>
    </MdSettingsRow>
    <MdSettingsRow
      :title="t('settings.apiServer.tokenTitle')"
      :description="t('settings.apiServer.tokenDescription')"
      controls="responsive"
    >
      <template #icon><MdIcon :name="ICON_NAMES.lock" /></template>
      <span class="api-server-credential">
        <code id="api-server-token" class="api-server-value">{{ token || '—' }}</code>
        <MdCopyButton :text="token" :label="t('settings.apiServer.tokenTitle')" />
        <Button
          id="api-server-rotate-token"
          type="button"
          variant="outline"
          size="sm"
          :disabled="loading || rotating"
          @click="rotateToken"
        >
          {{ rotating ? t('settings.apiServer.rotatingToken') : t('settings.apiServer.rotateTokenAction') }}
        </Button>
      </span>
    </MdSettingsRow>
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

.api-server-credential {
  display: flex;
  min-width: 0;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
}

.api-server-value {
  min-width: 0;
  overflow-wrap: anywhere;
  color: var(--card-foreground);
  font-family: var(--font-mono, monospace);
  font-size: 12px;
  text-align: right;
}
</style>
