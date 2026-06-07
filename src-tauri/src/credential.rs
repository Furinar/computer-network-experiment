use crate::error::AppError;
use keyring::Entry;

const SERVICE_NAME: &str = "xinjian-mail-client";

pub fn save(account_id: &str, auth_code: &str) -> Result<(), AppError> {
    let entry = Entry::new(SERVICE_NAME, account_id)
        .map_err(|e| AppError::Credential(e.to_string()))?;
    entry
        .set_password(auth_code)
        .map_err(|e| AppError::Credential(e.to_string()))
}

pub fn get(account_id: &str) -> Result<String, AppError> {
    let entry = Entry::new(SERVICE_NAME, account_id)
        .map_err(|e| AppError::Credential(e.to_string()))?;
    entry
        .get_password()
        .map_err(|e| match &e {
            keyring::Error::NoEntry => AppError::NotFound(format!("凭据不存在: {}", account_id)),
            _ => AppError::Credential(e.to_string()),
        })
}

pub fn delete(account_id: &str) -> Result<(), AppError> {
    let entry = Entry::new(SERVICE_NAME, account_id)
        .map_err(|e| AppError::Credential(e.to_string()))?;
    entry
        .delete_credential()
        .map_err(|e| AppError::Credential(e.to_string()))
}
