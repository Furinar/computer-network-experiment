import { invoke } from "@tauri-apps/api/core";
import type {
  ProviderPreset,
  AccountConfig,
  EmailSummary,
  Email,
  SendEmailRequest,
  SentEmail,
} from "@/types";

export const ipc = {
  getProviderPresets(): Promise<ProviderPreset[]> {
    return invoke("get_provider_presets");
  },

  addAccount(params: {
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
  }): Promise<AccountConfig> {
    return invoke("add_account", params);
  },

  removeAccount(accountId: string): Promise<void> {
    return invoke("remove_account", { accountId });
  },

  getAccounts(): Promise<AccountConfig[]> {
    return invoke("get_accounts");
  },

  switchAccount(accountId: string): Promise<void> {
    return invoke("switch_account", { accountId });
  },

  updateAccount(config: AccountConfig): Promise<AccountConfig> {
    return invoke("update_account", { config });
  },

  verifyAccount(accountId: string): Promise<boolean> {
    return invoke("verify_account", { accountId });
  },

  sendEmail(req: SendEmailRequest): Promise<void> {
    return invoke("send_email", { req });
  },

  fetchEmails(accountId: string, search?: string): Promise<EmailSummary[]> {
    return invoke("fetch_emails", {
      accountId,
      search: search || null,
    });
  },

  fetchEmailDetail(accountId: string, emailId: number): Promise<Email> {
    return invoke("fetch_email_detail", {
      accountId,
      emailId,
    });
  },

  markEmailRead(
    accountId: string,
    emailId: number,
    isRead: boolean
  ): Promise<void> {
    return invoke("mark_email_read", {
      accountId,
      emailId,
      isRead,
    });
  },

  saveCredential(accountId: string, authCode: string): Promise<void> {
    return invoke("save_credential", {
      accountId,
      authCode,
    });
  },

  getCredential(accountId: string): Promise<string> {
    return invoke("get_credential", { accountId });
  },

  deleteCredential(accountId: string): Promise<void> {
    return invoke("delete_credential", { accountId });
  },

  getSentEmails(accountId?: string): Promise<SentEmail[]> {
    return invoke("get_sent_emails", {
      accountId: accountId || null,
    });
  },
};
