<template>
  <div class="settings-view">
    <div class="settings-header">
      <h2 class="settings-title">设置</h2>
    </div>

    <div class="settings-content">
      <section class="section">
        <h3 class="section-title">账户</h3>
        <div class="account-list">
          <div
            v-for="account in store.accounts"
            :key="account.id"
            class="account-card"
            :class="{ active: editingId === account.id }"
            @click="startEdit(account)"
          >
            <div class="account-card-header">
              <div class="account-card-info">
                <div class="account-card-name">
                  {{ account.display_name || account.email }}
                  <span v-if="account.is_default" class="default-badge">默认</span>
                </div>
                <div class="account-card-email">{{ account.email }}</div>
              </div>
              <div class="account-card-actions">
                <button
                  class="action-btn verify"
                  @click.stop="handleVerify(account.id)"
                  :disabled="verifyingId === account.id"
                >
                  {{ verifyingId === account.id ? "验证中..." : "验证" }}
                </button>
                <button
                  class="action-btn delete"
                  @click.stop="handleDelete(account.id)"
                  :disabled="store.accounts.length === 1"
                >
                  删除
                </button>
              </div>
            </div>
            <div class="account-card-meta">
              添加于 {{ formatDate(account.created_at) }}
            </div>
            <div v-if="verifyResults[account.id] !== undefined" class="verify-result" :class="verifyResults[account.id] ? 'success' : 'fail'">
              {{ verifyResults[account.id] ? "连接成功" : "连接失败" }}
            </div>
          </div>
        </div>

        <button class="add-btn" @click="router.push('/login')">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
            <path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          添加账户
        </button>
      </section>

      <transition name="expand">
      <section v-if="editingAccount" class="section">
        <h3 class="section-title">编辑账户</h3>
        <div class="edit-form">
          <div class="form-group">
            <label class="label">显示名称</label>
            <input
              v-model="editForm.display_name"
              type="text"
              class="input"
            />
          </div>
          <div class="form-group">
            <label class="checkbox-label">
              <input type="checkbox" v-model="editForm.is_default" />
              <span>设为默认账户</span>
            </label>
          </div>
          <div class="edit-actions">
            <button class="save-btn" @click="handleSave" :disabled="saving">
              {{ saving ? "保存中..." : "保存更改" }}
            </button>
            <button class="cancel-btn" @click="cancelEdit">取消</button>
          </div>
        </div>
      </section>
      </transition>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed } from "vue";
import { useRouter } from "vue-router";
import { useAccountStore } from "../stores/account";
import { useToastStore } from "../stores/toast";
import { formatDate } from "@/lib/utils";
import type { AccountConfig } from "@/types";

const router = useRouter();
const store = useAccountStore();
const toast = useToastStore();

const editingId = ref<string | null>(null);
const verifyingId = ref<string | null>(null);
const saving = ref(false);
const verifyResults = ref<Record<string, boolean | undefined>>({});

const editForm = reactive({
  display_name: "",
  is_default: false,
});

const editingAccount = computed(() =>
  store.accounts.find((a) => a.id === editingId.value) || null
);

function startEdit(account: AccountConfig) {
  editingId.value = account.id;
  editForm.display_name = account.display_name;
  editForm.is_default = account.is_default;
}

function cancelEdit() {
  editingId.value = null;
}

async function handleSave() {
  if (!editingAccount.value) return;
  saving.value = true;
  try {
    await store.updateAccount({
      ...editingAccount.value,
      display_name: editForm.display_name,
      is_default: editForm.is_default,
    });
    toast.show("账户已更新", "success");
    editingId.value = null;
  } catch {
    // Error handled by store
  } finally {
    saving.value = false;
  }
}

