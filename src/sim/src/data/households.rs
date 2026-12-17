use std::collections::BTreeMap;

use serde::Deserialize;

use super::{BuildingDef, PopulationDef, SettlementDef};

#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdsDef {
    pub seed: u64,
    pub classes: Vec<HouseholdClassDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdClassDef {
    pub class: String,
    pub sizes: BTreeMap<u32, u32>,
    pub lifestyle: String,
    pub jobless_lifestyle: String,
    pub goods: HouseholdGoodsDef,
    #[serde(default)]
    pub coins_up_to: BTreeMap<String, u64>,
    #[serde(default)]
    pub jobless: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdGoodsDef {
    pub lifestyle: String,
    pub least_days: u32,
    pub most_days: u32,
}

#[derive(Debug, Clone)]
pub struct NewHousehold<'a> {
    pub settlement: &'a str,
    pub class: &'a str,
    pub size: u32,
    pub lifestyle: &'a str,
    pub job: Option<&'a str>,
    pub inventory: BTreeMap<&'a str, u32>,
    pub money: u64,
}

impl HouseholdsDef {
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
                let mut jobs: Vec<Option<&str>> = Vec::new();
                for b in &s.buildings {
                    let workers = buildings.iter().filter(|k| k.id == b.kind).flat_map(|k| &k.workers);
                    let places: u32 = workers.filter(|w| w.population == c.class).map(|w| w.count * b.count).sum();
                    jobs.extend((0..places).map(|_| Some(b.kind.as_str())));
                }
                jobs.extend((0..c.jobless.get(&s.id).copied().unwrap_or(0)).map(|_| None));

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

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn between(&mut self, least: u64, most: u64) -> u64 {
        least + self.roll() % (most - least + 1)
    }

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
