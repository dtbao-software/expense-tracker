//! The API's error shape: an HTTP status plus `{ "error": "<Vietnamese message>" }`,
//! so the frontend shows the message exactly as it showed the desktop's errors.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    pub fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "Phiên đăng nhập đã hết hạn hoặc chưa đăng nhập. Hãy đăng nhập lại.",
        )
    }

    pub fn forbidden() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "Chỉ tài khoản quản trị mới làm được việc này.",
        )
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }

    /// Map a core (store) error string onto a status. The core speaks Vietnamese
    /// strings; these phrases are its stable vocabulary for each failure class.
    pub fn from_store(message: String) -> Self {
        let status = if message.starts_with("Lỗi cơ sở dữ liệu") {
            StatusCode::INTERNAL_SERVER_ERROR
        } else if message.contains("Không tìm thấy") {
            StatusCode::NOT_FOUND
        } else if message.contains("đã tồn tại") {
            StatusCode::CONFLICT
        } else {
            StatusCode::BAD_REQUEST
        };
        Self::new(status, message)
    }
}

impl From<String> for ApiError {
    fn from(message: String) -> Self {
        Self::from_store(message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        // A server-side failure is logged in full here and shown to the client only
        // as a fixed sentence: database and file-system details are not for users.
        let message = if self.status.is_server_error() {
            eprintln!("[error] {} {}", self.status.as_u16(), self.message);
            "Lỗi máy chủ. Hãy thử lại sau.".to_string()
        } else {
            self.message
        };
        (self.status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_messages_map_to_statuses() {
        let s = |m: &str| ApiError::from_store(m.to_string()).status;
        assert_eq!(
            s("Không tìm thấy khoản chi cần xóa."),
            StatusCode::NOT_FOUND
        );
        assert_eq!(s("Loại chi tiêu \"x\" đã tồn tại."), StatusCode::CONFLICT);
        assert_eq!(s("Số tiền phải lớn hơn 0."), StatusCode::BAD_REQUEST);
        assert_eq!(
            s("Lỗi cơ sở dữ liệu: disk I/O error"),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
