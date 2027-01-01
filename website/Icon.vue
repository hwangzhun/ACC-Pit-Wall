<script setup>
defineProps({ name: { type: String, required: true } })
</script>
<template>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <use :href="'/icons.svg#' + name" />
  </svg>
</template>
