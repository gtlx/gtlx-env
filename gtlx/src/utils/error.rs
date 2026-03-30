use thiserror::Error;

#[derive(Error, Debug)]
pub enum DevEnvError {
    #[error("检测到发行版失败: {0}")]
    DistroDetectionFailed(String),

    #[error("不支持的发行版: {0}")]
    UnsupportedDistro(String),

    #[error("包管理器错误: {0}")]
    PackageManagerError(String),

    #[error("安装失败: {0}")]
    InstallFailed(String),

    #[error("卸载失败: {0}")]
    UninstallFailed(String),

    #[error("下载失败: {0}")]
    DownloadFailed(String),

    #[error("网络不可用")]
    NetworkUnavailable,

    #[error("权限不足: {0}")]
    PermissionDenied(String),

    #[error("IO错误: {0}")]
    IoError(#[from] std::io::Error),

    #[error("请求错误: {0}")]
    RequestError(#[from] reqwest::Error),

    #[error("解析错误: {0}")]
    ParseError(String),
}

pub type Result<T> = std::result::Result<T, DevEnvError>;
