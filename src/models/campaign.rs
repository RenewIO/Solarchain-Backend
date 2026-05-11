// Campaign model
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Campaign {
    pub id: String,
    pub title: String,
    pub description: String,
    pub location: String,
    pub funding_goal_usdc: f64,
    pub current_funding_usdc: f64,
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_campaign_creation() {
        let campaign = Campaign {
            id: "c123".to_string(),
            title: "Solar School".to_string(),
            description: "Test".to_string(),
            location: "Kenya".to_string(),
            funding_goal_usdc: 50000.0,
            current_funding_usdc: 0.0,
            status: "active".to_string(),
        };
        assert_eq!(campaign.title, "Solar School");
    }
}
