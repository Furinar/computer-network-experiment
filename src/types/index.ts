export interface ProviderPreset {
  id: string;
  name: string;
  smtp_host: string;
  smtp_port: number;
  pop3_host: string;
  pop3_port: number;
  smtp_encryption: string;
  pop3_encryption: string;
}

export interface AccountConfig {
  id: string;
  email: string;
  display_name: string;
  provider_id: string;
  smtp_host: string;
  smtp_port: number;
  pop3_host: string;
  pop3_port: number;
  smtp_encryption: string;
  is_default: boolean;
  created_at: string;
}

export interface EmailSummary {
  id: number;
  from: string;
  to: string;
  subject: string;
  date: string;
  is_read: boolean;
  has_attachments: boolean;
  preview: string;
}

export interface Attachment {
  filename: string;
  content_type: string;
  size: number;
}

export interface Email {
  id: number;
  from: string;
  to: string;
  subject: string;
  date: string;
  body_text: string;
  body_html: string | null;
  attachments: Attachment[];
  is_read: boolean;
}

export interface SendEmailRequest {
  account_id: string;
  to: string[];
  cc: string[];
  subject: string;
  body: string;
  attachments: AttachmentFile[];
}

export interface AttachmentFile {
  filename: string;
  path: string;
}

export interface SentEmail {
  id: string;
  account_id: string;
  from: string;
  to: string[];
  cc: string[];
  subject: string;
  body: string;
  sent_at: string;
}
