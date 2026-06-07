use crate::credential;
use crate::email;
use crate::error::AppError;
use crate::model::{AccountConfig, Email, EmailSummary, ProviderPreset, SendEmailRequest, SentEmail};
use crate::provider;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

/// 应用全局状态
pub struct AppState {
    pub accounts: Mutex<Vec<AccountConfig>>,
    pub active_account_id: Mutex<Option<String>>,
    pub read_status: Mutex<HashMap<String, Vec<u32>>>, // account_id -> 已读邮件 id 列表
    pub sent_emails: Mutex<Vec<SentEmail>>,
    pub data_dir: Mutex<PathBuf>,
}

impl AppState {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            accounts: Mutex::new(Vec::new()),
            active_account_id: Mutex::new(None),
            read_status: Mutex::new(HashMap::new()),
            sent_emails: Mutex::new(Vec::new()),
            data_dir: Mutex::new(data_dir),
        }
    }

    /// 从磁盘加载状态
    pub fn load(&self) {
        let dir = self.data_dir.lock().unwrap();
        let accounts_path = dir.join("accounts.json");
        let read_path = dir.join("read_status.json");

        if accounts_path.exists() {
            if let Ok(data) = fs::read_to_string(&accounts_path) {
                if let Ok(accounts) = serde_json::from_str::<Vec<AccountConfig>>(&data) {
                    let mut lock = self.accounts.lock().unwrap();
                    *lock = accounts;
                    // 设置默认活跃账号
                    if let Some(default_acc) = lock.iter().find(|a| a.is_default) {
                        let mut active = self.active_account_id.lock().unwrap();
                        *active = Some(default_acc.id.clone());
                    } else if let Some(first) = lock.first() {
                        let mut active = self.active_account_id.lock().unwrap();
                        *active = Some(first.id.clone());
                    }
                }
            }
        }

        if read_path.exists() {
            if let Ok(data) = fs::read_to_string(&read_path) {
                if let Ok(status) = serde_json::from_str::<HashMap<String, Vec<u32>>>(&data) {
                    let mut lock = self.read_status.lock().unwrap();
                    *lock = status;
                }
            }
        }

        // 加载已发送邮件
        let sent_path = dir.join("sent_emails.json");
        if sent_path.exists() {
            if let Ok(data) = fs::read_to_string(&sent_path) {
                if let Ok(emails) = serde_json::from_str::<Vec<SentEmail>>(&data) {
                    let mut lock = self.sent_emails.lock().unwrap();
                    *lock = emails;
                }
            }
        }
    }

    /// 保存账号列表到磁盘
    fn save_accounts(&self) -> Result<(), AppError> {
        let dir = self.data_dir.lock().unwrap();
        let accounts = self.accounts.lock().unwrap();
        let data = serde_json::to_string_pretty(&*accounts)
            .map_err(|e| AppError::Other(e.to_string()))?;
        fs::write(dir.join("accounts.json"), data)?;
        Ok(())
    }

    /// 保存已读状态到磁盘
    fn save_read_status(&self) -> Result<(), AppError> {
        let dir = self.data_dir.lock().unwrap();
        let status = self.read_status.lock().unwrap();
        let data = serde_json::to_string_pretty(&*status)
            .map_err(|e| AppError::Other(e.to_string()))?;
        fs::write(dir.join("read_status.json"), data)?;
        Ok(())
    }

    /// 保存已发送邮件到磁盘
    fn save_sent_emails(&self) -> Result<(), AppError> {
        let dir = self.data_dir.lock().unwrap();
        let emails = self.sent_emails.lock().unwrap();
        let data = serde_json::to_string_pretty(&*emails)
            .map_err(|e| AppError::Other(e.to_string()))?;
        fs::write(dir.join("sent_emails.json"), data)?;
        Ok(())
    }
}

#[tauri::command]
pub fn get_provider_presets() -> Vec<ProviderPreset> {
    provider::get_presets()
}

