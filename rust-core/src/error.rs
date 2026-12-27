use thiserror::Error;

#[derive(Error, Debug)]
pub enum RustDropError {
    #[error("رابط غير صالح أو غير مدعوم")]
    InvalidUrl,

    #[error("تعذّر الاتصال بالإنترنت: {0}")]
    Network(String),

    #[error("الفيديو غير متاح: {0}")]
    PlayabilityError(String),

    #[error("يتطلب هذا الفيديو تسجيل الدخول أو التحقق (جرب إضافة Cookies في الإعدادات)")]
    LoginRequired(String),

    #[error("لم يتم العثور على صيغ قابلة للتحميل لهذا الرابط")]
    NoFormatsFound,

    #[error("انتهت صلاحية رابط التحميل (HTTP {0})")]
    StreamExpired(u16),

    #[error("خطأ HTTP {0}: {1}")]
    HttpStatus(u16, String),

    #[error("خطأ في قراءة/كتابة الملف: {0}")]
    Io(String),

    #[error("تم إلغاء التحميل")]
    Cancelled,

    #[error("تم إيقاف التحميل مؤقتاً")]
    Paused,

    #[error("خطأ داخلي: {0}")]
    Internal(String),
}

impl From<reqwest::Error> for RustDropError {
    fn from(e: reqwest::Error) -> Self {
        RustDropError::Network(e.to_string())
    }
}

impl From<std::io::Error> for RustDropError {
    fn from(e: std::io::Error) -> Self {
        RustDropError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for RustDropError {
    fn from(e: serde_json::Error) -> Self {
        RustDropError::Internal(e.to_string())
    }
}

impl RustDropError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidUrl => "INVALID_URL",
            Self::Network(_) => "NETWORK",
            Self::PlayabilityError(_) => "PLAYABILITY",
            Self::LoginRequired(_) => "LOGIN_REQUIRED",
            Self::NoFormatsFound => "NO_FORMATS",
            Self::StreamExpired(_) => "STREAM_EXPIRED",
            Self::HttpStatus(_, _) => "HTTP_STATUS",
            Self::Io(_) => "IO",
            Self::Cancelled => "CANCELLED",
            Self::Paused => "PAUSED",
            Self::Internal(_) => "INTERNAL",
        }
    }
}
