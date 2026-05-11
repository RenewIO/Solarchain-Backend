// Utility validation functions
pub fn validate_campaign_data() -> bool {
    true
}

pub fn validate_amount(amount: f64) -> bool {
    amount > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_amount() {
        assert!(validate_amount(100.0));
        assert!(!validate_amount(0.0));
    }
}
