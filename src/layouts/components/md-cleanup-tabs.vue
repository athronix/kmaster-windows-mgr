<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdPageTabs, { type PageTabItem } from '@/components/custom/md-page-tabs.vue';
import { CLEANUP_PAGE_IDS, PAGE_IDS, type PageId } from '@/lib/models/shell/application-shell';
import { useAppStore } from '@/stores/app-store';

const { t } = useI18n({ useScope: 'global' });
const appStore = useAppStore();

const labelKeys: Record<(typeof CLEANUP_PAGE_IDS)[number], string> = {
  [PAGE_IDS.memoryCleanup]: 'navigation.memoryCleanup',
  [PAGE_IDS.cleanup]: 'navigation.cleanup',
  [PAGE_IDS.largeFiles]: 'navigation.large-files',
  [PAGE_IDS.duplicateFiles]: 'navigation.duplicate-files',
  [PAGE_IDS.analysis]: 'navigation.analysis',
  [PAGE_IDS.privacy]: 'navigation.privacy',
  [PAGE_IDS.startup]: 'navigation.startup',
};

const items = computed<PageTabItem[]>(() =>
  CLEANUP_PAGE_IDS.map(page => ({
    id: page,
    label: t(labelKeys[page]),
  }))
);

function select(pageId: string) {
  const page = pageId as PageId;
  if (page !== appStore.currentPage) appStore.navigate(page);
}
</script>

<template>
  <MdPageTabs :items="items" :active-id="appStore.currentPage" :label="t('navigation.cleanupHub')" @select="select" />
</template>
