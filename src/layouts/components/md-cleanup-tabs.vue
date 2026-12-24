<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdPageTabs, { type PageTabItem } from '@/components/custom/md-page-tabs.vue';
import { CLEANUP_PAGE_IDS, PAGE_IDS, type PageId } from '@/lib/models/shell/application-shell';
import { useAppStore } from '@/stores/app-store';
import { useStartupStore } from '@/stores/startup-store';

const { t } = useI18n({ useScope: 'global' });
const appStore = useAppStore();
const startupStore = useStartupStore();

const labelKeys: Record<(typeof CLEANUP_PAGE_IDS)[number], string> = {
  [PAGE_IDS.memoryCleanup]: 'navigation.memoryCleanup',
  [PAGE_IDS.cleanup]: 'navigation.cleanup',
  [PAGE_IDS.largeFiles]: 'navigation.large-files',
  [PAGE_IDS.duplicateFiles]: 'navigation.duplicate-files',
  [PAGE_IDS.analysis]: 'navigation.analysis',
  [PAGE_IDS.privacy]: 'navigation.privacy',
  [PAGE_IDS.startup]: 'navigation.startup',
};

const items = computed<PageTabItem[]>(() => {
  const base = CLEANUP_PAGE_IDS.map(page => ({
    id: page,
    label: t(labelKeys[page]),
  }));
  if (!startupStore.pendingChangeCount) return base;
  const startupIndex = base.findIndex(item => item.id === PAGE_IDS.startup);
  const pending: PageTabItem = {
    id: 'startup-pending',
    label: t('startup.pending.tab'),
    count: startupStore.pendingChangeCount,
  };
  if (startupIndex < 0) return [...base, pending];
  return [...base.slice(0, startupIndex + 1), pending, ...base.slice(startupIndex + 1)];
});

const activeId = computed(() =>
  appStore.currentPage === PAGE_IDS.startup && startupStore.activeView === 'pending'
    ? 'startup-pending'
    : appStore.currentPage
);

function select(pageId: string) {
  if (pageId === 'startup-pending') {
    if (appStore.currentPage !== PAGE_IDS.startup) appStore.navigate(PAGE_IDS.startup);
    startupStore.showPendingView();
    return;
  }
  const page = pageId as PageId;
  if (page === PAGE_IDS.startup) startupStore.showItemsView();
  if (page !== appStore.currentPage) appStore.navigate(page);
}
</script>

<template>
  <MdPageTabs :items="items" :active-id="activeId" :label="t('navigation.cleanupHub')" @select="select" />
</template>
