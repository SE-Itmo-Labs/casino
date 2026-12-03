use serde::{Deserialize, Serialize};

use super::{
    Game, Symbol,
    wheel::{DEFAULT_WHEEL, Sector, parse_wheel},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub stakes: [u64; 3],
    pub motion: bool,
    pub wheel_text: String,
    pub jackpot_chance: u8,
    pub slot_win_chance: Option<u8>,
    pub wheel_win_chance: Option<u8>,
    pub roulette_win_chance: Option<u8>,
    pub symbol_points: [u16; Symbol::COUNT],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            stakes: [10, 25, 50],
            motion: true,
            wheel_text: DEFAULT_WHEEL.into(),
            jackpot_chance: 5,
            slot_win_chance: None,
            wheel_win_chance: None,
            roulette_win_chance: None,
            symbol_points: [50, 10, 8, 5, 3],
        }
    }
}

impl Settings {
    pub fn normalize(&mut self) {
        let defaults = Self::default();
        if !self.valid_stakes() {
            self.stakes = defaults.stakes;
        }
        if parse_wheel(&self.wheel_text).is_err() {
            self.wheel_text = defaults.wheel_text;
        }
        self.jackpot_chance = self.jackpot_chance.min(100);
        self.slot_win_chance = self
            .slot_win_chance
            .map(|chance| chance.clamp(self.jackpot_chance, 100));
        self.wheel_win_chance = self.wheel_win_chance.map(|chance| chance.min(100));
        self.roulette_win_chance = self.roulette_win_chance.map(|chance| chance.min(100));
        for points in &mut self.symbol_points {
            *points = (*points).min(999);
        }
    }

    pub fn valid_stakes(&self) -> bool {
        self.stakes.iter().all(|bet| (1..=10_000).contains(bet))
            && self.stakes[0] < self.stakes[1]
            && self.stakes[1] < self.stakes[2]
    }

    pub fn wheel(&self) -> Vec<Sector> {
        parse_wheel(&self.wheel_text).expect("stored wheel configuration is validated")
    }
}

impl Settings {
    pub fn win_chance(&self, game: Game) -> Option<u8> {
        match game {
            Game::Slots => self.slot_win_chance,
            Game::Wheel => self.wheel_win_chance,
            Game::Roulette => self.roulette_win_chance,
            Game::Blackjack => None,
        }
    }

    pub fn set_win_chance(&mut self, game: Game, chance: Option<u8>) {
        let chance = chance.map(|chance| chance.min(100));
        match game {
            Game::Slots => {
                self.slot_win_chance = chance.map(|chance| chance.max(self.jackpot_chance))
            }
            Game::Wheel => self.wheel_win_chance = chance,
            Game::Roulette => self.roulette_win_chance = chance,
            Game::Blackjack => {}
        }
    }
}
