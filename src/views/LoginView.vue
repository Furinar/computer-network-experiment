<template>
  <div class="login-view">
    <div class="login-card">
      <h1 class="login-title">信笺</h1>
      <p class="login-subtitle">添加邮箱账户</p>

      <form @submit.prevent="handleSubmit" class="login-form">
        <ProviderSelect
          :providers="store.providers"
          v-model="form.provider_id"
          @select="handleProviderSelect"
        />

        <div class="form-group">
          <label class="label">邮箱</label>
          <input
            v-model="form.email"
            type="email"
            class="input"
            placeholder="your@email.com"
            required
          />
        </div>

        <div class="form-group">
          <label class="label">授权码</label>
          <input
            v-model="form.auth_code"
            type="password"
            class="input"
            placeholder="邮箱服务商提供的授权码"
            required
          />
        </div>

        <div class="form-group">
          <label class="label">显示名称</label>
          <input
            v-model="form.display_name"
            type="text"
            class="input"
            placeholder="您的名称（可选）"
          />
        </div>

        <template v-if="form.provider_id === 'custom'">
          <div class="form-row">
            <div class="form-group">
              <label class="label">SMTP 主机</label>
              <input v-model="form.smtp_host" class="input" required />
            </div>
            <div class="form-group">
              <label class="label">SMTP 端口</label>
              <input v-model.number="form.smtp_port" type="number" class="input" required />
            </div>
          </div>
          <div class="form-row">
            <div class="form-group">
              <label class="label">POP3 主机</label>
              <input v-model="form.pop3_host" class="input" required />
            </div>
            <div class="form-group">
              <label class="label">POP3 端口</label>
              <input v-model.number="form.pop3_port" type="number" class="input" required />
            </div>
          </div>
          <div class="form-group">
            <label class="label">SMTP 加密方式</label>
            <select v-model="form.smtp_encryption" class="input">
              <option value="ssl">SSL</option>
              <option value="starttls">STARTTLS</option>
            </select>
          </div>
        </template>

        <label class="checkbox-label">
          <input type="checkbox" v-model="form.is_default" />
          <span>设为默认账户</span>
        </label>

        <div v-if="store.error" class="error-message">
          {{ store.error }}
        </div>

        <button type="submit" class="submit-btn" :disabled="store.loading.addingAccount">
          <span v-if="store.loading.addingAccount" class="spinner"></span>
          {{ store.loading.addingAccount ? "验证中..." : "添加账户" }}
        </button>
      </form>

      <button v-if="store.accounts.length > 0" class="back-btn" @click="router.push('/inbox')">
        返回收件箱
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, reactive } from "vue";
import { useRouter } from "vue-router";
import { useAccountStore } from "../stores/account";
import { useToastStore } from "../stores/toast";
import ProviderSelect from "../components/ProviderSelect.vue";
import type { ProviderPreset } from "@/types";

const router = useRouter();
const store = useAccountStore();
const toast = useToastStore();

const form = reactive({
  provider_id: "",
  email: "",
  auth_code: "",
  display_name: "",
  smtp_host: "",
  smtp_port: 465,
  pop3_host: "",
  pop3_port: 995,
  smtp_encryption: "ssl",
  is_default: false,
});

onMounted(() => {
  store.fetchProviders();
  store.clearError();
});

function handleProviderSelect(preset: ProviderPreset) {
  form.smtp_host = preset.smtp_host;
  form.smtp_port = preset.smtp_port;
  form.pop3_host = preset.pop3_host;
  form.pop3_port = preset.pop3_port;
  form.smtp_encryption = preset.smtp_encryption;
}

async function handleSubmit() {
  try {
    await store.addAccount({
      emailAddr: form.email,
      authCode: form.auth_code,
      displayName: form.display_name || form.email.split("@")[0],
      providerId: form.provider_id,
      smtpHost: form.smtp_host,
      smtpPort: form.smtp_port,
      pop3Host: form.pop3_host,
      pop3Port: form.pop3_port,
      smtpEncryption: form.smtp_encryption,
      isDefault: form.is_default,
    });
    toast.show("账户添加成功", "success");
    router.push("/inbox");
  } catch {
    // Error is handled by store
  }
}
</script>

<style scoped>
.login-view {
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-bg);
}

.login-card {
  width: 100%;
  max-width: 420px;
  padding: var(--spacing-2xl);
  background: var(--color-surface);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
  animation: card-enter 0.5s var(--ease-out-expo) both;
}

@keyframes card-enter {
  from {
    opacity: 0;
    transform: translateY(16px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

.login-title {
  font-size: 2rem;
  font-weight: var(--font-weight-semibold);
  letter-spacing: -1px;
  margin-bottom: var(--spacing-xs);
}

.login-subtitle {
  color: var(--color-text-secondary);
  margin-bottom: var(--spacing-xl);
}

.login-form {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
}

.form-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--spacing-md);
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
  width: 100%;
}

.input:focus {
  border-color: var(--color-accent);
  box-shadow: 0 0 0 3px rgba(45, 45, 45, 0.08);
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  cursor: pointer;
}

.checkbox-label input[type="checkbox"] {
  accent-color: var(--color-accent);
}

.error-message {
  padding: var(--spacing-sm) var(--spacing-md);
  background: #fef2f2;
  color: var(--color-danger);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
}

.submit-btn {
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-radius: var(--radius-md);
  font-size: var(--font-size-base);
  font-weight: var(--font-weight-medium);
  transition: background var(--transition-fast);
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-sm);
}

.submit-btn:hover:not(:disabled) {
  background: var(--color-accent-hover);
}

.submit-btn:active:not(:disabled) {
  transform: scale(0.98);
}

.submit-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.spinner {
  width: 16px;
  height: 16px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-top-color: white;
  border-radius: 50%;
  animation: spin 0.6s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.back-btn {
  margin-top: var(--spacing-md);
  padding: var(--spacing-sm);
  color: var(--color-text-secondary);
  font-size: var(--font-size-sm);
  text-align: center;
  transition: color var(--transition-fast);
}

.back-btn:hover {
  color: var(--color-text-primary);
}
</style>
