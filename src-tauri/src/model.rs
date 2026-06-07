use serde::{Deserialize, Serialize};

/// 邮箱服务商预设
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderPreset {
    pub id: String,
    pub name: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub pop3_host: String,
    pub pop3_port: u16,
    pub smtp_encryption: String,
    pub pop3_encryption: String,
}

/// 账号配置（多账号核心）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountConfig {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub provider_id: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub pop3_host: String,
    pub pop3_port: u16,
    pub smtp_encryption: String,
    pub is_default: bool,
    pub created_at: String,
}

/// 邮件摘要（列表展示用）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailSummary {
    pub id: u32,
    pub from: String,
    pub to: String,
    pub subject: String,
    pub date: String,
    pub is_read: bool,
    pub has_attachments: bool,
    pub preview: String,
}

/// 附件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub filename: String,
    pub content_type: String,
    pub size: u64,
}

/// 完整邮件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email {
    pub id: u32,
    pub from: String,
    pub to: String,
    pub subject: String,
    pub date: String,
    pub body_text: String,
    pub body_html: Option<String>,
    pub attachments: Vec<Attachment>,
    pub is_read: bool,
}

/// 发送邮件请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmailRequest {
    pub account_id: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub subject: String,
    pub body: String,
    pub attachments: Vec<AttachmentFile>,
}

/// 附件文件（发送时用）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentFile {
    pub filename: String,
    pub path: String,
}

/// 已发送邮件记录（本地存储）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentEmail {
    pub id: String,
    pub account_id: String,
    pub from: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub subject: String,
    pub body: String,
    pub sent_at: String,
}
