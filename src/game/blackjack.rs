use serde::{Deserialize, Serialize};

use super::SERIES_ROUNDS;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Card(u8);

impl Card {
    fn rank(self) -> u8 {
        self.0 % 13 + 1
    }

    pub fn label(self) -> String {
        match self.rank() {
            1 => "A".into(),
            11 => "J".into(),
            12 => "Q".into(),
            13 => "K".into(),
            rank => rank.to_string(),
        }
    }

    pub fn suit(self) -> &'static str {
        ["♠", "♥", "♣", "♦"][(self.0 / 13 % 4) as usize]
    }

    pub fn red(self) -> bool {
        matches!(self.suit(), "♥" | "♦")
    }
}

pub fn score(cards: &[Card]) -> u8 {
    let mut total: u16 = cards
        .iter()
        .map(|card| u16::from(card.rank().min(10)))
        .sum();
    if total <= 11 && cards.iter().any(|card| card.rank() == 1) {
        total += 10;
    }
    total.min(u16::from(u8::MAX)) as u8
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hand {
    pub player: Vec<Card>,
    pub dealer: Vec<Card>,
    deck: Vec<Card>,
}

impl Hand {
    pub fn deal(mut choose_index: impl FnMut(usize) -> usize) -> Self {
        let mut deck: Vec<_> = (0..52).map(Card).collect();
        for last in (1..deck.len()).rev() {
            deck.swap(last, choose_index(last + 1));
        }
        let player = vec![deck[51], deck[49]];
        let dealer = vec![deck[50], deck[48]];
        deck.truncate(48);
        Self {
            player,
            dealer,
            deck,
        }
    }

    fn natural(cards: &[Card]) -> bool {
        cards.len() == 2 && score(cards) == 21
    }

    pub fn has_natural(&self) -> bool {
        Self::natural(&self.player) || Self::natural(&self.dealer)
    }

    pub fn hit(&mut self) {
        if let Some(card) = self.deck.pop() {
            self.player.push(card);
        }
    }

    pub(super) fn finish(&mut self, stake: u64) -> (u64, Outcome, &'static str) {
        let player = score(&self.player);
        match (Self::natural(&self.player), Self::natural(&self.dealer)) {
            (true, true) => return (stake, Outcome::Draw, "Ничья"),
            (true, false) => return (stake / 2 * 5, Outcome::Win, "Блэкджек"),
            (false, true) => return (0, Outcome::Loss, "Блэкджек у дилера"),
            (false, false) => {}
        }
        if player > 21 {
            return (0, Outcome::Loss, "Перебор");
        }
        while score(&self.dealer) < 17 {
            let Some(card) = self.deck.pop() else { break };
            self.dealer.push(card);
        }
        let dealer = score(&self.dealer);
        if dealer > 21 || player > dealer {
            (stake * 2, Outcome::Win, "Победа")
        } else if player == dealer {
            (stake, Outcome::Draw, "Ничья")
        } else {
            (0, Outcome::Loss, "Дилер выиграл")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Win,
    Draw,
    Loss,
}

impl Outcome {
    pub fn label(self) -> &'static str {
        match self {
            Self::Win => "Победа",
            Self::Draw => "Ничья",
            Self::Loss => "Поражение",
        }
    }

    pub fn difficulty(self) -> &'static str {
        match self {
            Self::Win => "Лёгкий вопрос",
            Self::Draw => "Средний вопрос",
            Self::Loss => "Сложный вопрос",
        }
    }

    pub fn questions(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Win => &[
                ("Сколько минут в одном часе?", "60 минут."),
                (
                    "Какой цвет получится, если смешать жёлтую и синюю краску?",
                    "Зелёный.",
                ),
                ("Как называется столица Италии?", "Рим."),
            ],
            Self::Draw => &[
                (
                    "Какой химический элемент обозначают символом Fe?",
                    "Железо.",
                ),
                ("Сколько диагоналей у пятиугольника?", "Пять."),
                ("Кто написал пьесу «Вишнёвый сад»?", "Антон Чехов."),
            ],
            Self::Loss => &[
                (
                    "Чему равна сумма внутренних углов двенадцатиугольника?",
                    "1800°. Для n сторон сумма равна (n − 2) × 180°.",
                ),
                (
                    "Как называется граница вокруг чёрной дыры, из-за которой свет уже не может выйти наружу?",
                    "Горизонт событий.",
                ),
                (
                    "Какое наименьшее натуральное число делится на каждое число от 1 до 10?",
                    "2520.",
                ),
            ],
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BlackjackSeries {
    pub rounds: Vec<Outcome>,
    pub last_hand: Option<Hand>,
    pub question: Option<usize>,
}

impl BlackjackSeries {
    pub fn result(&self) -> Option<Outcome> {
        if self.rounds.len() < SERIES_ROUNDS {
            return None;
        }
        let score: i32 = self
            .rounds
            .iter()
            .map(|round| match round {
                Outcome::Win => 1,
                Outcome::Draw => 0,
                Outcome::Loss => -1,
            })
            .sum();
        Some(match score.cmp(&0) {
            std::cmp::Ordering::Greater => Outcome::Win,
            std::cmp::Ordering::Equal => Outcome::Draw,
            std::cmp::Ordering::Less => Outcome::Loss,
        })
    }

    pub fn assign_question(&mut self, choose_index: impl FnOnce(usize) -> usize) {
        if let Some(result) = self.result()
            && self.question.is_none()
        {
            self.question = Some(choose_index(result.questions().len()));
        }
    }
}
