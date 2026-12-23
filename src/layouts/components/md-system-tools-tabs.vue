<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdPageTabs, { type PageTabItem } from '@/components/custom/md-page-tabs.vue';
import { SYSTEM_TOOL_TABS, type SystemToolTabId } from '@/lib/models/shell/application-shell';
import { useAppStore } from '@/stores/app-store';

const { t } = useI18n({ useScope: 'global' });
const appStore = useAppStore();

const items = computed<PageTabItem[]>(() =>
  SYSTEM_TOOL_TABS.map(tab => ({
    id: tab.id,
    label: t(tab.labelKey),
  }))
);

function select(tabId: string) {
  appStore.navigateSystemTool(tabId as SystemToolTabId);
}
</script>

<template>
  <MdPageTabs
    :items="items"
    :active-id="appStore.systemToolCategory"
    :label="t('navigation.systemTools')"
    @select="select"
  />
</template>
