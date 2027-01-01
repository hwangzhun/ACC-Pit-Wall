<template>
  <Home />
  <Win11Notify />
  <Win11Confirm />
</template>

<script setup lang="ts">
import Home from './views/Home.vue'
import Win11Confirm from './components/win11/Win11Confirm.vue'
import Win11Notify from './components/win11/Win11Notify.vue'
</script>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

#app {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial,
    'Noto Sans', sans-serif, 'Apple Color Emoji', 'Segoe UI Emoji', 'Segoe UI Symbol',
    'Noto Color Emoji';
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}
</style>
