<template>
  <div class="email-detail-view">
    <div class="detail-header">
      <button class="back-btn" @click="router.push('/inbox')">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
          <path d="M19 12H5M12 19l-7-7 7-7" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
        返回
      </button>
    </div>

    <div v-if="store.loading.emailDetail" class="loading-state">
      <div class="spinner-large"></div>
    </div>

    <div v-else-if="store.error" class="error-state">
      <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1">
        <circle cx="12" cy="12" r="10"/>
        <line x1="15" y1="9" x2="9" y2="15"/>
        <line x1="9" y1="9" x2="15" y2="15"/>
      </svg>
      <p class="error-text">{{ store.error }}</p>
      <button class="back-btn" @click="router.push('/inbox')">返回收件箱</button>
    </div>

    <div v-else-if="store.currentEmail" class="detail-content">
      <h1 class="detail-subject">{{ store.currentEmail.subject || "（无主题）" }}</h1>

      <div class="detail-meta">
        <div class="meta-row">
          <span class="meta-label">发件人</span>
          <span class="meta-value">{{ store.currentEmail.from }}</span>
        </div>
        <div class="meta-row">
          <span class="meta-label">收件人</span>
          <span class="meta-value">{{ store.currentEmail.to }}</span>
        </div>
        <div class="meta-row">
          <span class="meta-label">日期</span>
          <span class="meta-value">{{ formatDateFull(store.currentEmail.date) }}</span>
        </div>
      </div>

      <div class="detail-body">
        <iframe
          v-if="store.currentEmail.body_html"
          :srcdoc="store.currentEmail.body_html"
          class="html-frame"
          sandbox="allow-same-origin"
        ></iframe>
        <pre v-else class="text-body">{{ store.currentEmail.body_text }}</pre>
      </div>

      <div v-if="store.currentEmail.attachments.length > 0" class="attachments-section">
        <h3 class="attachments-title">
          Attachments ({{ store.currentEmail.attachments.length }})
        </h3>
        <div class="attachments-list">
          <div
            v-for="att in store.currentEmail.attachments"
            :key="att.filename"
            class="attachment-item"
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
              <path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z" stroke-linecap="round" stroke-linejoin="round"/>
              <path d="M14 2v6h6M16 13H8M16 17H8M10 9H8" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            <div class="attachment-info">
              <span class="attachment-name">{{ att.filename }}</span>
              <span class="attachment-size">{{ formatFileSize(att.size) }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="empty-state">
      <p>邮件未找到</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useAccountStore } from "../stores/account";
import { formatFileSize } from "@/lib/utils";

const router = useRouter();
const route = useRoute();
const store = useAccountStore();

onMounted(() => {
  const id = Number(route.params.id);
  if (id) store.fetchEmailDetail(id);
});

function formatDateFull(dateStr: string): string {
  if (!dateStr) return "";
  return new Date(dateStr).toLocaleString("zh-CN", {
    year: "numeric",
    month: "long",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
}
</script>

<style scoped>
.email-detail-view {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.detail-header {
  padding: var(--spacing-md) var(--spacing-xl);
  background: var(--color-surface);
  border-bottom: 1px solid var(--color-border);
  flex-shrink: 0;
}

.back-btn {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  transition: all var(--transition-fast);
}

.back-btn:hover {
  background: var(--color-surface-hover);
  color: var(--color-text-primary);
}

.loading-state {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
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

.spinner-large {
  width: 32px;
  height: 32px;
  border: 3px solid var(--color-border);
  border-top-color: var(--color-accent);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.detail-content {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-xl);
  display: flex;
  flex-direction: column;
  animation: content-enter 0.4s var(--ease-out-expo) both;
}

@keyframes content-enter {
  from {
    opacity: 0;
    transform: translateY(12px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.detail-subject {
  font-size: var(--font-size-xl);
  font-weight: var(--font-weight-semibold);
  margin-bottom: var(--spacing-lg);
  line-height: 1.3;
}

.detail-meta {
  padding: var(--spacing-md);
  background: var(--color-surface);
  border-radius: var(--radius-md);
  margin-bottom: var(--spacing-lg);
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
}

.meta-row {
  display: flex;
  gap: var(--spacing-md);
}

.meta-label {
  font-size: var(--font-size-sm);
  color: var(--color-text-tertiary);
  min-width: 48px;
}

.meta-value {
  font-size: var(--font-size-sm);
  color: var(--color-text-primary);
}

.detail-body {
  background: var(--color-surface);
  border-radius: var(--radius-md);
  overflow: hidden;
  margin-bottom: var(--spacing-lg);
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.html-frame {
  width: 100%;
  flex: 1;
  min-height: 400px;
  border: none;
}

.text-body {
  padding: var(--spacing-lg);
  font-family: var(--font-family);
  font-size: var(--font-size-base);
  line-height: 1.7;
  white-space: pre-wrap;
  word-wrap: break-word;
}

.attachments-section {
  background: var(--color-surface);
  border-radius: var(--radius-md);
  padding: var(--spacing-md);
}

.attachments-title {
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--color-text-secondary);
  margin-bottom: var(--spacing-sm);
}

.attachments-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
}

.attachment-item {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-sm);
  border-radius: var(--radius-sm);
  color: var(--color-text-secondary);
}

.attachment-info {
  display: flex;
  flex-direction: column;
}

.attachment-name {
  font-size: var(--font-size-sm);
  color: var(--color-text-primary);
}

.attachment-size {
  font-size: var(--font-size-xs);
  color: var(--color-text-tertiary);
}

.empty-state {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-text-tertiary);
}
</style>
