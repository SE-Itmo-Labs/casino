use leptos::prelude::*;

use super::{odds::OddsControls, scenes::RouletteBets};
use crate::{
    app::Club,
    game::{Game, Outcome, SERIES_ROUNDS, chips},
};

#[component]
pub(super) fn PlayControls(club: Club) -> impl IntoView {
    let active_hand =
        move || club.game.get() == Game::Blackjack && club.pending_game() == Some(Game::Blackjack);
    let complete = move || {
        club.session
            .with(|session| session.series_complete(club.game.get()))
    };
    let affordable = move || {
        let index = club.stake_index.get();
        club.session.with(|session| {
            session
                .wallet
                .can_afford(session.settings.stakes[index] * 2)
        })
    };
    let status = move || {
        let game = club.game.get();
        if let Some(pending) = club.pending_game() {
            if pending != game {
                return format!("Раунд в игре «{}» ещё идёт.", pending.name());
            }
            return match game {
                Game::Slots => "Барабаны вращаются…",
                Game::Wheel => "Колесо вращается…",
                Game::Roulette => "Шарик в движении…",
                Game::Blackjack => "Ваш ход. Возьмите карту или остановитесь.",
            }
            .into();
        }
        club.session.with(|session| {
            let played = match game {
                Game::Slots => !session.slots.rounds.is_empty(),
                Game::Wheel => session.wheel_sector.is_some(),
                Game::Roulette => session.roulette.result.is_some(),
                Game::Blackjack => !session.blackjack.rounds.is_empty(),
            };
            let last_play = session
                .history
                .iter()
                .find(|play| play.game == game)
                .filter(|_| played);
            match last_play {
                Some(play) if play.payout > 0 => {
                    format!("{} · выплата {}", play.result, chips(play.payout))
                }
                Some(play) => play.result.clone(),
                None => String::new(),
            }
        })
    };
    view! {
        <div class="play-controls">
            <div class="control-heading">
                <h2>{move || club.game.get().name()}</h2>
                <p>{move || club.game.get().description()}</p>
            </div>
            <Show when=move || matches!(club.game.get(), Game::Slots | Game::Blackjack)>
                <SeriesTracker club />
            </Show>
            <Show when=move || !complete()>
                <fieldset disabled=move || club.pending_game().is_some()>
                    <legend>"Ставка"</legend>
                    <div class="stakes">
                        {(0..3).map(|index| view! {
                            <button type="button" class="stake" class:chosen=move || club.stake_index.get() == index
                                aria-pressed=move || club.stake_index.get() == index
                                disabled=move || club.session.with(|session| !session.wallet.can_afford(session.settings.stakes[index] * 2))
                                on:click=move |_| club.stake_index.set(index)
                            >
                                {move || chips(club.session.with(|session| session.settings.stakes[index] * 2))}
                            </button>
                        }).collect_view()}
                    </div>
                </fieldset>
            </Show>
            <Show when=move || !complete() && club.game.get() != Game::Blackjack>
                <OddsControls club />
            </Show>
            <Show when=move || club.game.get() == Game::Blackjack && complete()>
                <QuestionCard club />
            </Show>
            <Show when=move || club.game.get() == Game::Roulette>
                <RouletteBets club />
            </Show>
            <div class="play-actions">
                <Show when=active_hand fallback=move || view! {
                    <button type="button" class="primary"
                        disabled=move || club.pending_game().is_some() || (!complete() && !affordable())
                        on:click=move |_| {
                            let game = club.game.get_untracked();
                            if club.session.with_untracked(|session| session.series_complete(game)) {
                                club.new_series(game);
                            } else {
                                club.start(game);
                            }
                        }
                    >
                        <span aria-hidden="true">"✦"</span>
                        {move || match (club.game.get(), complete()) {
                            (Game::Blackjack, true) => "Новый матч",
                            (Game::Slots, true) => "Новая серия",
                            (Game::Slots, false) => "Крутить барабаны",
                            (Game::Blackjack, false) => "Раздать карты",
                            (Game::Wheel, _) => "Крутить колесо",
                            (Game::Roulette, _) => "Запустить рулетку",
                        }}
                    </button>
                }>
                    <div class="hand-actions">
                        <button type="button" class="primary" on:click=move |_| club.play_card(true)>"Взять карту"</button>
                        <button type="button" class="secondary" on:click=move |_| club.play_card(false)>"Стоп"</button>
                    </div>
                </Show>
                <Show when=move || club.game.get() == Game::Slots && !complete()
                    && club.session.with(|session| !session.slots.rounds.is_empty())
                >
                    <button class="end-series" type="button" disabled=move || club.pending_game().is_some()
                        on:click=move |_| club.end_slots()>"Завершить серию"</button>
                </Show>
            </div>
            <Show when=move || !complete() && club.pending_game().is_none() && !affordable()>
                <p class="form-error" role="status">"Не хватает фишек на выбранную ставку."</p>
            </Show>
            <div class="round-status" role="status">{status}</div>
            <Show when=move || club.game.get() == Game::Wheel>
                <WheelEditor club />
            </Show>
        </div>
    }
}

