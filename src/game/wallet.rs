use serde::{Deserialize, Serialize};

// One chip contains two units so blackjack can pay exactly 3:2 on odd stakes.
pub fn chips(units: u64) -> String {
    let digits = (units / 2).to_string();
    let mut formatted = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            formatted.push('\u{202f}');
        }
        formatted.push(digit);
    }
    if units % 2 == 1 {
        formatted.push_str(",5");
    }
    formatted
}

const STARTING_UNITS: u64 = 2_000;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wallet {
    pub funds: u64,
    pub unlimited: bool,
}

impl Default for Wallet {
    fn default() -> Self {
        Self {
            funds: STARTING_UNITS,
            unlimited: false,
        }
    }
}

impl Wallet {
    pub fn can_afford(self, stake: u64) -> bool {
        self.unlimited || self.funds >= stake
    }

    pub(super) fn reserve(&mut self, stake: u64) -> bool {
        if !self.can_afford(stake) {
            return false;
        }
        if !self.unlimited {
            self.funds -= stake;
        }
        true
    }

    pub(super) fn pay(&mut self, payout: u64) {
        if !self.unlimited {
            self.funds = self.funds.saturating_add(payout);
        }
    }

    pub fn apply(&mut self, cheat: Cheat) {
        match cheat {
            Cheat::Cash => self.funds = self.funds.saturating_add(STARTING_UNITS),
            Cheat::Infinity => self.unlimited = true,
            Cheat::Reset => *self = Self::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Cheat {
    Cash,
    Infinity,
    Reset,
}

impl Cheat {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_uppercase().as_str() {
            "CASH1000" => Some(Self::Cash),
            "INFINITY" => Some(Self::Infinity),
            "RESET1000" => Some(Self::Reset),
            _ => None,
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Cash => "К обычному балансу добавлено 1 000 фишек.",
            Self::Infinity => "Включён безлимитный баланс.",
            Self::Reset => "Баланс восстановлен до 1 000 фишек.",
        }
    }
}
