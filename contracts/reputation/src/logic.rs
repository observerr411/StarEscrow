pub fn calculate_reputation_score(completed: u32, cancelled: u32) -> u32 {
    let positive = completed.saturating_mul(10);
    let negative = cancelled.saturating_mul(5);
    positive.saturating_sub(negative)
}

#[cfg(test)]
mod tests {
    use super::calculate_reputation_score;

    #[test]
    fn calculate_score_increases_with_completed_items() {
        assert_eq!(calculate_reputation_score(3, 0), 30);
    }

    #[test]
    fn calculate_score_decreases_with_cancellations() {
        assert_eq!(calculate_reputation_score(5, 2), 40);
    }

    #[test]
    fn calculate_score_saturates_at_zero() {
        assert_eq!(calculate_reputation_score(0, 1), 0);
    }
}
