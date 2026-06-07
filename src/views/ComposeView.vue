<template>
  <div class="compose-view">
    <div class="compose-header">
      <h2 class="compose-title">新邮件</h2>
    </div>

    <form @submit.prevent="handleSubmit" class="compose-form">
      <div class="form-group">
        <label class="label">收件人</label>
        <input
          v-model="form.to"
          type="text"
          class="input"
          placeholder="recipient@example.com（逗号分隔）"
          required
        />
      </div>

      <div class="form-group">
        <label class="label">抄送</label>
        <input
          v-model="form.cc"
          type="text"
          class="input"
          placeholder="cc@example.com（逗号分隔，可选）"
        />
      </div>

      <div class="form-group">
        <label class="label">主题</label>
        <input
          v-model="form.subject"
          type="text"
          class="input"
          placeholder="邮件主题"
          required
        />
      </div>

      <div class="form-group body-group">
        <label class="label">正文</label>
        <textarea
          v-model="form.body"
          class="textarea"
          placeholder="撰写邮件内容..."
          required
        ></textarea>
      </div>

      <div class="attachments-area">
        <button type="button" class="attach-btn" @click="pickFiles">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path d="M21.44 11.05l-9.19 9.19a6 6 0 01-8.49-8.49l9.19-9.19a4 4 0 015.66 5.66l-9.2 9.19a2 2 0 01-2.83-2.83l8.49-8.48" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
          添加附件
        </button>
        <div v-if="attachments.length > 0" class="attachment-list">
          <div v-for="(att, i) in attachments" :key="i" class="attachment-tag">
            <span>{{ att.filename }}</span>
            <button type="button" class="remove-btn" @click="attachments.splice(i, 1)">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round" stroke-linejoin="round"/>
              </svg>
            </button>
          </div>
        </div>
      </div>

      <div v-if="error" class="error-message">{{ error }}</div>

      <div class="compose-actions">
        <button type="button" class="cancel-btn" @click="router.push('/inbox')">取消</button>
        <button type="submit" class="send-btn" :disabled="store.loading.sending">
          <span v-if="store.loading.sending" class="spinner"></span>
          {{ store.loading.sending ? "发送中..." : "发送邮件" }}
        </button>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from "vue";
import { useRouter } from "vue-router";
import { useAccountStore } from "../stores/account";
import { useToastStore } from "../stores/toast";
import type { AttachmentFile } from "@/types";
import { open } from "@tauri-apps/plugin-dialog";

const router = useRouter();
const store = useAccountStore();
const toast = useToastStore();
const error = ref<string | null>(null);

const form = reactive({
  to: "",
  cc: "",
  subject: "",
  body: "",
});

const attachments = ref<AttachmentFile[]>([]);

async function pickFiles() {
  try {
    const files = await open({ multiple: true, directory: false });
    if (files) {
      const paths = Array.isArray(files) ? files : [files];
      for (const path of paths) {
        const filename = path.split(/[/\\]/).pop() || path;
        attachments.value.push({ filename, path });
      }
    }
  } catch {
    // User cancelled
  }
}

async function handleSubmit() {
  if (!store.activeAccountId) return;
  error.value = null;

  try {
    const toList = form.to.split(",").map((s) => s.trim()).filter(Boolean);
    const ccList = form.cc.split(",").map((s) => s.trim()).filter(Boolean);

    await store.sendEmail({
      account_id: store.activeAccountId,
      to: toList,
      cc: ccList,
      subject: form.subject,
      body: form.body,
      attachments: attachments.value,
    });

    toast.show("邮件发送成功", "success");
    router.push("/inbox");
  } catch (e: any) {
    error.value = store.error || "邮件发送失败";
  }
}
</script>

<style scoped>
.compose-view {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.compose-header {
  padding: var(--spacing-lg) var(--spacing-xl);
  background: var(--color-surface);
  border-bottom: 1px solid var(--color-border);
  flex-shrink: 0;
}

.compose-title {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-semibold);
}

.compose-form {
  flex: 1;
  padding: var(--spacing-xl);
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
  overflow-y: auto;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
}

.body-group {
  flex: 1;
  min-height: 0;
}

.label {
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--color-text-secondary);
}

.input {
  padding: var(--spacing-sm) var(--spacing-md);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  color: var(--color-text-primary);
  font-size: var(--font-size-base);
  outline: none;
  transition: border-color var(--transition-fast);
}

.input:focus {
  border-color: var(--color-accent);
  box-shadow: 0 0 0 3px rgba(45, 45, 45, 0.08);
}

.textarea {
  flex: 1;
  padding: var(--spacing-md);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  color: var(--color-text-primary);
  font-size: var(--font-size-base);
  line-height: 1.6;
  outline: none;
  resize: none;
  transition: border-color var(--transition-fast);
  min-height: 200px;
}

.textarea:focus {
  border-color: var(--color-accent);
  box-shadow: 0 0 0 3px rgba(45, 45, 45, 0.08);
}

.attachments-area {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
}

.attach-btn {
  display: inline-flex;
  align-items: center;
  gap: var(--spacing-xs);
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  transition: all var(--transition-fast);
  align-self: flex-start;
}

.attach-btn:hover {
  background: var(--color-surface-hover);
  color: var(--color-text-primary);
}

.attachment-list {
  display: flex;
  flex-wrap: wrap;
  gap: var(--spacing-xs);
}

.attachment-tag {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  padding: var(--spacing-xs) var(--spacing-sm);
  background: var(--color-accent-light);
  border-radius: var(--radius-sm);
  font-size: var(--font-size-xs);
}

.remove-btn {
  display: flex;
  color: var(--color-text-tertiary);
  transition: color var(--transition-fast);
}

.remove-btn:hover {
  color: var(--color-danger);
}

.error-message {
  padding: var(--spacing-sm) var(--spacing-md);
  background: #fef2f2;
  color: var(--color-danger);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
}

.compose-actions {
  display: flex;
  justify-content: flex-end;
  gap: var(--spacing-sm);
  padding-top: var(--spacing-md);
  border-top: 1px solid var(--color-border-light);
  flex-shrink: 0;
}

.cancel-btn {
  padding: var(--spacing-sm) var(--spacing-md);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  transition: all var(--transition-fast);
}

.cancel-btn:hover {
  background: var(--color-surface-hover);
  color: var(--color-text-primary);
}

.send-btn {
  padding: var(--spacing-sm) var(--spacing-lg);
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  transition: background var(--transition-fast);
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
}

.send-btn:hover:not(:disabled) {
  background: var(--color-accent-hover);
}

.send-btn:active:not(:disabled) {
  transform: scale(0.98);
}

.send-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.spinner {
  width: 14px;
  height: 14px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-top-color: white;
  border-radius: 50%;
  animation: spin 0.6s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}
</style>
