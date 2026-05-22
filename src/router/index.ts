import { createRouter, createWebHistory } from "vue-router";
import LoginView from "../views/LoginView.vue";
import MainLayout from "../layouts/MainLayout.vue";

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/login',
      name: 'login',
      component: LoginView,
      meta: { requiresAuth: false }
    },
    {
      path: '/',
      name: 'main',
      component: MainLayout,
      meta: { requiresAuth: true },
      children: [
        { path: '/inbox', name: 'inbox', component: () => import("../views/InboxView.vue") },
        { path: 'inbox/:id', name: 'emailDetail', component: () => import("../views/EmailDetailView.vue") },
        { path: '/compose', name: 'compose', component: () => import("../views/ComposeView.vue") },
        { path: '/settings', name: 'settings', component: () => import("../views/SettingsView.vue") }
      ]
    }
  ]
}
)


export default router;
