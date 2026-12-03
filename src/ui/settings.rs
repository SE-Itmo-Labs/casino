use leptos::{html, prelude::*};

use super::wallet::CheatCodes;
use crate::{app::Club, game::Symbol};

#[component]
pub(super) fn SettingsDialog(club: Club) -> impl IntoView {
    let initial = club
        .session
        .with_untracked(|session| session.settings.clone());
    let bets = initial.stakes.map(|bet| RwSignal::new(bet.to_string()));
    let symbol_points = initial
        .symbol_points
        .map(|points| RwSignal::new(points.to_string()));
    let motion = RwSignal::new(initial.motion);
    let error = RwSignal::new(None::<&'static str>);
    let confirm_reset = RwSignal::new(false);
    let dialog = NodeRef::<html::Dialog>::new();
    Effect::new(move |_| {
        if let Some(dialog) = dialog.get() {
            let _ = dialog.show_modal();
        }
    });

    view! {
        <dialog node_ref=dialog class="settings-dialog" aria-labelledby="settings-title" on:close=move |_| club.settings_open.set(false)>
            <form on:submit=move |event| {
                event.prevent_default();
                let mut session = club.session.get_untracked();
                session.settings.stakes = bets.map(|value| value.get_untracked().parse().unwrap_or_default());
                if !session.settings.valid_stakes() {
                    error.set(Some("Укажите три ставки в порядке возрастания."));
                    return;
                }
                let points = symbol_points.map(|value| value.get_untracked().parse().unwrap_or(u16::MAX));
                if points.iter().any(|points| *points > 999) {
                    error.set(Some("Укажите целые значения символов от 0 до 999."));
                    return;
                }
                session.settings.symbol_points = points;
                session.settings.motion = motion.get_untracked();
                club.store(session);
                if let Some(dialog) = dialog.get_untracked() {
                    dialog.close();
                }
            }>
                <div class="settings-heading">
                    <h2 id="settings-title">"Настройки"</h2>
                    <button class="icon-button" type="button" aria-label="Закрыть настройки" on:click=move |_| {
                        if let Some(dialog) = dialog.get_untracked() {
                            dialog.close();
                        }
                    }>"×"</button>
                </div>
                <fieldset class="settings-stakes">
                    <legend>"Варианты ставки"</legend>
                    <div class="stakes">
                        {bets.into_iter().enumerate().map(|(index, value)| view! {
                            <input type="number" min="1" max="10000" required
                                aria-label=format!("Вариант ставки {}", index + 1)
                                prop:value=move || value.get()
                                on:input=move |event| value.set(event_target_value(&event))
                            />
                        }).collect_view()}
                    </div>
                </fieldset>
                <fieldset class="settings-symbols">
                    <legend>"Очки символов"</legend>
                    <div class="symbol-settings">
                        {Symbol::ALL.into_iter().zip(symbol_points).map(|(symbol, value)| view! {
                            <label>
                                <span><span class="payout-symbol" class:seven={symbol == Symbol::Seven} aria-hidden="true">{symbol.glyph()}</span>{symbol.name()}</span>
                                <input type="number" min="0" max="999" required
                                    prop:value=move || value.get()
                                    on:input=move |event| value.set(event_target_value(&event))
                                />
                            </label>
                        }).collect_view()}
                    </div>
                </fieldset>
                <label class="motion-option">
                    <input type="checkbox" prop:checked=move || motion.get()
                        on:change=move |event| motion.set(event_target_checked(&event))
                    />
                    "Анимация игр"
                </label>
                {move || error.get().map(|text| view! { <p class="form-error" role="alert">{text}</p> })}
                <button class="primary" type="submit">"Сохранить настройки"</button>
                <Show when=move || confirm_reset.get() fallback=move || view! {
                    <button class="reset-button" type="button" disabled=move || club.pending_game().is_some()
                        on:click=move |_| confirm_reset.set(true)>"Сбросить сессию"</button>
                }>
                    <div class="reset-confirm">
                        <p>"История и серии будут очищены, баланс вернётся к 1 000 фишек. Настройки игр сохранятся."</p>
                        <button class="reset-button" type="button" disabled=move || club.pending_game().is_some() on:click=move |_| {
                            club.reset();
                            if let Some(dialog) = dialog.get_untracked() {
                                dialog.close();
                            }
                        }>"Подтвердить сброс"</button>
                        <button class="secondary" type="button" on:click=move |_| confirm_reset.set(false)>"Отмена"</button>
                    </div>
                </Show>
            </form>
            <CheatCodes club />
        </dialog>
    }
}
