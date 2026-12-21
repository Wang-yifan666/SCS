use serde::Serialize;

pub const SUCCESS_CODE: &str = "OK";
pub const SUCCESS_MESSAGE: &str = "Success";

/// Unified API response envelope: `{ code, message, data }`.
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub code: &'static str,
    pub message: String,
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            code: SUCCESS_CODE,
            message: SUCCESS_MESSAGE.to_owned(),
            data: Some(data),
        }
    }

    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn success_response_uses_the_standard_envelope() {
        let response = ApiResponse::success(json!({ "id": 1 }));

        assert_eq!(
            serde_json::to_value(response).unwrap(),
            json!({
                "code": "OK",
                "message": "Success",
                "data": { "id": 1 }
            })
        );
    }

    #[test]
    fn error_response_has_null_data() {
        let response = ApiResponse::<()>::error("BAD_REQUEST", "invalid input");

        assert_eq!(
            serde_json::to_value(response).unwrap(),
            json!({
                "code": "BAD_REQUEST",
                "message": "invalid input",
                "data": null
            })
        );
    }
}
