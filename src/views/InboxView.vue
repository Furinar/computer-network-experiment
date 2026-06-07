<template>
  <div class="inbox-view">
    <div class="inbox-header">
      <h2 class="inbox-title">收件箱</h2>
      <div class="inbox-actions">
        <div class="search-box">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <circle cx="11" cy="11" r="8"/>
            <path d="M21 21l-4.35-4.35" stroke-linecap="round"/>
          </svg>
          <input
            v-model="searchQuery"
            type="text"
            placeholder="搜索邮件..."
            class="search-input"
            @input="handleSearch"
          />
        </div>
        <button class="refresh-btn" @click="handleRefresh" :disabled="store.loading.emails">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" :class="{ spinning: store.loading.emails }">
            <path d="M1 4v6h6M23 20v-6h-6" stroke-linecap="round" stroke-linejoin="round"/>
            <path d="M20.49 9A9 9 0 005.64 5.64L1 10m22 4l-4.64 4.36A9 9 0 013.51 15" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
        </button>
      </div>
    </div>

    <div v-if="store.loading.emails && store.currentEmails.length === 0" class="loading-state">
      <div class="skeleton" v-for="i in 8" :key="i">
        <div class="skeleton-avatar"></div>
        <div class="skeleton-content">
          <div class="skeleton-line short"></div>
          <div class="skeleton-line long"></div>
        </div>
      </div>
    </div>

    <div v-else-if="store.error" class="error-state">
      <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1">
        <circle cx="12" cy="12" r="10"/>
        <line x1="15" y1="9" x2="9" y2="15"/>
        <line x1="9" y1="9" x2="15" y2="15"/>
      </svg>
      <p class="error-text">{{ store.error }}</p>
      <button class="refresh-link" @click="handleRefresh">重试</button>
    </div>

    <div v-else-if="store.currentEmails.length === 0" class="empty-state">
      <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1">
        <path d="M3 8l9-5 9 5v10a2 2 0 01-2 2H5a2 2 0 01-2-2V8z" stroke-linecap="round" stroke-linejoin="round"/>
        <path d="M3 8l9 5 9-5" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
      <p>暂无邮件</p>
      <button class="refresh-link" @click="handleRefresh">刷新获取邮件</button>
    </div>

    <transition-group v-else name="email-list" tag="div" class="email-list">
      <div
        v-for="(email, index) in store.currentEmails"
        :key="email.id"
        class="email-item"
        :class="{ unread: !email.is_read }"
        :style="{ '--item-index': index }"
        @click="router.push(`/inbox/${email.id}`)"
      >
        <div class="email-avatar">
          {{ extractName(email.from).charAt(0).toUpperCase() }}
        </div>
        <div class="email-content">
          <div class="email-top">
            <span class="email-from" :class="{ unread: !email.is_read }">
              {{ extractName(email.from) }}
            </span>
            <span class="email-date">{{ formatDate(email.date) }}</span>
          </div>
          <div class="email-subject" :class="{ unread: !email.is_read }">
            {{ email.subject || "(No subject)" }}
          </div>
          <div class="email-preview">{{ email.preview }}</div>
        </div>
        <div v-if="email.has_attachments" class="email-attachment-indicator">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path d="M21.44 11.05l-9.19 9.19a6 6 0 01-8.49-8.49l9.19-9.19a4 4 0 015.66 5.66l-9.2 9.19a2 2 0 01-2.83-2.83l8.49-8.48" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
        </div>
      </div>
    </transition-group>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from "vue";
import { useRouter } from "vue-router";
import { useAccountStore } from "../stores/account";
import { formatDate, extractName, debounce } from "@/lib/utils";

const router = useRouter();
const store = useAccountStore();
const searchQuery = ref("");

onMounted(() => {
  if (store.activeAccountId && store.currentEmails.length === 0) {
    store.fetchEmails();
  }
});

// 监听账号切换，自动刷新邮件列表
watch(() => store.activeAccountId, (newId) => {
  if (newId) {
    searchQuery.value = "";
    store.fetchEmails();
  }
});

const handleSearch = debounce(() => {
  store.fetchEmails(searchQuery.value || undefined);
}, 300);

function handleRefresh() {
  store.clearError();
  store.clearEmailCache();
  store.fetchEmails(searchQuery.value || undefined);
}
</script>

