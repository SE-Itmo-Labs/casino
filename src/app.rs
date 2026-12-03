use std::time::Duration;

use crate::game::{
    Cheat, Game, Hand, Pending, Sector, Session, SlotRound, Symbol, choose_outcome, parse_wheel,
    roulette::{self, Bet},
    score, spin_slots,
};
use leptos::{leptos_dom::helpers::set_timeout_with_handle, prelude::*};
use serde::Serialize;

use crate::storage;

#[derive(Clone, Copy, Serialize)]
pub(crate) struct SceneSpin {
    pub(crate) started: f64,
    pub(crate) duration: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct Club {
    pub(crate) session: RwSignal<Session>,
    pub(crate) game: RwSignal<Game>,
    pub(crate) stake_index: RwSignal<usize>,
    pub(crate) wheel: Memo<Vec<Sector>>,
    pub(crate) wheel_turn: RwSignal<f64>,
    pub(crate) scene_spin: RwSignal<Option<SceneSpin>>,
    pub(crate) settings_open: RwSignal<bool>,
}

impl Club {
    pub(crate) fn new() -> Self {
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

    pub(crate) fn pending_game(self) -> Option<Game> {
        self.session
            .with(|session| session.pending.as_ref().map(Pending::game))
    }

    pub(crate) fn store(self, session: Session) -> bool {
        let saved = storage::save(&session);
        self.session.set(session);
        saved
    }

    pub(crate) fn select(self, game: Game) {
        let mut session = self.session.get_untracked();
        session.selected_game = Some(game);
        self.store(session);
        self.game.set(game);
    }

    pub(crate) fn motion(self) -> bool {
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

    pub(crate) fn select_bet(self, bet: Bet) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() && bet.valid() {
            session.roulette.bet = bet;
            self.store(session);
        }
    }

    pub(crate) fn toggle_infinity(self) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() {
            session.wallet.unlimited = !session.wallet.unlimited;
            self.store(session);
        }
    }

    pub(crate) fn redeem(self, code: &str) -> Result<&'static str, &'static str> {
        let mut session = self.session.get_untracked();
        if session.pending.is_some() {
            return Err("Дождитесь окончания раунда.");
        }
        let cheat = Cheat::parse(code).ok_or("Неизвестный чит-код.")?;
        session.wallet.apply(cheat);
        self.store(session);
        Ok(cheat.message())
    }

    pub(crate) fn set_win_chance(self, game: Game, chance: Option<u8>) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() {
            session.settings.set_win_chance(game, chance);
            self.store(session);
        }
    }

    pub(crate) fn set_jackpot_chance(self, chance: u8) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() {
            session.settings.jackpot_chance = chance.min(100);
            let custom_win = session.settings.win_chance(Game::Slots);
            session.settings.set_win_chance(Game::Slots, custom_win);
            self.store(session);
        }
    }

    pub(crate) fn start(self, game: Game) {
        let mut session = self.session.get_untracked();
        let stake = session.settings.stakes[self.stake_index.get_untracked()] * 2;
        if session.pending.is_some()
            || session.series_complete(game)
            || !session.wallet.can_afford(stake)
        {
            return;
        }
        let sectors = self.wheel.with_untracked(Vec::len);
        let round = match game {
            Game::Slots => {
                let symbols = spin_slots(
                    session.settings.jackpot_chance,
                    session.settings.slot_win_chance,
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
                sector: self.wheel.with_untracked(|sectors| {
                    let indexes: Vec<_> = (0..sectors.len()).collect();
                    choose_outcome(
                        &indexes,
                        session.settings.wheel_win_chance,
                        js_sys::Math::random,
                        random_index,
                        |index| sectors[index].is_win(),
                    )
                }),
            },
            Game::Blackjack => Pending::Blackjack {
                stake,
                hand: Hand::deal(random_index),
            },
            Game::Roulette => Pending::Roulette {
                stake,
                bet: session.roulette.bet,
                number: choose_outcome(
                    &roulette::ORDER,
                    session.settings.roulette_win_chance,
                    js_sys::Math::random,
                    random_index,
                    |number| session.roulette.bet.multiplier(number) > 0,
                ),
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

    pub(crate) fn play_card(self, hit: bool) {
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

    pub(crate) fn last_slot_round(self) -> SlotRound {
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

    pub(crate) fn save_wheel(self, text: String) -> Result<bool, String> {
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

    pub(crate) fn end_slots(self) {
        let mut session = self.session.get_untracked();
        if session.pending.is_none() && !session.slots.rounds.is_empty() {
            session.slots.ended = true;
            self.store(session);
        }
    }

    pub(crate) fn new_series(self, game: Game) {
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

    pub(crate) fn reset(self) {
        let mut session = self.session.get_untracked();
        if session.pending.is_some() {
            return;
        }
        session.reset();
        self.store(session);
        self.stake_index.set(0);
        self.wheel_turn.set(0.0);
        self.scene_spin.set(None);
    }
}

fn random_index(length: usize) -> usize {
    (js_sys::Math::random() * length as f64) as usize
}
