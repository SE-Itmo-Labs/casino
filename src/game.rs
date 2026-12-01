use serde::{Deserialize, Serialize};

pub const HISTORY_LIMIT: usize = 20;
pub const WHEEL_PAYOUTS: [u64; 8] = [2, 0, 0, 0, 0, 1, 4, 0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Game {
    #[default]
    Slots,
    Wheel,
    Blackjack,
}

impl Game {
    pub const ALL: [Self; 3] = [Self::Slots, Self::Wheel, Self::Blackjack];

    pub fn name(self) -> &'static str {
        match self {
            Self::Slots => "Слот-машина",
            Self::Wheel => "Колесо фортуны",
            Self::Blackjack => "21 очко",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Slots => "7",
            Self::Wheel => "✺",
            Self::Blackjack => "♠",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Slots => "Соберите два или три одинаковых символа.",
            Self::Wheel => "Сектор под указателем определяет выплату.",
            Self::Blackjack => "Наберите больше очков, чем дилер, не превысив 21.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub starting_balance: u64,
    pub stakes: [u64; 3],
    pub motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            starting_balance: 1_000,
            stakes: [10, 25, 50],
            motion: true,
        }
    }
}

impl Settings {
    pub fn valid(&self) -> bool {
        (1..=1_000_000).contains(&self.starting_balance)
            && self.stakes.iter().all(|bet| (1..=10_000).contains(bet))
            && self.stakes[0] < self.stakes[1]
            && self.stakes[1] < self.stakes[2]
    }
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
    Gem,
    Star,
    Club,
    Moon,
}

impl Symbol {
    pub const ALL: [Self; 5] = [Self::Seven, Self::Gem, Self::Star, Self::Club, Self::Moon];

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Seven => "7",
            Self::Gem => "♦",
            Self::Star => "★",
            Self::Club => "♣",
            Self::Moon => "☾",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Seven => "seven",
            Self::Gem => "gem",
            Self::Star => "star",
            Self::Club => "club",
            Self::Moon => "moon",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Seven => "семёрка",
            Self::Gem => "ромб",
            Self::Star => "звезда",
            Self::Club => "трефа",
            Self::Moon => "луна",
        }
    }

    pub fn triple_multiplier(self) -> u64 {
        match self {
            Self::Seven => 25,
            Self::Gem => 12,
            Self::Star => 8,
            Self::Club => 5,
            Self::Moon => 5,
        }
    }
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

    fn finish(&mut self, stake: u64) -> (u64, &'static str) {
        let player = score(&self.player);
        match (Self::natural(&self.player), Self::natural(&self.dealer)) {
            (true, true) => return (stake, "Ничья"),
            (true, false) => return (stake / 2 * 5, "Блэкджек"),
            (false, true) => return (0, "Блэкджек у дилера"),
            (false, false) => {}
        }
        if player > 21 {
            return (0, "Перебор");
        }
        while score(&self.dealer) < 17 {
            let Some(card) = self.deck.pop() else { break };
            self.dealer.push(card);
        }
        let dealer = score(&self.dealer);
        if dealer > 21 || player > dealer {
            (stake * 2, "Победа")
        } else if player == dealer {
            (stake, "Ничья")
        } else {
            (0, "Дилер выиграл")
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Pending {
    Slots { stake: u64, symbols: [Symbol; 3] },
    Wheel { stake: u64, sector: usize },
    Blackjack { stake: u64, hand: Hand },
}

impl Pending {
    pub fn game(&self) -> Game {
        match self {
            Self::Slots { .. } => Game::Slots,
            Self::Wheel { .. } => Game::Wheel,
            Self::Blackjack { .. } => Game::Blackjack,
        }
    }

    fn stake(&self) -> u64 {
        match self {
            Self::Slots { stake, .. }
            | Self::Wheel { stake, .. }
            | Self::Blackjack { stake, .. } => *stake,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub settings: Settings,
    pub balance: u64,
    pub history: Vec<Play>,
    pub pending: Option<Pending>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl Session {
    pub fn new(settings: Settings) -> Self {
        Self {
            balance: settings.starting_balance * 2,
            settings,
            history: Vec::new(),
            pending: None,
        }
    }

    pub fn begin(&mut self, round: Pending) -> bool {
        let stake = round.stake();
        if self.pending.is_some()
            || !self.settings.stakes.iter().any(|bet| *bet * 2 == stake)
            || stake > self.balance
        {
            return false;
        }
        self.balance -= stake;
        self.pending = Some(round);
        true
    }

    pub fn finish(&mut self) -> Option<Hand> {
        let round = self.pending.take()?;
        let game = round.game();
        let stake = round.stake();
        let (payout, result, hand) = match round {
            Pending::Slots {
                symbols: [a, b, c], ..
            } => {
                let (multiplier, result) = if a == b && b == c {
                    (a.triple_multiplier(), "Три символа")
                } else if a == b || a == c || b == c {
                    (1, "Два символа")
                } else {
                    (0, "Без совпадений")
                };
                (stake * multiplier, result, None)
            }
            Pending::Wheel { sector, .. } => {
                let multiplier = WHEEL_PAYOUTS[sector];
                let result = match multiplier {
                    0 => "Пустой сектор",
                    1 => "Возврат ставки",
                    _ => "Призовой сектор",
                };
                (stake * multiplier, result, None)
            }
            Pending::Blackjack { mut hand, .. } => {
                let (payout, result) = hand.finish(stake);
                (payout, result, Some(hand))
            }
        };
        self.balance = self.balance.saturating_add(payout);
        self.history.insert(
            0,
            Play {
                game,
                stake,
                payout,
                result: result.into(),
            },
        );
        self.history.truncate(HISTORY_LIMIT);
        hand
    }
}
