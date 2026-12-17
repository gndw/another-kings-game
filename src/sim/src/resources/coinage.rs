use bevy_ecs::prelude::*;

use crate::components::Coins;

#[derive(Resource, Debug, Clone)]
pub struct Coinage {
    pub currencies: Vec<(Entity, u64)>,
}

impl Coinage {
    pub fn worth(&self, coins: &Coins) -> u64 {
        self.currencies.iter().map(|(c, value)| coins.get(c).copied().unwrap_or(0) * value).sum()
    }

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

    pub fn put(&self, purse: &mut Coins, coins: Coins) {
        for (currency, n) in coins {
            *purse.entry(currency).or_default() += n;
        }
    }

    pub fn pay(&self, purse: &mut Coins, sum: u64) -> Option<Coins> {
        if self.worth(purse) < sum {
            return None;
        }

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