<style scoped>
.inbox-view {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.inbox-header {
  padding: var(--spacing-lg) var(--spacing-xl);
  background: var(--color-surface);
  border-bottom: 1px solid var(--color-border);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-md);
  flex-shrink: 0;
}

.inbox-title {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-semibold);
}

.inbox-actions {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
}

.search-box {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-xs) var(--spacing-sm);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-bg);
  transition: border-color var(--transition-fast);
}

.search-box:focus-within {
  border-color: var(--color-accent);
}

.search-box svg {
  color: var(--color-text-tertiary);
  flex-shrink: 0;
}

.search-input {
  border: none;
  background: none;
  outline: none;
  font-size: var(--font-size-sm);
  width: 200px;
  color: var(--color-text-primary);
}

.refresh-btn {
  padding: var(--spacing-xs);
  border-radius: var(--radius-md);
  color: var(--color-text-secondary);
  transition: all var(--transition-fast);
}

.refresh-btn:hover:not(:disabled) {
  background: var(--color-surface-hover);
  color: var(--color-text-primary);
}

.spinning {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.loading-state {
  padding: var(--spacing-md);
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
}

.skeleton {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-md);
}

.skeleton-avatar {
  width: 36px;
  height: 36px;
  border-radius: 50%;
  background: linear-gradient(
    90deg,
    var(--color-border-light) 25%,
    var(--color-bg) 50%,
    var(--color-border-light) 75%
  );
  background-size: 200% 100%;
  animation: shimmer var(--duration-skeleton) ease-in-out infinite;
  flex-shrink: 0;
}

.skeleton-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.skeleton-line {
  height: 12px;
  border-radius: 6px;
  background: linear-gradient(
    90deg,
    var(--color-border-light) 25%,
    var(--color-bg) 50%,
    var(--color-border-light) 75%
  );
  background-size: 200% 100%;
  animation: shimmer var(--duration-skeleton) ease-in-out infinite;
}

.skeleton-line.short { width: 40%; }
.skeleton-line.long { width: 80%; }

@keyframes shimmer {
  0% { background-position: -200% 0; }
  100% { background-position: 200% 0; }
}

.empty-state {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-md);
  color: var(--color-text-tertiary);
}

.empty-state svg {
  opacity: 0.3;
}

.refresh-link {
  color: var(--color-text-secondary);
  font-size: var(--font-size-sm);
  text-decoration: underline;
  transition: color var(--transition-fast);
}

.refresh-link:hover {
  color: var(--color-text-primary);
}

.error-state {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-md);
  color: var(--color-danger);
}

.error-state svg {
  opacity: 0.5;
}

.error-text {
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  max-width: 400px;
  text-align: center;
  word-break: break-all;
}

.email-list {
  flex: 1;
  overflow-y: auto;
}

.email-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
  padding: var(--spacing-md) var(--spacing-xl);
  border-bottom: 1px solid var(--color-border-light);
  cursor: pointer;
  transition: background var(--transition-fast);
}

.email-item:hover {
  background: var(--color-surface-hover);
}

.email-avatar {
  width: 36px;
  height: 36px;
  border-radius: 50%;
  background: var(--color-accent-light);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text-secondary);
  flex-shrink: 0;
}

.email-content {
  flex: 1;
  min-width: 0;
}

.email-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-sm);
  margin-bottom: 2px;
}

.email-from {
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.email-from.unread {
  font-weight: var(--font-weight-semibold);
  color: var(--color-text-primary);
}

.email-date {
  font-size: var(--font-size-xs);
  color: var(--color-text-tertiary);
  white-space: nowrap;
  flex-shrink: 0;
}

.email-subject {
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  margin-bottom: 2px;
}

.email-subject.unread {
  font-weight: var(--font-weight-medium);
  color: var(--color-text-primary);
}

.email-preview {
  font-size: var(--font-size-xs);
  color: var(--color-text-tertiary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.email-attachment-indicator {
  color: var(--color-text-tertiary);
  flex-shrink: 0;
}

/* Email list stagger animation */
.email-list-enter-active {
  transition: opacity 0.4s var(--ease-out-expo),
              transform 0.4s var(--ease-out-expo);
  transition-delay: calc(var(--item-index, 0) * 30ms);
}

.email-list-enter-from {
  opacity: 0;
  transform: translateY(8px);
}

.email-list-move {
  transition: transform 0.3s var(--ease-out-expo);
}
</style>
