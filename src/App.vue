<template>
  <div id="app">
    <router-view />
    <AppToast />
  </div>
</template>

<script setup lang="ts">
import AppToast from "./components/AppToast.vue";
</script>

<style>
#app {
  height: 100vh;
  overflow: hidden;
}
</style>
