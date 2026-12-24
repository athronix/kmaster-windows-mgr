<script setup lang="ts">
import { computed, onMounted } from 'vue';
import { useI18n } from 'vue-i18n';

import MdPageTabs, { type PageTabItem } from '@/components/custom/md-page-tabs.vue';
import { PAGE_IDS, SYSTEM_TOOL_TABS, type SystemToolTabId } from '@/lib/models/shell/application-shell';
import { systemOptimizationPendingChanges } from '@/lib/utils/system-settings/system-settings-mode';
import { useAppStore } from '@/stores/app-store';
import { useSystemMaintenanceStore } from '@/stores/system-maintenance-store';
import { useSystemSettingsStore } from '@/stores/system-settings-store';
import { useStartupStore } from '@/stores/startup-store';

const { t } = useI18n({ useScope: 'global' });
const appStore = useAppStore();
const systemSettingsStore = useSystemSettingsStore();
const systemMaintenanceStore = useSystemMaintenanceStore();
const startupStore = useStartupStore();

const optimizationCounts = computed<Record<string, number>>(() => {
  const catalog = systemSettingsStore.catalog;
  if (!catalog) return {};
  const available = catalog.items.filter(item => item.status !== 'unavailable');
  const counts: Record<string, number> = {
    pending: systemOptimizationPendingChanges(catalog, systemSettingsStore.desiredOptimizedIds).length,
  };
  for (const item of available) {
    counts[item.category] = (counts[item.category] ?? 0) + 1;
  }
  return counts;
});

const maintenanceCounts = computed<Record<string, number>>(() => {
  const counts: Record<string, number> = {};
  for (const item of systemMaintenanceStore.catalog?.items ?? []) {
    counts[item.category] = (counts[item.category] ?? 0) + 1;
  }
  return counts;
});

const items = computed<PageTabItem[]>(() => {
  const base = SYSTEM_TOOL_TABS.map(tab => ({
    id: tab.id,
    label: t(tab.labelKey),
    count:
      tab.page === PAGE_IDS.systemMaintenance
        ? (maintenanceCounts.value[tab.category] ?? 0)
        : (optimizationCounts.value[tab.category] ?? 0),
  }));
  if (!startupStore.pendingChangeCount) return base;
  const pending: PageTabItem = {
    id: 'startupPending',
    label: t('startup.pending.tab'),
    count: startupStore.pendingChangeCount,
  };
  return [base[0]!, pending, ...base.slice(1)];
});

function select(tabId: string) {
  if (tabId === 'startupPending') {
    startupStore.showPendingView();
    appStore.navigate(PAGE_IDS.startup);
    return;
  }
  appStore.navigateSystemTool(tabId as SystemToolTabId);
}

onMounted(() => {
  if (!systemSettingsStore.catalog && !systemSettingsStore.scanning) {
    void systemSettingsStore.scan();
  }
  if (!systemMaintenanceStore.initialized) {
    void systemMaintenanceStore.initialize();
  }
});
</script>

<template>
  <MdPageTabs
    :items="items"
    :active-id="appStore.systemToolCategory"
    :label="t('navigation.systemTools')"
    @select="select"
  />
</template>
