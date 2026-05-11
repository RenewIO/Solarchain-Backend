// Error handling utilities
#[derive(Debug)]
pub enum ApiError {
    NotFound,
    ValidationError(String),
    InternalError,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for ApiError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let _err = ApiError::NotFound;
    }
}
