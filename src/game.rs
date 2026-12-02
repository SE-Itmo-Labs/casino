pub mod roulette;

use serde::{Deserialize, Serialize};

use self::roulette::{Bet, Roulette, result_label};

pub const SERIES_ROUNDS: usize = 3;
pub const WHEEL_MIN_SECTORS: usize = 2;
pub const WHEEL_MAX_SECTORS: usize = 24;
const HISTORY_LIMIT: usize = 20;
const DEFAULT_WHEEL: &str = "Двойная выплата | 2\nБез приза | 0\nБез приза | 0\nБез приза | 0\nБез приза | 0\nВозврат ставки | 1\nГлавный приз | 4\nБез приза | 0";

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
#[serde(default)]
pub struct Settings {
    pub stakes: [u64; 3],
    pub motion: bool,
    pub wheel_text: String,
    pub jackpot_chance: u8,
    pub symbol_points: [u16; Symbol::COUNT],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            stakes: [10, 25, 50],
            motion: true,
            wheel_text: DEFAULT_WHEEL.into(),
            jackpot_chance: 5,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sector {
    pub label: String,
    pub multiplier: Option<u64>,
}

pub fn parse_wheel(text: &str) -> Result<Vec<Sector>, String> {
    let mut sectors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (label, multiplier) = match line.split_once('|') {
            Some((label, value)) => {
                let multiplier = value
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(|value| *value <= 100);
                let Some(multiplier) = multiplier else {
                    return Err(format!(
                        "Строка {}: укажите множитель от 0 до 100.",
                        index + 1
                    ));
                };
                (label.trim(), Some(multiplier))
            }
            None => (line, None),
        };
        if label.is_empty() || label.chars().count() > 80 {
            return Err(format!(
                "Строка {}: название должно содержать от 1 до 80 символов.",
                index + 1
            ));
        }
        sectors.push(Sector {
            label: label.into(),
            multiplier,
        });
        if sectors.len() > WHEEL_MAX_SECTORS {
            break;
        }
    }
    if !(WHEEL_MIN_SECTORS..=WHEEL_MAX_SECTORS).contains(&sectors.len()) {
        return Err(format!(
            "Укажите от {WHEEL_MIN_SECTORS} до {WHEEL_MAX_SECTORS} непустых строк."
        ));
    }
    Ok(sectors)
}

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

pub fn spin_slots(
    chance: u8,
    roll: f64,
    mut choose_index: impl FnMut(usize) -> usize,
) -> [Symbol; 3] {
    if roll * 100.0 < f64::from(chance) {
        return [Symbol::Seven; 3];
    }
    let count = Symbol::COUNT;
    // The zero combination is 777. The remaining combinations are equally likely.
    let index = 1 + choose_index(count.pow(3) - 1);
    [
        Symbol::ALL[index / count / count],
        Symbol::ALL[index / count % count],
        Symbol::ALL[index % count],
    ]
}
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

    fn finish(&mut self, stake: u64) -> (u64, Outcome, &'static str) {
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
    pub history: Vec<Play>,
    pub pending: Option<Pending>,
    pub selected_game: Option<Game>,
    pub slots: SlotSeries,
    pub blackjack: BlackjackSeries,
    pub wheel_sector: Option<usize>,
    pub roulette: Roulette,
}

impl Session {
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
        {
            return false;
        }
        self.pending = Some(round);
        true
    }

    pub fn finish(&mut self) {
        let Some(round) = self.pending.take() else {
            return;
        };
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
