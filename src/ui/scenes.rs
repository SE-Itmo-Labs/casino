use leptos::prelude::*;
use serde::Serialize;

use crate::{
    app::{Club, SceneSpin},
    game::{
        Game, Pending, Symbol,
        roulette::{self, Bet, ORDER, RED},
    },
};

#[derive(Serialize)]
struct Spin<T> {
    #[serde(flatten)]
    clock: SceneSpin,
    target: T,
}

#[derive(Serialize)]
struct SlotsFrame {
    motion: bool,
    visible: [usize; 3],
    spin: Option<Spin<[usize; 3]>>,
    round: usize,
}

#[derive(Serialize)]
struct RouletteFrame {
    motion: bool,
    visible: Option<u8>,
    spin: Option<Spin<u8>>,
    order: &'static [u8],
    red: &'static [u8],
    win: bool,
}

#[component]
pub fn SlotsScene(club: Club) -> impl IntoView {
    let frame = move || {
        let motion = club.motion();
        let clock = club.scene_spin.get().filter(|_| motion);
        let visible = club.last_slot_round().symbols.map(Symbol::index);
        let frame = club.session.with(|session| SlotsFrame {
            motion,
            visible,
            round: session.slots.rounds.len(),
            spin: match (&session.pending, clock) {
                (Some(Pending::Slots { symbols, .. }), Some(clock)) => Some(Spin {
                    clock,
                    target: symbols.map(Symbol::index),
                }),
                _ => None,
            },
        });
        serde_json::to_string(&frame).unwrap_or_default()
    };
    view! {
        <casino-scene class="casino-scene" data-scene="slots" data-frame=frame aria-hidden="true"></casino-scene>
        <div class="slot-hud" aria-hidden="true">
            {move || {
                let spinning = club.pending_game() == Some(Game::Slots);
                let round = club.last_slot_round();
                if spinning {
                    return view! { <span class="slot-hud-spinning">"Барабаны вращаются"</span> }.into_any();
                }
                round.symbols.into_iter().zip(round.points).map(|(symbol, points)| view! {
                    <span><b>{symbol.glyph()}</b>{format!("+{points}")}</span>
                }).collect_view().into_any()
            }}
        </div>
    }
}

#[component]
pub fn RouletteStage(club: Club) -> impl IntoView {
    let result = move || club.session.with(|session| session.roulette.result);
    let spinning = move || club.pending_game() == Some(Game::Roulette);
    let label = move || {
        if spinning() {
            "Шарик в движении".into()
        } else {
            result()
                .map(roulette::result_label)
                .unwrap_or_else(|| "Выберите ставку за столом".into())
        }
    };
    let frame = move || {
        let motion = club.motion();
        let clock = club.scene_spin.get().filter(|_| motion);
        let frame = club.session.with(|session| RouletteFrame {
            motion,
            visible: session.roulette.result,
            spin: match (&session.pending, clock) {
                (Some(Pending::Roulette { number, .. }), Some(clock)) => Some(Spin {
                    clock,
                    target: *number,
                }),
                _ => None,
            },
            order: &ORDER,
            red: &RED,
            win: session
                .history
                .iter()
                .find(|play| play.game == Game::Roulette)
                .is_some_and(|play| play.payout > 0),
        });
        serde_json::to_string(&frame).unwrap_or_default()
    };
    let step = 360.0 / ORDER.len() as f64;
    let stops = ORDER
        .iter()
        .enumerate()
        .map(|(index, number)| {
            let color = match roulette::color(*number) {
                "green" => "#34764e",
                "red" => "#933b38",
                _ => "#1a1b1b",
            };
            format!(
                "{color} {}deg {}deg",
                index as f64 * step,
                (index + 1) as f64 * step
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    view! {
        <casino-scene class="casino-scene" data-scene="roulette" data-frame=frame aria-hidden="true"></casino-scene>
        <div class="roulette-fallback" aria-hidden="true">
            <div class="wheel-pointer"></div>
            <div class="roulette-flat-rotor" class:spinning=spinning
                style=move || {
                    let index = result().and_then(|number| ORDER.iter().position(|pocket| *pocket == number)).unwrap_or_default();
                    format!("background:conic-gradient(from {}deg, {stops});--rotor-angle:{}deg", -step / 2.0, -(index as f64) * step)
                }
            >
                {ORDER.into_iter().enumerate().map(|(index, number)| view! {
                    <span style=format!("--angle:{}deg", index as f64 * step)>{number}</span>
                }).collect_view()}
                <div class="roulette-flat-hub">"✦"</div>
            </div>
        </div>
        <div class="roulette-hud" role="status">{label}</div>
    }
}

#[component]
pub fn RouletteBets(club: Club) -> impl IntoView {
    let selected = move || club.session.with(|session| session.roulette.bet);
    view! {
        <fieldset class="roulette-bets" disabled=move || club.pending_game().is_some()>
            <legend>"Ставка на столе"</legend>
            <div class="roulette-table">
                {(0..=36).map(|number| {
                    let bet = Bet::Number(number);
                    view! {
                        <button type="button" class=format!("number-bet {}", roulette::color(number))
                            class:chosen=move || selected() == bet
                            aria-label=format!("Число {number}")
                            aria-pressed=move || selected() == bet
                            on:click=move |_| club.select_bet(bet)
                        >{number}</button>
                    }
                }).collect_view()}
            </div>
            <div class="outside-bets">
                {[Bet::Red, Bet::Black, Bet::Even, Bet::Odd].into_iter().map(|bet| view! {
                    <button type="button" class="stake"
                        class:chosen=move || selected() == bet
                        class:red={bet == Bet::Red}
                        class:black={bet == Bet::Black}
                        aria-pressed=move || selected() == bet
                        on:click=move |_| club.select_bet(bet)
                    >{bet.label()}</button>
                }).collect_view()}
            </div>
            <p class="chosen-bet">{move || format!("Выбрано: {}", selected().label())}</p>
        </fieldset>
    }
}
