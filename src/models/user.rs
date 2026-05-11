// User model
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub address: String,
    pub username: Option<String>,
    pub role: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let user = User {
            id: "u123".to_string(),
            address: "G...".to_string(),
            username: Some("user123".to_string()),
            role: "user".to_string(),
        };
        assert_eq!(user.role, "user");
    }
}
