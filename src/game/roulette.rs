use serde::{Deserialize, Serialize};

pub const ORDER: [u8; 37] = [
    0, 32, 15, 19, 4, 21, 2, 25, 17, 34, 6, 27, 13, 36, 11, 30, 8, 23, 10, 5, 24, 16, 33, 1, 20,
    14, 31, 9, 22, 18, 29, 7, 28, 12, 35, 3, 26,
];
pub const RED: [u8; 18] = [
    1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36,
];

pub fn color(number: u8) -> &'static str {
    match number {
        0 => "green",
        number if RED.contains(&number) => "red",
        _ => "black",
    }
}

pub fn result_label(number: u8) -> String {
    let color = match color(number) {
        "green" => "зеро",
        "red" => "красное",
        _ => "чёрное",
    };
    format!("{number} · {color}")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bet {
    #[default]
    Red,
    Black,
    Even,
    Odd,
    Number(u8),
}

impl Bet {
    pub fn label(self) -> String {
        match self {
            Self::Red => "Красное".into(),
            Self::Black => "Чёрное".into(),
            Self::Even => "Чётное".into(),
            Self::Odd => "Нечётное".into(),
            Self::Number(number) => format!("Число {number}"),
        }
    }

    pub fn valid(self) -> bool {
        !matches!(self, Self::Number(number) if number > 36)
    }

    pub fn multiplier(self, number: u8) -> u64 {
        match self {
            Self::Number(target) if target == number => 36,
            Self::Red if RED.contains(&number) => 2,
            Self::Black if number != 0 && !RED.contains(&number) => 2,
            Self::Even if number != 0 && number.is_multiple_of(2) => 2,
            Self::Odd if !number.is_multiple_of(2) => 2,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Roulette {
    pub bet: Bet,
    pub result: Option<u8>,
}
