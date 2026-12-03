use leptos::prelude::*;

use crate::{
    app::Club,
    game::{Game, natural_slots_win_chance, roulette::ORDER},
};

#[component]
pub(super) fn OddsControls(club: Club) -> impl IntoView {
    let game = move || club.game.get();
    let jackpot = move || club.session.with(|session| session.settings.jackpot_chance);
    let custom = move || {
        club.session
            .with(|session| session.settings.win_chance(game()))
    };
    let natural = move || match game() {
        Game::Slots => natural_slots_win_chance(jackpot()),
        Game::Wheel => club.wheel.with(|sectors| {
            100.0 * sectors.iter().filter(|sector| sector.is_win()).count() as f64
                / sectors.len() as f64
        }),
        Game::Roulette => {
            let bet = club.session.with(|session| session.roulette.bet);
            100.0
                * ORDER
                    .iter()
                    .filter(|&&number| bet.multiplier(number) > 0)
                    .count() as f64
                / ORDER.len() as f64
        }
        Game::Blackjack => 0.0,
    };
    let value = move || custom().unwrap_or_else(|| natural().round() as u8);
    let mixed = move || {
        game() != Game::Wheel
            || club.wheel.with(|sectors| {
                sectors.iter().any(|sector| sector.is_win())
                    && sectors.iter().any(|sector| !sector.is_win())
            })
    };
    view! {
        <fieldset class="odds-controls" disabled=move || club.pending_game().is_some()>
            <label class="jackpot-control">
                <span>"Шанс выигрыша"<strong>{move || {
                    if !mixed() || custom().is_none() { format!("≈{:.1}%", natural()).replace('.', ",") }
                    else { format!("{}%", value()) }
                }}</strong></span>
                <input id="win-chance" type="range"
                    min=move || if game() == Game::Slots { jackpot().to_string() } else { "0".into() }
                    max="100" step="1" disabled=move || !mixed()
                    prop:value=move || {
                        if mixed() { value() } else { natural().round() as u8 }.to_string()
                    }
                    on:input=move |event| {
                        if let Ok(chance) = event_target_value(&event).parse::<u8>() {
                            club.set_win_chance(game(), Some(chance));
                        }
                    }
                />
            </label>
            <Show when=move || custom().is_some()>
                <button class="end-series odds-reset" type="button" on:click=move |_| club.set_win_chance(game(), None)>
                    "Вернуть обычный шанс"
                </button>
            </Show>
            <Show when=move || !mixed()>
                <p class="odds-note">"Для настройки добавьте и выигрышные, и невыигрышные секторы."</p>
            </Show>
            <Show when=move || game() == Game::Slots>
                <label class="jackpot-control">
                    <span>"Из них джекпот 777"<strong>{move || format!("{}%", jackpot())}</strong></span>
                    <input id="jackpot-chance" type="range" min="0" max="100" step="1"
                        prop:value=move || jackpot().to_string()
                        aria-valuetext=move || format!("{}%", jackpot())
                        on:input=move |event| {
                            if let Ok(chance) = event_target_value(&event).parse::<u8>() {
                                club.set_jackpot_chance(chance);
                            }
                        }
                    />
                </label>
            </Show>
        </fieldset>
    }
}
