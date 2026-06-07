import { createRouter, createWebHashHistory } from "vue-router";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/login",
      name: "login",
      component: () => import("../views/LoginView.vue"),
    },
    {
      path: "/",
      component: () => import("../layouts/MainLayout.vue"),
      meta: { requiresAuth: true },
      children: [
        { path: "", redirect: "/inbox" },
        {
          path: "inbox",
          name: "inbox",
          component: () => import("../views/InboxView.vue"),
        },
        {
          path: "inbox/:id",
          name: "emailDetail",
          component: () => import("../views/EmailDetailView.vue"),
        },
        {
          path: "compose",
          name: "compose",
          component: () => import("../views/ComposeView.vue"),
        },
        {
          path: "sent",
          name: "sent",
          component: () => import("../views/SentView.vue"),
        },
        {
          path: "settings",
          name: "settings",
          component: () => import("../views/SettingsView.vue"),
        },
      ],
    },
  ],
});

let initPromise: Promise<void> | null = null;

router.beforeEach(async (to) => {
  const { useAccountStore } = await import("../stores/account");
  const store = useAccountStore();

  if (store.accounts.length === 0 && !store.loading.accounts && !initPromise) {
    initPromise = store.init().finally(() => { initPromise = null; });
  }
  if (initPromise) {
    await initPromise;
  }

  if (to.meta.requiresAuth && !store.isLoggedIn) {
    return { name: "login" };
  }
});

export default router;
