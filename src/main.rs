mod game;
mod storage;
mod ui;

use std::time::Duration;

use game::{Game, Hand, Pending, Session, Symbol, WHEEL_PAYOUTS, score};
use leptos::{leptos_dom::helpers::set_timeout_with_handle, prelude::*};

#[derive(Clone, Copy)]
struct Club {
    session: RwSignal<Session>,
    game: RwSignal<Game>,
    stake_index: RwSignal<usize>,
    symbols: RwSignal<[Symbol; 3]>,
    wheel_turn: RwSignal<f64>,
    wheel_sector: RwSignal<usize>,
    hand: RwSignal<Option<Hand>>,
    settings_open: RwSignal<bool>,
}

impl Club {
    fn new() -> Self {
        let session = storage::load();
        let initial_game = if matches!(session.pending, Some(Pending::Blackjack { .. })) {
            Game::Blackjack
        } else {
            Game::Slots
        };
        Self {
            session: RwSignal::new(session),
            game: RwSignal::new(initial_game),
            stake_index: RwSignal::new(0),
            symbols: RwSignal::new([Symbol::Seven, Symbol::Gem, Symbol::Star]),
            wheel_turn: RwSignal::new(0.0),
            wheel_sector: RwSignal::new(0),
            hand: RwSignal::new(None),
            settings_open: RwSignal::new(false),
        }
    }

    fn stake(self) -> u64 {
        self.session
            .with(|session| session.settings.stakes[self.stake_index.get()] * 2)
    }

    fn pending_game(self) -> Option<Game> {
        self.session
            .with(|session| session.pending.as_ref().map(Pending::game))
    }

    fn store(self, session: Session) {
        storage::save(&session);
        self.session.set(session);
    }

    fn motion(self) -> bool {
        self.session.with(|session| session.settings.motion)
            && !web_sys::window()
                .and_then(|window| {
                    window
                        .match_media("(prefers-reduced-motion: reduce)")
                        .ok()
                        .flatten()
                })
                .is_some_and(|query| query.matches())
    }

    fn start(self, game: Game) {
        let mut session = self.session.get_untracked();
        let stake = session.settings.stakes[self.stake_index.get_untracked()] * 2;
        let round = match game {
            Game::Slots => Pending::Slots {
                stake,
                symbols: std::array::from_fn(|_| Symbol::ALL[random_index(Symbol::ALL.len())]),
            },
            Game::Wheel => Pending::Wheel {
                stake,
                sector: random_index(WHEEL_PAYOUTS.len()),
            },
            Game::Blackjack => Pending::Blackjack {
                stake,
                hand: Hand::deal(random_index),
            },
        };
        if !session.begin(round) {
            return;
        }

        let delay = match &session.pending {
            Some(Pending::Wheel { sector, .. }) => {
                let current = self.wheel_turn.get_untracked();
                let sector_step = 360.0 / WHEEL_PAYOUTS.len() as f64;
                let target = -(*sector as f64) * sector_step;
                self.wheel_turn
                    .set(current + 1440.0 + (target - current).rem_euclid(360.0));
                2200
            }
            Some(Pending::Slots { .. }) => 900,
            Some(Pending::Blackjack { hand, .. }) if hand.has_natural() => {
                self.hand.set(session.finish());
                0
            }
            _ => {
                self.hand.set(None);
                0
            }
        };
        self.store(session);

        if game != Game::Blackjack
            && (!self.motion()
                || set_timeout_with_handle(
                    move || self.finish_spin(),
                    Duration::from_millis(delay),
                )
                .is_err())
        {
            self.finish_spin();
        }
    }

    fn finish_spin(self) {
        let mut session = self.session.get_untracked();
        match session.pending {
            Some(Pending::Slots { symbols, .. }) => self.symbols.set(symbols),
            Some(Pending::Wheel { sector, .. }) => self.wheel_sector.set(sector),
            _ => return,
        }
        session.finish();
        self.store(session);
    }

    fn play_card(self, hit: bool) {
        let mut session = self.session.get_untracked();
        let Some(Pending::Blackjack { hand, .. }) = &mut session.pending else {
            return;
        };
        if hit {
            hand.hit();
        }
        if !hit || score(&hand.player) >= 21 {
            self.hand.set(session.finish());
        }
        self.store(session);
    }

    fn reset(self) {
        let settings = self
            .session
            .with_untracked(|session| session.settings.clone());
        self.store(Session::new(settings));
        self.stake_index.set(0);
        self.symbols.set([Symbol::Seven, Symbol::Gem, Symbol::Star]);
        self.wheel_turn.set(0.0);
        self.wheel_sector.set(0);
        self.hand.set(None);
    }
}

fn random_index(length: usize) -> usize {
    (js_sys::Math::random() * length as f64) as usize
}

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
