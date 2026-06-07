use crate::error::AppError;
use crate::model::{AccountConfig, Attachment, Email, EmailSummary, SendEmailRequest};
use async_native_tls::TlsConnector;
use lettre::message::header::ContentType;
use lettre::message::{Attachment as LettreAttachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use mail_parser::{MessageParser, MimeHeaders};
use std::time::Duration;

/// 验证账号连接（SMTP test_connection）
pub fn verify(config: &AccountConfig, auth_code: &str) -> Result<(), AppError> {
    let creds = Credentials::new(config.email.clone(), auth_code.to_string());
    let mailer = build_smtp_transport(config, creds)?;
    mailer
        .test_connection()
        .map_err(|e| AppError::Smtp(e.to_string()))?;
    Ok(())
}

/// 验证 POP3 连接
pub async fn verify_pop3(config: &AccountConfig, auth_code: &str) -> Result<(), AppError> {
    let result = tokio::time::timeout(Duration::from_secs(15), async {
        let tls = TlsConnector::new();
        let mut client = async_pop::connect(
            (config.pop3_host.as_str(), config.pop3_port),
            config.pop3_host.as_str(),
            &tls,
        )
        .await
        .map_err(|e| AppError::Pop3(format!("POP3 连接失败: {}", e)))?;

        client
            .login(&config.email, auth_code)
            .await
            .map_err(|e| AppError::Pop3(format!("POP3 登录失败: {}", e)))?;

        Ok(())
    })
    .await;

    match result {
        Ok(inner) => inner,
        Err(_) => Err(AppError::Pop3("POP3 连接超时（15秒）".to_string())),
    }
}

/// 发送邮件（含附件）
pub fn send(
    config: &AccountConfig,
    auth_code: &str,
    req: &SendEmailRequest,
) -> Result<(), AppError> {
    let mut builder = Message::builder()
        .from(config.email.parse::<Mailbox>()?);

    for to in &req.to {
        builder = builder.to(to.parse::<Mailbox>()?);
    }
    for cc in &req.cc {
        builder = builder.cc(cc.parse::<Mailbox>()?);
    }

    builder = builder.subject(&req.subject);

    let message = if req.attachments.is_empty() {
        builder.body(req.body.clone())?
    } else {
        let text_part = SinglePart::builder()
            .header(ContentType::TEXT_PLAIN)
            .body(req.body.clone());

        let mut multipart = MultiPart::mixed().singlepart(text_part);

        for att in &req.attachments {
            let data = std::fs::read(&att.path)?;
            let content_type = guess_content_type(&att.filename);
            let part = LettreAttachment::new(att.filename.clone())
                .body(data, content_type);
            multipart = multipart.singlepart(part);
        }

        builder.multipart(multipart)?
    };

    let creds = Credentials::new(config.email.clone(), auth_code.to_string());
    let mailer = build_smtp_transport(config, creds)?;
    mailer
        .send(&message)
        .map_err(|e| AppError::Smtp(e.to_string()))?;
    Ok(())
}

/// 拉取邮件列表（POP3）
pub async fn fetch_list(
    config: &AccountConfig,
    auth_code: &str,
) -> Result<Vec<EmailSummary>, AppError> {
    let result = tokio::time::timeout(Duration::from_secs(30), async {
        let tls = TlsConnector::new();
        let mut client = async_pop::connect(
            (config.pop3_host.as_str(), config.pop3_port),
            config.pop3_host.as_str(),
            &tls,
        )
        .await
        .map_err(|e| AppError::Pop3(e.to_string()))?;

        client
            .login(&config.email, auth_code)
            .await
            .map_err(|e| AppError::Pop3(e.to_string()))?;

        let stat = client
            .stat()
            .await
            .map_err(|e| AppError::Pop3(e.to_string()))?;

        let count: usize = format!("{}", stat.counter()).parse().unwrap_or(0);
        let mut emails = Vec::with_capacity(count);

        for i in 1..=count {
            // 使用 TOP 命令只获取头部+少量正文，比 RETR 快很多
            let raw = client
                .top(i, 10)
                .await
                .map_err(|e| AppError::Pop3(e.to_string()))?;

            if let Some(msg) = MessageParser::default().parse(&raw) {
                let from = address_to_string(msg.from());
                let to = address_to_string(msg.to());
                let subject = msg.subject().unwrap_or("(无主题)").to_string();
                let date = msg
                    .date()
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default();
                let preview = msg
                    .body_preview(100)
                    .map(|s| s.to_string())
                    .unwrap_or_default();
                let has_attachments = msg.attachment_count() > 0;

                emails.push(EmailSummary {
                    id: i as u32,
                    from,
                    to,
                    subject,
                    date,
                    is_read: false,
                    has_attachments,
                    preview,
                });
            }
        }

        // 最新的邮件排在前面
        emails.reverse();

        Ok(emails)
    })
    .await;

    match result {
        Ok(inner) => inner,
        Err(_) => Err(AppError::Pop3("POP3 操作超时（30秒）".to_string())),
    }
}

/// 拉取单封邮件详情
pub async fn fetch_detail(
    config: &AccountConfig,
    auth_code: &str,
    email_id: u32,
) -> Result<Email, AppError> {
    let result = tokio::time::timeout(Duration::from_secs(30), async {
        let tls = TlsConnector::new();
        let mut client = async_pop::connect(
            (config.pop3_host.as_str(), config.pop3_port),
            config.pop3_host.as_str(),
            &tls,
        )
        .await
        .map_err(|e| AppError::Pop3(e.to_string()))?;

        client
            .login(&config.email, auth_code)
            .await
            .map_err(|e| AppError::Pop3(e.to_string()))?;

        let raw = client
            .retr(email_id as usize)
            .await
            .map_err(|e| AppError::Pop3(e.to_string()))?;

        let msg = MessageParser::default()
            .parse(&raw)
            .ok_or_else(|| AppError::Parse("无法解析邮件内容".to_string()))?;

        let from = address_to_string(msg.from());
        let to = address_to_string(msg.to());
        let subject = msg.subject().unwrap_or("(无主题)").to_string();
        let date = msg
            .date()
            .map(|d| d.to_rfc3339())
            .unwrap_or_default();
        let body_text = msg
            .body_text(0)
            .map(|s| s.to_string())
            .unwrap_or_default();
        let body_html = msg.body_html(0).map(|s| s.to_string());

        let attachments: Vec<Attachment> = msg
            .attachments()
            .map(|a| Attachment {
                filename: a
                    .attachment_name()
                    .unwrap_or("unknown")
                    .to_string(),
                content_type: a
                    .content_type()
                    .map(|ct| format!("{}/{}", ct.ctype(), ct.subtype().unwrap_or("octet-stream")))
                    .unwrap_or_else(|| "application/octet-stream".to_string()),
                size: a.len() as u64,
            })
            .collect();

        Ok(Email {
            id: email_id,
            from,
            to,
            subject,
            date,
            body_text,
            body_html,
            attachments,
            is_read: false,
        })
    })
    .await;

    match result {
        Ok(inner) => inner,
        Err(_) => Err(AppError::Pop3("POP3 操作超时（30秒）".to_string())),
    }
}

/// 构建 SMTP 传输
fn build_smtp_transport(
    config: &AccountConfig,
    creds: Credentials,
) -> Result<SmtpTransport, AppError> {
    let builder = if config.smtp_encryption == "starttls" {
        SmtpTransport::starttls_relay(&config.smtp_host)?
            .port(config.smtp_port)
    } else {
        SmtpTransport::relay(&config.smtp_host)?
            .port(config.smtp_port)
    };

    Ok(builder.credentials(creds).build())
}

/// 根据文件名猜测 MIME 类型
fn guess_content_type(filename: &str) -> ContentType {
    let ext = filename.rsplit('.').next().unwrap_or("");
    match ext.to_lowercase().as_str() {
        "pdf" => ContentType::parse("application/pdf").unwrap(),
        "doc" | "docx" => {
            ContentType::parse("application/msword").unwrap()
        }
        "xls" | "xlsx" => {
            ContentType::parse("application/vnd.ms-excel").unwrap()
        }
        "png" => ContentType::parse("image/png").unwrap(),
        "jpg" | "jpeg" => ContentType::parse("image/jpeg").unwrap(),
        "gif" => ContentType::parse("image/gif").unwrap(),
        "txt" => ContentType::parse("text/plain").unwrap(),
        "html" | "htm" => ContentType::parse("text/html").unwrap(),
        "zip" => ContentType::parse("application/zip").unwrap(),
        _ => ContentType::parse("application/octet-stream").unwrap(),
    }
}

/// 将 mail_parser Address 转为字符串
fn address_to_string(addr: Option<&mail_parser::Address<'_>>) -> String {
    match addr {
        Some(a) => {
            if let Some(first) = a.first() {
                first
                    .name()
                    .map(|n| format!("{} <{}>", n, first.address().unwrap_or_default()))
                    .unwrap_or_else(|| first.address().unwrap_or_default().to_string())
            } else {
                String::new()
            }
        }
        None => String::new(),
    }
}