#[tauri::command]
pub async fn add_account(
    email_addr: String,
    auth_code: String,
    display_name: String,
    provider_id: String,
    smtp_host: String,
    smtp_port: u16,
    pop3_host: String,
    pop3_port: u16,
    smtp_encryption: String,
    is_default: bool,
    state: State<'_, AppState>,
) -> Result<AccountConfig, AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    let config = AccountConfig {
        id: id.clone(),
        email: email_addr.clone(),
        display_name,
        provider_id,
        smtp_host,
        smtp_port,
        pop3_host,
        pop3_port,
        smtp_encryption,
        is_default,
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    // 验证 SMTP 连接
    email::verify(&config, &auth_code)?;

    // 验证 POP3 连接
    email::verify_pop3(&config, &auth_code).await?;

    // 保存凭据到系统密钥链
    credential::save(&id, &auth_code)?;

    // 如果设为默认，取消其他账号的默认状态
    if is_default {
        let mut accounts = state.accounts.lock().unwrap();
        for acc in accounts.iter_mut() {
            acc.is_default = false;
        }
    }

    // 添加到账号列表
    {
        let mut accounts = state.accounts.lock().unwrap();
        accounts.push(config.clone());
    }

    // 如果是第一个账号，设为活跃账号
    {
        let accounts = state.accounts.lock().unwrap();
        if accounts.len() == 1 {
            let mut active = state.active_account_id.lock().unwrap();
            *active = Some(id);
        }
    }

    // 持久化
    state.save_accounts()?;

    Ok(config)
}

#[tauri::command]
pub fn remove_account(account_id: String, state: State<'_, AppState>) -> Result<(), AppError> {
    // 删除凭据
    let _ = credential::delete(&account_id);

    // 从列表移除
    {
        let mut accounts = state.accounts.lock().unwrap();
        accounts.retain(|a| a.id != account_id);
    }

    // 如果删除的是活跃账号，切换到第一个
    {
        let mut active = state.active_account_id.lock().unwrap();
        if active.as_deref() == Some(&account_id) {
            let accounts = state.accounts.lock().unwrap();
            *active = accounts.first().map(|a| a.id.clone());
        }
    }

    // 清除已读状态
    {
        let mut status = state.read_status.lock().unwrap();
        status.remove(&account_id);
    }

    state.save_accounts()?;
    state.save_read_status()?;
    Ok(())
}

#[tauri::command]
pub fn get_accounts(state: State<'_, AppState>) -> Vec<AccountConfig> {
    state.accounts.lock().unwrap().clone()
}

#[tauri::command]
pub fn switch_account(account_id: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let accounts = state.accounts.lock().unwrap();
    if !accounts.iter().any(|a| a.id == account_id) {
        return Err(AppError::NotFound(format!("账号不存在: {}", account_id)));
    }
    let mut active = state.active_account_id.lock().unwrap();
    *active = Some(account_id);
    Ok(())
}

#[tauri::command]
pub fn update_account(config: AccountConfig, state: State<'_, AppState>) -> Result<AccountConfig, AppError> {
    {
        let mut accounts = state.accounts.lock().unwrap();
        if let Some(acc) = accounts.iter_mut().find(|a| a.id == config.id) {
            *acc = config.clone();
        } else {
            return Err(AppError::NotFound(format!("账号不存在: {}", config.id)));
        }
    } // 锁在此释放，避免 save_accounts 再次获取同一把锁导致死锁
    state.save_accounts()?;
    Ok(config)
}

#[tauri::command]
pub fn verify_account(account_id: String, state: State<'_, AppState>) -> Result<bool, AppError> {
    let config = {
        let accounts = state.accounts.lock().unwrap();
        accounts
            .iter()
            .find(|a| a.id == account_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("账号不存在: {}", account_id)))?
    };

    let auth_code = credential::get(&account_id)?;
    email::verify(&config, &auth_code)?;
    Ok(true)
}

