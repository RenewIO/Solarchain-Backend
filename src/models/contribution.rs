// Contribution model
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contribution {
    pub id: String,
    pub campaign_id: String,
    pub contributor_address: String,
    pub amount_usdc: f64,
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contribution_creation() {
        let contribution = Contribution {
            id: "contrib_123".to_string(),
            campaign_id: "c123".to_string(),
            contributor_address: "G...".to_string(),
            amount_usdc: 100.0,
            status: "confirmed".to_string(),
        };
        assert_eq!(contribution.amount_usdc, 100.0);
    }
}
