<script setup lang="ts">
import { useI18n } from 'vue-i18n';

import { APP_ICON_PATH, APP_NAME_KEY } from '@/lib/models/shell/application-shell';

const { t } = useI18n({ useScope: 'global' });

withDefaults(
  defineProps<{
    size?: number;
    decorative?: boolean;
  }>(),
  {
    size: 32,
    decorative: true,
  }
);
</script>

<template>
  <img
    class="kmastermgr-icon"
    :src="APP_ICON_PATH"
    :width="size"
    :height="size"
    :alt="decorative ? '' : t(APP_NAME_KEY)"
    :aria-hidden="decorative"
  />
</template>

<style scoped>
.kmastermgr-icon {
  display: block;
  flex: none;
  object-fit: contain;
}
</style>
