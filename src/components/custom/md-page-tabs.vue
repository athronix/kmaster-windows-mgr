<script setup lang="ts">
export interface PageTabItem {
  id: string;
  label: string;
  count?: number;
  disabled?: boolean;
  note?: string;
}

const props = defineProps<{
  items: readonly PageTabItem[];
  activeId: string;
  label: string;
}>();
const emit = defineEmits<{ select: [id: string] }>();

function select(item: PageTabItem) {
  if (item.disabled) return;
  emit('select', item.id);
}
</script>

<template>
  <div class="page-tabs" role="tablist" :aria-label="props.label">
    <button
      v-for="item in props.items"
      :key="item.id"
      type="button"
      role="tab"
      class="page-tab"
      :class="{ active: item.id === props.activeId, disabled: item.disabled }"
      :aria-selected="item.id === props.activeId"
      :aria-disabled="item.disabled ? 'true' : undefined"
      :disabled="item.disabled"
      @click="select(item)"
    >
      <span>{{ item.label }}</span>
      <span v-if="item.count !== undefined" class="page-tab-count">{{ item.count }}</span>
    </button>
    <span v-if="$slots.note" class="page-tabs-note"><slot name="note" /></span>
  </div>
</template>

<style scoped>
@reference "@assets/main.css";

.page-tabs {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 4px;
}

.page-tab {
  position: relative;
  display: inline-flex;
  height: 44px;
  align-items: center;
  gap: 5px;
  border: 0;
  padding: 0 12px;
  background: transparent;
  color: var(--muted-foreground);
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
  cursor: pointer;
  transition: color 0.15s ease;
}

.page-tab:hover:not(:disabled) {
  color: var(--control-primary);
}

.page-tab.active {
  color: var(--control-primary);
  font-weight: 600;
}

.page-tab.active::after {
  position: absolute;
  right: 12px;
  bottom: 0;
  left: 12px;
  height: 2px;
  border-radius: 999px;
  background: var(--control-primary);
  content: '';
}

.page-tab-count {
  color: color-mix(in srgb, currentColor 72%, transparent);
  font-size: 10px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.page-tab.active .page-tab-count {
  color: inherit;
}

.page-tab.disabled {
  color: color-mix(in srgb, var(--muted-foreground) 45%, transparent);
  cursor: default;
}

.page-tabs-note {
  margin-left: auto;
  padding-inline-start: 12px;
  color: var(--muted-foreground);
  font-size: 11px;
  white-space: nowrap;
}
</style>
