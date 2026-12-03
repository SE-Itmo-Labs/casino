use serde::{Deserialize, Serialize};

use super::SERIES_ROUNDS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Symbol {
    Seven,
    #[serde(alias = "Gem")]
    Strawberry,
    #[serde(alias = "Star")]
    Grapes,
    #[serde(alias = "Club")]
    Cherry,
    #[serde(alias = "Moon")]
    Lemon,
}

impl Symbol {
    pub const COUNT: usize = 5;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Seven,
        Self::Strawberry,
        Self::Grapes,
        Self::Cherry,
        Self::Lemon,
    ];
    pub const INITIAL: [Self; 3] = [Self::Seven, Self::Strawberry, Self::Grapes];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Seven => "7",
            Self::Strawberry => "🍓",
            Self::Grapes => "🍇",
            Self::Cherry => "🍒",
            Self::Lemon => "🍋",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Seven => "Семёрка",
            Self::Strawberry => "Клубника",
            Self::Grapes => "Виноград",
            Self::Cherry => "Вишня",
            Self::Lemon => "Лимон",
        }
    }

    pub fn triple_multiplier(self) -> u64 {
        [25, 12, 8, 5, 5][self.index()]
    }
}

pub fn natural_slots_win_chance(jackpot: u8) -> f64 {
    let jackpot = f64::from(jackpot);
    let fruit_triples = (Symbol::COUNT - 1) as f64;
    let non_jackpot_combinations = (Symbol::COUNT.pow(3) - 1) as f64;
    jackpot + (100.0 - jackpot) * fruit_triples / non_jackpot_combinations
}

pub fn spin_slots(
    jackpot_chance: u8,
    win_chance: Option<u8>,
    roll: f64,
    mut choose_index: impl FnMut(usize) -> usize,
) -> [Symbol; 3] {
    let percentile = roll * 100.0;
    if percentile < f64::from(jackpot_chance) {
        return [Symbol::Seven; 3];
    }
    let count = Symbol::COUNT;
    let symbols = |index: usize| {
        [
            Symbol::ALL[index / count / count],
            Symbol::ALL[index / count % count],
            Symbol::ALL[index % count],
        ]
    };
    // Zero is reserved for 777. The other four triples are the remaining net wins.
    let combinations = 1..count.pow(3);
    if let Some(chance) = win_chance {
        let winning = percentile < f64::from(chance);
        let matching: Vec<_> = combinations
            .filter(|&index| {
                let [a, b, c] = symbols(index);
                (a == b && b == c) == winning
            })
            .collect();
        return symbols(matching[choose_index(matching.len())]);
    }
    symbols(1 + choose_index(combinations.len()))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotRound {
    pub symbols: [Symbol; 3],
    pub points: [u16; 3],
}

impl SlotRound {
    pub fn total(self) -> u32 {
        self.points.into_iter().map(u32::from).sum()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SlotSeries {
    pub rounds: Vec<SlotRound>,
    pub ended: bool,
}

impl SlotSeries {
    pub fn complete(&self) -> bool {
        self.ended || self.rounds.len() >= SERIES_ROUNDS
    }
}
