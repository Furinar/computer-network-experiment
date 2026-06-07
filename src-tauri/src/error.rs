use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("SMTP 错误: {0}")]
    Smtp(String),
    #[error("POP3 错误: {0}")]
    Pop3(String),
    #[error("凭据错误: {0}")]
    Credential(String),
    #[error("邮件解析错误: {0}")]
    Parse(String),
    #[error("账号不存在: {0}")]
    NotFound(String),
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("地址解析错误: {0}")]
    Address(String),
    #[error("{0}")]
    Other(String),
}

// 手动实现 Serialize，因为 thiserror 的 Error 不自动 impl Serialize
impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

// 从 lettre 错误转换
impl From<lettre::error::Error> for AppError {
    fn from(e: lettre::error::Error) -> Self {
        AppError::Smtp(e.to_string())
    }
}

impl From<lettre::address::AddressError> for AppError {
    fn from(e: lettre::address::AddressError) -> Self {
        AppError::Address(e.to_string())
    }
}

impl From<lettre::transport::smtp::Error> for AppError {
    fn from(e: lettre::transport::smtp::Error) -> Self {
        AppError::Smtp(e.to_string())
    }
}