async function handleVerify(accountId: string) {
  verifyingId.value = accountId;
  verifyResults.value[accountId] = undefined;
  try {
    const result = await store.verifyAccount(accountId);
    verifyResults.value[accountId] = result;
    toast.show(result ? "连接成功" : "连接失败", result ? "success" : "error");
  } catch {
    verifyResults.value[accountId] = false;
    toast.show("连接失败", "error");
  } finally {
    verifyingId.value = null;
  }
}

async function handleDelete(accountId: string) {
  if (store.accounts.length === 1) return;
  if (!confirm("确定要删除此账户吗？")) return;
  try {
    await store.removeAccount(accountId);
    toast.show("账户已删除", "success");
    if (editingId.value === accountId) editingId.value = null;
  } catch {
    // Error handled by store
  }
}
</script>

<style scoped>
.settings-view {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.settings-header {
  padding: var(--spacing-lg) var(--spacing-xl);
  background: var(--color-surface);
  border-bottom: 1px solid var(--color-border);
  flex-shrink: 0;
}

.settings-title {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-semibold);
}

.settings-content {
  flex: 1;
  overflow-y: auto;
  padding: var(--spacing-xl);
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xl);
}

.section-title {
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-semibold);
  margin-bottom: var(--spacing-md);
}

.account-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-sm);
  margin-bottom: var(--spacing-md);
}

.account-card {
  padding: var(--spacing-md);
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: all var(--transition-fast);
}

.account-card:hover {
  border-color: var(--color-accent);
}

.account-card.active {
  border-color: var(--color-accent);
  box-shadow: 0 0 0 1px var(--color-accent);
}

.account-card-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--spacing-md);
}

.account-card-name {
  font-size: var(--font-size-base);
  font-weight: var(--font-weight-medium);
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
}

.default-badge {
  font-size: var(--font-size-xs);
  padding: 1px 6px;
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-radius: var(--radius-sm);
  font-weight: var(--font-weight-normal);
}

.account-card-email {
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  margin-top: 2px;
}

.account-card-actions {
  display: flex;
  gap: var(--spacing-xs);
  flex-shrink: 0;
}

.action-btn {
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--radius-sm);
  font-size: var(--font-size-xs);
  transition: all var(--transition-fast);
}

.action-btn.verify {
  color: var(--color-text-secondary);
}

.action-btn.verify:hover:not(:disabled) {
  background: var(--color-surface-hover);
  color: var(--color-text-primary);
}

.action-btn.delete {
  color: var(--color-danger);
}

.action-btn.delete:hover:not(:disabled) {
  background: #fef2f2;
}

.action-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.account-card-meta {
  font-size: var(--font-size-xs);
  color: var(--color-text-tertiary);
  margin-top: var(--spacing-sm);
}

.verify-result {
  font-size: var(--font-size-xs);
  margin-top: var(--spacing-sm);
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--radius-sm);
  animation: fade-in-up 0.3s var(--ease-out-expo);
}

@keyframes fade-in-up {
  from {
    opacity: 0;
    transform: translateY(4px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.expand-enter-active,
.expand-leave-active {
  transition: opacity 0.3s var(--ease-out-expo),
              transform 0.3s var(--ease-out-expo);
  overflow: hidden;
}

.expand-enter-from,
.expand-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}

.verify-result.success {
  background: #f0fdf4;
  color: var(--color-success);
}

.verify-result.fail {
  background: #fef2f2;
  color: var(--color-danger);
}

.add-btn {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-sm) var(--spacing-md);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
  color: var(--color-text-secondary);
  transition: all var(--transition-fast);
}

.add-btn:hover {
  background: var(--color-surface-hover);
  color: var(--color-text-primary);
}

.edit-form {
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  padding: var(--spacing-lg);
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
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

.edit-actions {
  display: flex;
  gap: var(--spacing-sm);
}

.save-btn {
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-radius: var(--radius-md);
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  transition: background var(--transition-fast);
}

.save-btn:hover:not(:disabled) {
  background: var(--color-accent-hover);
}

.save-btn:active:not(:disabled) {
  transform: scale(0.98);
}

.save-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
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
</style>
