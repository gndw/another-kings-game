use bevy_ecs::prelude::*;

use crate::components::Coins;

/// Every currency and what one coin of it is worth, from `currencies.ron`: what is needed to count
/// coins and pay with them. Sums of money are in the smallest coin, which is worth 1.
#[derive(Resource, Debug, Clone)]
pub struct Coinage {
    /// Each currency entity with its value, the most valuable first; the last has value 1.
    pub currencies: Vec<(Entity, u64)>,
}

impl Coinage {
    /// What `coins` are worth together.
    pub fn worth(&self, coins: &Coins) -> u64 {
        self.currencies.iter().map(|(c, value)| coins.get(c).copied().unwrap_or(0) * value).sum()
    }

    /// `sum` in as few coins as possible.
    pub fn coins(&self, sum: u64) -> Coins {
        let mut left = sum;
        let mut coins = Coins::new();
        for &(currency, value) in &self.currencies {
            if left >= value {
                coins.insert(currency, left / value);
                left %= value;
            }
        }
        coins
    }

    /// Put `coins` into `purse`.
    pub fn put(&self, purse: &mut Coins, coins: Coins) {
        for (currency, n) in coins {
            *purse.entry(currency).or_default() += n;
        }
    }

    /// Take exactly `sum` out of `purse`, the most valuable coins first; returns the coins paid, or
    /// `None`, leaving the purse as it was, if it isn't worth that much.
    pub fn pay(&self, purse: &mut Coins, sum: u64) -> Option<Coins> {
        if self.worth(purse) < sum {
            return None;
        }

        // Hand over every coin that fits in what is still owed.
        let mut owed = sum;
        let mut paid = Coins::new();
        for &(currency, value) in &self.currencies {
            let Some(held) = purse.get_mut(&currency) else { continue };
            let n = (*held).min(owed / value);
            *held -= n;
            owed -= n * value;
            if n > 0 {
                paid.insert(currency, n);
            }
        }

        // Every coin left is worth more than the rest of the sum: change the smallest of them.
        if owed > 0 {
            let &(currency, value) = self.currencies.iter().rev().find(|(c, _)| purse.get(c).is_some_and(|&n| n > 0))?;
            *purse.get_mut(&currency)? -= 1;
            self.put(purse, self.coins(value - owed));
            self.put(&mut paid, self.coins(owed));
        }
        purse.retain(|_, n| *n > 0);
        Some(paid)
    }
}