#[component]
fn SeriesTracker(club: Club) -> impl IntoView {
    let tracking = move || {
        let game = club.game.get();
        club.session.with(|session| match game {
            Game::Slots => {
                let total: u32 = session.slots.rounds.iter().map(|round| round.total()).sum();
                (
                    session.slots.rounds.len(),
                    session.slots.complete(),
                    format!("Очки серии: {total}"),
                )
            }
            Game::Blackjack => {
                let wins = session
                    .blackjack
                    .rounds
                    .iter()
                    .filter(|round| **round == Outcome::Win)
                    .count();
                let losses = session
                    .blackjack
                    .rounds
                    .iter()
                    .filter(|round| **round == Outcome::Loss)
                    .count();
                let draws = session.blackjack.rounds.len() - wins - losses;
                (
                    session.blackjack.rounds.len(),
                    session.blackjack.result().is_some(),
                    format!("Побед: {wins} · Ничьих: {draws} · Поражений: {losses}"),
                )
            }
            Game::Wheel | Game::Roulette => (0, false, String::new()),
        })
    };
    view! {
        <div class="series-tracker">
            <img src="assets/trophy.png" alt="" width="44" height="44" draggable="false" />
            <div>
                <strong>{move || {
                    let (rounds, complete, _) = tracking();
                    if complete {
                        format!("Сыграно раундов: {rounds} из {SERIES_ROUNDS}")
                    } else {
                        format!("Раунд {} из {SERIES_ROUNDS}", rounds + 1)
                    }
                }}</strong>
                <span>{move || tracking().2}</span>
            </div>
        </div>
    }
}

#[component]
fn QuestionCard(club: Club) -> impl IntoView {
    let revealed = RwSignal::new(false);
    view! {
        <div class="question-card" role="region" aria-label="Вопрос по итогам матча">
            {move || club.session.with(|session| {
                let Some(result) = session.blackjack.result() else { return ().into_any() };
                let questions = result.questions();
                let (question, answer) = questions[session.blackjack.question.unwrap_or(0) % questions.len()];
                view! {
                    <strong>{format!("{} · {}", result.label(), result.difficulty())}</strong>
                    <p>{question}</p>
                    <button type="button" class="end-series"
                        aria-expanded=move || revealed.get()
                        on:click=move |_| revealed.update(|revealed| *revealed = !*revealed)
                    >{move || if revealed.get() { "Скрыть ответ" } else { "Показать ответ" }}</button>
                    <Show when=move || revealed.get()><p class="question-answer">{answer}</p></Show>
                }.into_any()
            })}
        </div>
    }
}

#[component]
fn WheelEditor(club: Club) -> impl IntoView {
    let initial = club
        .session
        .with_untracked(|session| session.settings.wheel_text.clone());
    let draft = RwSignal::new(initial);
    let status = RwSignal::new(None::<Result<bool, String>>);
    view! {
        <form class="wheel-editor" on:submit=move |event| {
            event.prevent_default();
            status.set(Some(club.save_wheel(draft.get_untracked())));
        }>
            <label for="wheel-sectors">"Секторы колеса"</label>
            <p id="wheel-editor-help">"Один сектор на строку. Для выплаты добавьте множитель, например «Приз | 2»."</p>
            <textarea id="wheel-sectors" rows="6" maxlength="2400" aria-describedby="wheel-editor-help"
                prop:value=move || draft.get()
                disabled=move || club.pending_game() == Some(Game::Wheel)
                on:input=move |event| {
                    draft.set(event_target_value(&event));
                    status.set(None);
                }
            ></textarea>
            <button type="submit" class="secondary"
                disabled=move || club.pending_game() == Some(Game::Wheel)
            >"Сохранить секторы"</button>
            {move || match status.get() {
                Some(Ok(true)) => view! { <p class="editor-success" role="status">"Секторы сохранены."</p> }.into_any(),
                Some(Ok(false)) => view! {
                    <p class="form-error" role="status">"Секторы применены до перезагрузки. Сохранение в браузере недоступно."</p>
                }.into_any(),
                Some(Err(error)) => view! { <p class="form-error" role="alert">{error}</p> }.into_any(),
                None => ().into_any(),
            }}
        </form>
    }
}
