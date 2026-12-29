//! Mining issuance (SPEC.md section 7.1). Integers only.

pub const COIN: u64 = 100_000_000;
pub const BLOCKS_PER_PERIOD: u64 = 2_629_800;
pub const REWARDS: [u64; 10] = [
    79_853_981, 75_802_621, 71_956_806, 68_306_106, 64_840_623,
    61_550_960, 58_428_197, 55_463_866, 52_649_929, 49_978_756,
];

/// Reward in units for a block height. Genesis (0) creates no coins.
pub fn block_reward(height: u64) -> u64 {
    if height == 0 {
        return 0;
    }
    let period = ((height - 1) / BLOCKS_PER_PERIOD) as usize;
    REWARDS.get(period).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_within_cap() {
        let total: u64 = REWARDS.iter().map(|r| r * BLOCKS_PER_PERIOD).sum();
        assert!(total <= 16_800_000 * COIN);
    }

    #[test]
    fn period_boundaries() {
        assert_eq!(block_reward(0), 0);
        assert_eq!(block_reward(BLOCKS_PER_PERIOD), REWARDS[0]);
        assert_eq!(block_reward(BLOCKS_PER_PERIOD + 1), REWARDS[1]);
        assert_eq!(block_reward(10 * BLOCKS_PER_PERIOD + 1), 0);
    }
}
