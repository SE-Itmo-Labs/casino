mod game;
mod storage;
mod ui;

use std::time::Duration;

use game::{
    Game, Hand, Pending, Sector, Session, SlotRound, Symbol, parse_wheel,
    roulette::{self, Bet},
    score, spin_slots,
};
use leptos::{leptos_dom::helpers::set_timeout_with_handle, prelude::*};
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
struct SceneSpin {
    started: f64,
    duration: u32,
}

#[derive(Clone, Copy)]
struct Club {
    session: RwSignal<Session>,
    game: RwSignal<Game>,
    stake_index: RwSignal<usize>,
    wheel: Memo<Vec<Sector>>,
    wheel_turn: RwSignal<f64>,
    scene_spin: RwSignal<Option<SceneSpin>>,
    settings_open: RwSignal<bool>,
}

impl Club {
    fn new() -> Self {
        let mut data = storage::load();
        let initial_game = data
            .selected_game
            .unwrap_or_else(|| data.pending.as_ref().map(Pending::game).unwrap_or_default());
        if data.blackjack.result().is_some() && data.blackjack.question.is_none() {
            data.blackjack.assign_question(random_index);
            storage::save(&data);
        }
        let wheel_turn = data.wheel_sector.map_or(0.0, |sector| {
            -(sector as f64) * 360.0 / data.settings.wheel().len() as f64
        });
        let session = RwSignal::new(data);
        Self {
            session,
            game: RwSignal::new(initial_game),
            stake_index: RwSignal::new(0),
            wheel: Memo::new(move |_| session.with(|session| session.settings.wheel())),
            wheel_turn: RwSignal::new(wheel_turn),
            scene_spin: RwSignal::new(None),
            settings_open: RwSignal::new(false),
        }
    }

    fn pending_game(self) -> Option<Game> {
        self.session
            .with(|session| session.pending.as_ref().map(Pending::game))
    }

    fn store(self, session: Session) -> bool {
        let saved = storage::save(&session);
        self.session.set(session);
        saved
    }

    fn select(self, game: Game) {
        let mut session = self.session.get_untracked();
        session.selected_game = Some(game);
        self.store(session);
        self.game.set(game);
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

    fn select_bet(self, bet: Bet) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() && bet.valid() {
            session.roulette.bet = bet;
            self.store(session);
        }
    }

    fn start(self, game: Game) {
        let mut session = self.session.get_untracked();
        let stake = session.settings.stakes[self.stake_index.get_untracked()] * 2;
        let sectors = self.wheel.with_untracked(Vec::len);
        let round = match game {
            Game::Slots => {
                let symbols = spin_slots(
                    session.settings.jackpot_chance,
                    js_sys::Math::random(),
                    random_index,
                );
                let points =
                    Some(symbols.map(|symbol| session.settings.symbol_points[symbol.index()]));
                Pending::Slots {
                    stake,
                    symbols,
                    points,
                }
            }
            Game::Wheel => Pending::Wheel {
                stake,
                sector: random_index(sectors),
            },
            Game::Blackjack => Pending::Blackjack {
                stake,
                hand: Hand::deal(random_index),
            },
            Game::Roulette => Pending::Roulette {
                stake,
                bet: session.roulette.bet,
                number: roulette::ORDER[random_index(roulette::ORDER.len())],
            },
        };
        if !session.begin(round) {
            return;
        }

        let delay = match &session.pending {
            Some(Pending::Wheel { sector, .. }) => {
                let current = self.wheel_turn.get_untracked();
                let target = -(*sector as f64) * 360.0 / sectors as f64;
                self.wheel_turn
                    .set(current + 1440.0 + (target - current).rem_euclid(360.0));
                2200
            }
            Some(Pending::Slots { .. }) => 3200,
            Some(Pending::Roulette { .. }) => 5800,
            Some(Pending::Blackjack { hand, .. }) if hand.has_natural() => {
                session.finish();
                session.blackjack.assign_question(random_index);
                0
            }
            _ => 0,
        };
        let motion = self.motion();
        self.scene_spin.set(
            (motion && matches!(game, Game::Slots | Game::Roulette)).then(|| SceneSpin {
                started: web_sys::window()
                    .and_then(|window| window.performance())
                    .map_or_else(js_sys::Date::now, |clock| clock.now()),
                duration: delay,
            }),
        );
        self.store(session);

        if delay != 0
            && (!motion
                || set_timeout_with_handle(
                    move || self.finish_spin(),
                    Duration::from_millis(u64::from(delay)),
                )
                .is_err())
        {
            self.finish_spin();
        }
    }

    fn finish_spin(self) {
        let mut session = self.session.get_untracked();
        if matches!(
            session.pending,
            Some(Pending::Slots { .. } | Pending::Wheel { .. } | Pending::Roulette { .. })
        ) {
            session.finish();
            self.store(session);
        }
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
            session.finish();
            session.blackjack.assign_question(random_index);
        }
        self.store(session);
    }

    fn last_slot_round(self) -> SlotRound {
        self.session.with(|session| {
            session
                .slots
                .rounds
                .last()
                .copied()
                .unwrap_or_else(|| SlotRound {
                    symbols: Symbol::INITIAL,
                    points: Symbol::INITIAL
                        .map(|symbol| session.settings.symbol_points[symbol.index()]),
                })
        })
    }

    fn save_wheel(self, text: String) -> Result<bool, String> {
        let mut session = self.session.get_untracked();
        if matches!(session.pending, Some(Pending::Wheel { .. })) {
            return Err("Дождитесь остановки колеса.".into());
        }
        let sectors = parse_wheel(&text)?;
        if sectors != self.wheel.get_untracked() {
            session.wheel_sector = None;
            self.wheel_turn.set(0.0);
        }
        session.settings.wheel_text = text;
        Ok(self.store(session))
    }

    fn end_slots(self) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() && !session.slots.rounds.is_empty() {
            session.slots.ended = true;
            self.store(session);
        }
    }

    fn new_series(self, game: Game) {
        let mut session = self.session.get_untracked();
        if session.pending.is_some() || !session.series_complete(game) {
            return;
        }
        match game {
            Game::Slots => session.slots = Default::default(),
            Game::Blackjack => session.blackjack = Default::default(),
            Game::Wheel | Game::Roulette => return,
        }
        self.store(session);
    }

    fn reset(self) {
        let session = self.session.get_untracked();
        if matches!(
            session.pending,
            Some(Pending::Slots { .. } | Pending::Wheel { .. } | Pending::Roulette { .. })
        ) {
            return;
        }
        self.store(Session {
            settings: session.settings,
            selected_game: session.selected_game,
            ..Session::default()
        });
        self.stake_index.set(0);
        self.wheel_turn.set(0.0);
        self.scene_spin.set(None);
    }
}

fn random_index(length: usize) -> usize {
    (js_sys::Math::random() * length as f64) as usize
}

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
