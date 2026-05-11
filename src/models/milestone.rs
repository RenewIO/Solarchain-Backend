// Milestone model
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub id: String,
    pub campaign_id: String,
    pub title: String,
    pub target_amount_usdc: f64,
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_milestone_creation() {
        let milestone = Milestone {
            id: "m123".to_string(),
            campaign_id: "c123".to_string(),
            title: "Phase 1".to_string(),
            target_amount_usdc: 10000.0,
            status: "pending".to_string(),
        };
        assert_eq!(milestone.status, "pending");
    }
}
