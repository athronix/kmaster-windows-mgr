<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 24 });
</script>

<template>
  <svg
    :width="size"
    :height="Math.round((size * 26) / 24)"
    viewBox="0 0 24 26"
    fill="none"
    aria-hidden="true"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      transform="translate(1 1.5)"
      d="M 0 2 C 7.33 -0.67, 14.67 -0.67, 22 2 L 22 10.5 C 22 16.5, 17 20.5, 11 23.5 C 5 20.5, 0 16.5, 0 10.5 L 0 2 Z"
      fill="currentColor"
    />
    <path
      transform="translate(6.5 9)"
      d="M 0 3.5 L 4 7.5 L 11.5 0"
      fill="none"
      stroke="var(--primary-foreground)"
      stroke-width="3"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
</template>