#[tauri::command]
pub async fn send_email(req: SendEmailRequest, state: State<'_, AppState>) -> Result<(), AppError> {
    let config = {
        let accounts = state.accounts.lock().unwrap();
        accounts
            .iter()
            .find(|a| a.id == req.account_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("账号不存在: {}", req.account_id)))?
    };

    let auth_code = credential::get(&req.account_id)?;

    // 保存发件人信息用于本地存储
    let from_email = config.email.clone();
    let to_list = req.to.clone();
    let cc_list = req.cc.clone();
    let subject = req.subject.clone();
    let body = req.body.clone();
    let account_id = req.account_id.clone();

    tokio::task::spawn_blocking(move || email::send(&config, &auth_code, &req))
        .await
        .map_err(|e| AppError::Other(e.to_string()))??;

    // 保存已发送邮件到本地
    let sent_email = SentEmail {
        id: uuid::Uuid::new_v4().to_string(),
        account_id,
        from: from_email,
        to: to_list,
        cc: cc_list,
        subject,
        body,
        sent_at: chrono::Utc::now().to_rfc3339(),
    };

    {
        let mut emails = state.sent_emails.lock().unwrap();
        emails.push(sent_email);
    }
    state.save_sent_emails()?;

    Ok(())
}

#[tauri::command]
pub fn get_sent_emails(
    account_id: Option<String>,
    state: State<'_, AppState>,
) -> Vec<SentEmail> {
    let emails = state.sent_emails.lock().unwrap();
    match account_id {
        Some(id) => emails.iter().filter(|e| e.account_id == id).cloned().collect(),
        None => emails.clone(),
    }
}

#[tauri::command]
pub async fn fetch_emails(
    account_id: String,
    search: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<EmailSummary>, AppError> {
    let config = {
        let accounts = state.accounts.lock().unwrap();
        accounts
            .iter()
            .find(|a| a.id == account_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("账号不存在: {}", account_id)))?
    };

    let auth_code = credential::get(&account_id)?;
    let mut emails = email::fetch_list(&config, &auth_code).await?;

    // 应用已读状态
    {
        let status = state.read_status.lock().unwrap();
        if let Some(read_ids) = status.get(&account_id) {
            for email in emails.iter_mut() {
                if read_ids.contains(&email.id) {
                    email.is_read = true;
                }
            }
        }
    }

    // 客户端搜索过滤
    if let Some(query) = search {
        let query_lower = query.to_lowercase();
        emails.retain(|e| {
            e.subject.to_lowercase().contains(&query_lower)
                || e.from.to_lowercase().contains(&query_lower)
        });
    }

    Ok(emails)
}

#[tauri::command]
pub async fn fetch_email_detail(
    account_id: String,
    email_id: u32,
    state: State<'_, AppState>,
) -> Result<Email, AppError> {
    let config = {
        let accounts = state.accounts.lock().unwrap();
        accounts
            .iter()
            .find(|a| a.id == account_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("账号不存在: {}", account_id)))?
    };

    let auth_code = credential::get(&account_id)?;
    let mut email = email::fetch_detail(&config, &auth_code, email_id).await?;

    // 应用已读状态
    {
        let status = state.read_status.lock().unwrap();
        if let Some(read_ids) = status.get(&account_id) {
            if read_ids.contains(&email_id) {
                email.is_read = true;
            }
        }
    }

    Ok(email)
}

#[tauri::command]
pub fn mark_email_read(
    account_id: String,
    email_id: u32,
    is_read: bool,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    {
        let mut status = state.read_status.lock().unwrap();
        let read_ids = status.entry(account_id).or_insert_with(Vec::new);

        if is_read {
            if !read_ids.contains(&email_id) {
                read_ids.push(email_id);
            }
        } else {
            read_ids.retain(|&id| id != email_id);
        }
    } // 锁在此释放，避免 save_read_status 再次获取同一把锁导致死锁
    state.save_read_status()?;
    Ok(())
}

#[tauri::command]
pub fn save_credential(
    account_id: String,
    auth_code: String,
) -> Result<(), AppError> {
    credential::save(&account_id, &auth_code)
}

#[tauri::command]
pub fn get_credential(account_id: String) -> Result<String, AppError> {
    credential::get(&account_id)
}

#[tauri::command]
pub fn delete_credential(account_id: String) -> Result<(), AppError> {
    credential::delete(&account_id)
}
