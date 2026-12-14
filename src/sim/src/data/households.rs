//! `households.ron`: not the households themselves, but how to make them when a game starts. Every place
//! of work in a settlement gets a household, plus those without a job. The same file and `seed` always
//! make the same households.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{BuildingDef, PopulationDef, SettlementDef};

#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdsDef {
    /// What every roll comes from: another number makes other households of the same kind.
    pub seed: u64,
    /// One for each population class that lives in the settlements.
    pub classes: Vec<HouseholdClassDef>,
}

/// How to make the households of one population class.
#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdClassDef {
    /// The `id` of the population class.
    pub class: String,
    /// How common each size is, against the others.
    pub sizes: BTreeMap<u32, u32>,
    /// The `id` of the lifestyle of those with a job.
    pub lifestyle: String,
    /// The `id` of the lifestyle of those without one.
    pub jobless_lifestyle: String,
    pub goods: HouseholdGoodsDef,
    /// The most money one has: how many coins of each currency, by `id`. Each has from nothing to this.
    #[serde(default)]
    pub coins_up_to: BTreeMap<String, u64>,
    /// How many have no job, by settlement `id`; none where left out.
    #[serde(default)]
    pub jobless: BTreeMap<String, u32>,
}

/// The goods a household owns: what it needs to live by `lifestyle` for `least` to `most` days, rolled for
/// each good.
#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdGoodsDef {
    pub lifestyle: String,
    pub least_days: u32,
    pub most_days: u32,
}

/// A household as it enters the game, its references still `id`s.
#[derive(Debug, Clone)]
pub struct NewHousehold<'a> {
    pub settlement: &'a str,
    pub class: &'a str,
    pub size: u32,
    pub lifestyle: &'a str,
    /// The kind of building it works in, if any.
    pub job: Option<&'a str>,
    pub inventory: BTreeMap<&'a str, u32>,
    /// Its money, in the smallest coin.
    pub money: u64,
}

impl HouseholdsDef {
    /// Make every household. `coin_values` is what one coin of each currency is worth, by `id`. The data
    /// must be valid (`DataDef::validate`).
    pub fn generate<'a>(
        &'a self,
        settlements: &'a [SettlementDef],
        buildings: &'a [BuildingDef],
        populations: &'a [PopulationDef],
        coin_values: &BTreeMap<&str, u64>,
    ) -> Vec<NewHousehold<'a>> {
        let mut dice = Dice(self.seed);
        let mut households = Vec::new();
        for s in settlements {
            for c in &self.classes {
                // One household for each place of work, in the order of the buildings, then those without a job.
                let mut jobs: Vec<Option<&str>> = Vec::new();
                for b in &s.buildings {
                    let workers = buildings.iter().filter(|k| k.id == b.kind).flat_map(|k| &k.workers);
                    let places: u32 = workers.filter(|w| w.population == c.class).map(|w| w.count * b.count).sum();
                    jobs.extend((0..places).map(|_| Some(b.kind.as_str())));
                }
                jobs.extend((0..c.jobless.get(&s.id).copied().unwrap_or(0)).map(|_| None));

                // What one of each size needs a day, which its goods are counted in.
                let needs = populations
                    .iter()
                    .filter(|p| p.id == c.class)
                    .flat_map(|p| &p.lifestyles)
                    .filter(|l| l.id == c.goods.lifestyle)
                    .flat_map(|l| &l.households)
                    .map(|h| (h.size, &h.needs))
                    .collect::<BTreeMap<_, _>>();
                let most_money = c.coins_up_to.iter().map(|(id, n)| coin_values[id.as_str()] * n).sum();

                for job in jobs {
                    let size = dice.pick(&c.sizes);
                    let mut inventory = BTreeMap::new();
                    for need in needs[&size] {
                        let least = need.amount * c.goods.least_days;
                        let most = need.amount * c.goods.most_days;
                        let amount = dice.between(least as u64, most as u64) as u32;
                        if amount > 0 {
                            inventory.insert(need.resource.as_str(), amount);
                        }
                    }
                    households.push(NewHousehold {
                        settlement: &s.id,
                        class: &c.class,
                        size,
                        lifestyle: if job.is_some() { &c.lifestyle } else { &c.jobless_lifestyle },
                        job,
                        inventory,
                        money: dice.between(0, most_money),
                    });
                }
            }
        }
        households
    }
}

/// Random numbers that are the same for the same seed on every machine (SplitMix64).
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A whole number from `least` to `most`, both included.
    fn between(&mut self, least: u64, most: u64) -> u64 {
        least + self.roll() % (most - least + 1)
    }

    /// One of the keys, each as likely as its share of the total, which is above 0.
    fn pick(&mut self, shares: &BTreeMap<u32, u32>) -> u32 {
        let total: u64 = shares.values().map(|&n| n as u64).sum();
        let mut left = self.between(1, total);
        for (&key, &share) in shares {
            if left <= share as u64 {
                return key;
            }
            left -= share as u64;
        }
        unreachable!("the roll is at most the total of the shares")
    }
}
