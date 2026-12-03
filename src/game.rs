mod blackjack;
mod odds;
pub mod roulette;
mod settings;
mod slots;
mod wallet;
mod wheel;

use serde::{Deserialize, Serialize};

use self::{
    blackjack::BlackjackSeries,
    roulette::{Bet, Roulette, result_label},
    settings::Settings,
    slots::SlotSeries,
    wallet::Wallet,
};
pub use self::{
    blackjack::{Card, Hand, Outcome, score},
    odds::choose_outcome,
    slots::{SlotRound, Symbol, natural_slots_win_chance, spin_slots},
    wallet::{Cheat, chips},
    wheel::{Sector, parse_wheel},
};

pub const SERIES_ROUNDS: usize = 3;
const HISTORY_LIMIT: usize = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Game {
    #[default]
    Slots,
    Wheel,
    Blackjack,
    Roulette,
}

impl Game {
    pub const ALL: [Self; 4] = [Self::Slots, Self::Wheel, Self::Blackjack, Self::Roulette];

    pub fn name(self) -> &'static str {
        match self {
            Self::Slots => "Слот-машина",
            Self::Wheel => "Колесо фортуны",
            Self::Blackjack => "21 очко",
            Self::Roulette => "3D-рулетка",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Slots => "7",
            Self::Wheel => "✺",
            Self::Blackjack => "♠",
            Self::Roulette => "◉",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Slots => "Крутите барабаны и складывайте очки символов.",
            Self::Wheel => "Приз определяет сектор под указателем.",
            Self::Blackjack => "Три раздачи с дилером. Итог матча определит сложность вопроса.",
            Self::Roulette => "Европейский стол с одним зеро.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Pending {
    Slots {
        stake: u64,
        symbols: [Symbol; 3],
        #[serde(default)]
        points: Option<[u16; 3]>,
    },
    Wheel {
        stake: u64,
        sector: usize,
    },
    Blackjack {
        stake: u64,
        hand: Hand,
    },
    Roulette {
        stake: u64,
        bet: Bet,
        number: u8,
    },
}

impl Pending {
    pub fn game(&self) -> Game {
        match self {
            Self::Slots { .. } => Game::Slots,
            Self::Wheel { .. } => Game::Wheel,
            Self::Blackjack { .. } => Game::Blackjack,
            Self::Roulette { .. } => Game::Roulette,
        }
    }

    fn stake(&self) -> u64 {
        match self {
            Self::Slots { stake, .. }
            | Self::Wheel { stake, .. }
            | Self::Blackjack { stake, .. }
            | Self::Roulette { stake, .. } => *stake,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Play {
    pub game: Game,
    pub stake: u64,
    pub payout: u64,
    pub result: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub settings: Settings,
    pub wallet: Wallet,
    pub history: Vec<Play>,
    pub pending: Option<Pending>,
    wallet_pending: bool,
    pub selected_game: Option<Game>,
    pub slots: SlotSeries,
    pub blackjack: BlackjackSeries,
    pub wheel_sector: Option<usize>,
    pub roulette: Roulette,
}

impl Session {
    pub fn reset(&mut self) {
        *self = Self {
            settings: std::mem::take(&mut self.settings),
            selected_game: self.selected_game,
            ..Self::default()
        };
    }

    pub fn series_complete(&self, game: Game) -> bool {
        match game {
            Game::Slots => self.slots.complete(),
            Game::Blackjack => self.blackjack.result().is_some(),
            Game::Wheel | Game::Roulette => false,
        }
    }

    pub fn begin(&mut self, round: Pending) -> bool {
        let stake = round.stake();
        if self.pending.is_some()
            || self.series_complete(round.game())
            || !self.settings.stakes.iter().any(|bet| *bet * 2 == stake)
            || matches!(round, Pending::Roulette { bet, number, .. } if !bet.valid() || number > 36)
            || !self.wallet.reserve(stake)
        {
            return false;
        }
        self.wallet_pending = true;
        self.pending = Some(round);
        true
    }

    pub fn finish(&mut self) {
        let Some(round) = self.pending.take() else {
            return;
        };
        // Old saves may have an unfinished round that never reserved a stake.
        let wallet_pending = std::mem::take(&mut self.wallet_pending);
        let game = round.game();
        let stake = round.stake();
        let (payout, result) = match round {
            Pending::Slots {
                symbols: [a, b, c],
                points,
                ..
            } => {
                let symbols = [a, b, c];
                let points = points.unwrap_or_else(|| {
                    symbols.map(|symbol| self.settings.symbol_points[symbol.index()])
                });
                let round = SlotRound { symbols, points };
                self.slots.rounds.push(round);
                let (multiplier, result) = if a == b && b == c {
                    (
                        a.triple_multiplier(),
                        if a == Symbol::Seven {
                            "Джекпот"
                        } else {
                            "Три символа"
                        },
                    )
                } else if a == b || a == c || b == c {
                    (1, "Два символа")
                } else {
                    (0, "Без совпадений")
                };
                (
                    stake * multiplier,
                    format!("{result} · +{} очков", round.total()),
                )
            }
            Pending::Wheel { sector, .. } => {
                let sectors = self.settings.wheel();
                let Some(selected) = sectors.get(sector) else {
                    if wallet_pending {
                        self.wallet.pay(stake);
                    }
                    return;
                };
                self.wheel_sector = Some(sector);
                (
                    stake * selected.multiplier.unwrap_or(0),
                    selected.label.clone(),
                )
            }
            Pending::Roulette { bet, number, .. } => {
                if number > 36 || !bet.valid() {
                    if wallet_pending {
                        self.wallet.pay(stake);
                    }
                    return;
                }
                self.roulette.result = Some(number);
                let multiplier = bet.multiplier(number);
                (
                    stake * multiplier,
                    format!(
                        "{} · ставка на {}",
                        result_label(number),
                        bet.label().to_lowercase()
                    ),
                )
            }
            Pending::Blackjack { mut hand, .. } => {
                let (payout, outcome, result) = hand.finish(stake);
                self.blackjack.rounds.push(outcome);
                self.blackjack.last_hand = Some(hand);
                (payout, result.into())
            }
        };
        if wallet_pending {
            self.wallet.pay(payout);
        }
        self.history.insert(
            0,
            Play {
                game,
                stake,
                payout,
                result,
            },
        );
        self.history.truncate(HISTORY_LIMIT);
    }
}

#[cfg(test)]
mod tests;
