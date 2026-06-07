import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type {
  AccountConfig,
  EmailSummary,
  Email,
  ProviderPreset,
  SendEmailRequest,
  SentEmail,
} from "@/types";
import { ipc } from "@/lib/ipc";

export const useAccountStore = defineStore("account", () => {
  const accounts = ref<AccountConfig[]>([]);
  const activeAccountId = ref<string | null>(null);
  const emailCache = ref<Map<string, EmailSummary[]>>(new Map());
  const searchResults = ref<EmailSummary[] | null>(null);
  const currentEmail = ref<Email | null>(null);
  const providers = ref<ProviderPreset[]>([]);
  const sentEmails = ref<SentEmail[]>([]);

  const loading = ref({
    accounts: false,
    emails: false,
    emailDetail: false,
    sending: false,
    addingAccount: false,
    sentEmails: false,
  });

  const error = ref<string | null>(null);

  const activeAccount = computed(() =>
    accounts.value.find((a) => a.id === activeAccountId.value) || null
  );

  const currentEmails = computed(() => {
    if (searchResults.value) return searchResults.value;
    if (!activeAccountId.value) return [];
    return emailCache.value.get(activeAccountId.value) || [];
  });

  const isLoggedIn = computed(() => accounts.value.length > 0);

  async function init() {
    loading.value.accounts = true;
    try {
      accounts.value = await ipc.getAccounts();
      if (accounts.value.length > 0) {
        const defaultAcc = accounts.value.find((a) => a.is_default);
        activeAccountId.value = defaultAcc?.id || accounts.value[0].id;
      }
    } catch (e: any) {
      error.value = e.toString();
    } finally {
      loading.value.accounts = false;
    }
  }

  async function fetchProviders() {
    try {
      providers.value = await ipc.getProviderPresets();
    } catch (e: any) {
      error.value = e.toString();
    }
  }

  async function addAccount(
    params: {
      emailAddr: string;
      authCode: string;
      displayName: string;
      providerId: string;
      smtpHost: string;
      smtpPort: number;
      pop3Host: string;
      pop3Port: number;
      smtpEncryption: string;
      isDefault: boolean;
    }
  ) {
    loading.value.addingAccount = true;
    error.value = null;
    try {
      const config = await ipc.addAccount(params);
      accounts.value.push(config);
      activeAccountId.value = config.id;
      return config;
    } catch (e: any) {
      error.value = e.toString();
      throw e;
    } finally {
      loading.value.addingAccount = false;
    }
  }

  async function removeAccount(accountId: string) {
    error.value = null;
    try {
      await ipc.removeAccount(accountId);
      accounts.value = accounts.value.filter((a) => a.id !== accountId);
      emailCache.value.delete(accountId);
      if (activeAccountId.value === accountId) {
        activeAccountId.value = accounts.value[0]?.id || null;
      }
    } catch (e: any) {
      error.value = e.toString();
      throw e;
    }
  }

  async function switchAccount(accountId: string) {
    error.value = null;
    try {
      await ipc.switchAccount(accountId);
      activeAccountId.value = accountId;
      if (!emailCache.value.has(accountId)) {
        await fetchEmails();
      }
    } catch (e: any) {
      error.value = e.toString();
      throw e;
    }
  }

  async function fetchEmails(search?: string) {
    if (!activeAccountId.value) return;
    loading.value.emails = true;
    error.value = null;
    try {
      const emails = await ipc.fetchEmails(activeAccountId.value, search);
      if (search) {
        searchResults.value = emails;
      } else {
        emailCache.value.set(activeAccountId.value, emails);
        searchResults.value = null;
      }
    } catch (e: any) {
      error.value = e.toString();
    } finally {
      loading.value.emails = false;
    }
  }

  async function fetchEmailDetail(emailId: number) {
    if (!activeAccountId.value) return;
    loading.value.emailDetail = true;
    error.value = null;
    currentEmail.value = null;
    try {
      currentEmail.value = await ipc.fetchEmailDetail(
        activeAccountId.value,
        emailId
      );
      await ipc.markEmailRead(activeAccountId.value, emailId, true);
      const cached = emailCache.value.get(activeAccountId.value);
      if (cached) {
        const idx = cached.findIndex((e) => e.id === emailId);
        if (idx !== -1) {
          cached[idx] = { ...cached[idx], is_read: true };
        }
      }
    } catch (e: any) {
      error.value = e.toString();
    } finally {
      loading.value.emailDetail = false;
    }
  }

  async function sendEmail(req: SendEmailRequest) {
    loading.value.sending = true;
    error.value = null;
    try {
      await ipc.sendEmail(req);
    } catch (e: any) {
      error.value = e.toString();
      throw e;
    } finally {
      loading.value.sending = false;
    }
  }

  async function verifyAccount(accountId: string): Promise<boolean> {
    try {
      return await ipc.verifyAccount(accountId);
    } catch (e: any) {
      error.value = e.toString();
      return false;
    }
  }

  async function fetchSentEmails() {
    loading.value.sentEmails = true;
    error.value = null;
    try {
      sentEmails.value = await ipc.getSentEmails(activeAccountId.value || undefined);
    } catch (e: any) {
      error.value = e.toString();
    } finally {
      loading.value.sentEmails = false;
    }
  }

  async function updateAccount(config: AccountConfig) {
    error.value = null;
    try {
      const updated = await ipc.updateAccount(config);
      const idx = accounts.value.findIndex((a) => a.id === config.id);
      if (idx !== -1) accounts.value[idx] = updated;
      return updated;
    } catch (e: any) {
      error.value = e.toString();
      throw e;
    }
  }

  function clearError() {
    error.value = null;
  }

  function clearEmailCache(accountId?: string) {
    searchResults.value = null;
    if (accountId) {
      emailCache.value.delete(accountId);
    } else if (activeAccountId.value) {
      emailCache.value.delete(activeAccountId.value);
    }
  }

  return {
    accounts,
    activeAccountId,
    emailCache,
    currentEmail,
    providers,
    sentEmails,
    loading,
    error,
    activeAccount,
    currentEmails,
    isLoggedIn,
    init,
    fetchProviders,
    addAccount,
    removeAccount,
    switchAccount,
    fetchEmails,
    fetchEmailDetail,
    sendEmail,
    verifyAccount,
    updateAccount,
    fetchSentEmails,
    clearError,
    clearEmailCache,
  };
});
