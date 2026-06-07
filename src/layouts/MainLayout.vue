<template>
  <div class="main-layout">
    <SideBar />
    <main class="content">
      <router-view v-slot="{ Component }">
        <transition name="slide-fade" mode="out-in">
          <component :is="Component" />
        </transition>
      </router-view>
    </main>
  </div>
</template>

<script setup lang="ts">
import SideBar from "../components/SideBar.vue";
</script>

<style scoped>
.main-layout {
  height: 100vh;
  display: flex;
  overflow: hidden;
}

.content {
  flex: 1;
  overflow-y: auto;
  background: var(--color-bg);
}

.slide-fade-enter-active,
.slide-fade-leave-active {
  transition: opacity var(--duration-page) var(--ease-out-expo),
              transform var(--duration-page) var(--ease-out-expo);
}

.slide-fade-enter-from {
  opacity: 0;
  transform: translateX(12px);
}

.slide-fade-leave-to {
  opacity: 0;
  transform: translateX(-12px);
}
</style>
