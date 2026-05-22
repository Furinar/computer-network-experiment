<template>
  <div class="main-layout">
    <SideBar />

    <div class="content">
      <router-view />
    </div>
  </div>
</template>

<script setup lang="ts">
import SideBar from '../components/SideBar.vue';



</script>

<style scoped>
.main-layout {
  height: 100vh;
  display: flex;
}

.content {
  flex: 1;
  overflow: auto;
}
</style>