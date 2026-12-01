use leptos::{html, prelude::*};

use crate::{
    Club,
    game::{Card, Game, Pending, Settings, Symbol, WHEEL_PAYOUTS, chips, score},
};

#[component]
pub fn App() -> impl IntoView {
    let club = Club::new();
    view! {
        <div class="shell" class:low-motion=move || !club.motion()>
            <aside class="sidebar">
                <div class="brand">
                    <span class="brand-mark" aria-hidden="true"><span>"✦"</span></span>
                    <div class="brand-text"><strong>"VELVET"</strong><span>"CLUB"</span></div>
                </div>
                <nav class="game-nav" aria-label="Игры">
                    <p class="nav-label">"Игры"</p>
                    {Game::ALL.into_iter().map(|game| view! {
                        <button
                            type="button"
                            class="nav-item"
                            class:active=move || club.game.get() == game
                            aria-current=move || (club.game.get() == game).then_some("page")
                            on:click=move |_| club.game.set(game)
                        >
                            <span class="nav-icon" aria-hidden="true">{game.icon()}</span>
                            <span>{game.name()}</span>
                        </button>
                    }).collect_view()}
                </nav>
                <div class="sidebar-bottom">
                    <button class="nav-item settings-link" type="button" on:click=move |_| club.settings_open.set(true)>
                        <span class="nav-icon gear" aria-hidden="true">"⚙"</span><span>"Настройки"</span>
                    </button>
                    <div class="local-note"><span class="local-dot"></span>"Сохранение в браузере"</div>
                </div>
            </aside>

            <header class="topbar">
                <div class="breadcrumbs">"Velvet Club"<span aria-hidden="true">"/"</span><strong>"Игровой зал"</strong></div>
                <div class="header-right">
                    <span class="demo-label"><span></span>"Демо-режим"</span>
                    <div class="wallet">
                        <span class="chip-icon" aria-hidden="true">"✦"</span>
                        <div><span class="wallet-label">"Баланс"</span><strong>{move || chips(club.session.with(|session| session.balance))}<span>" фишек"</span></strong></div>
                    </div>
                </div>
            </header>

            <main class="content">
                <div class="title-row">
                    <div>
                        <h1>"Игровой зал"</h1>
                        <p>"Классические игры на виртуальные фишки."</p>
                    </div>
                </div>
                <section class="game-panel" aria-label=move || club.game.get().name()>
                    <div class="stage">
                        {move || match club.game.get() {
                            Game::Slots => view! { <SlotsBoard club /> }.into_any(),
                            Game::Wheel => view! { <WheelBoard club /> }.into_any(),
                            Game::Blackjack => view! { <BlackjackBoard club /> }.into_any(),
                        }}
                    </div>
                    <PlayControls club />
                </section>
                <div class="details-grid">
                    <History club />
                    <Rules club />
                </div>
                <footer><span>"© Velvet Club"</span><span>"Только виртуальные фишки"</span></footer>
            </main>
            <Show when=move || club.settings_open.get()>
                <SettingsDialog club />
            </Show>
        </div>
    }
}

#[component]
fn SlotsBoard(club: Club) -> impl IntoView {
    let spinning = move || club.pending_game() == Some(Game::Slots);
    view! {
        <div class="slots-board">
            <div class="machine" class:spinning=spinning>
                <span class="machine-stud top left"></span><span class="machine-stud top right"></span>
                <span class="machine-stud bottom left"></span><span class="machine-stud bottom right"></span>
                <div class="machine-name" aria-hidden="true"><span>"✦"</span>"VELVET"<span>"✦"</span></div>
                <div class="reels" role="img" aria-label=move || {
                    if spinning() {
                        return "Барабаны вращаются".to_owned();
                    }
                    let names = club.symbols.get().map(Symbol::name).join(", ");
                    format!("Символы барабанов: {names}")
                }>
                    {(0..3).map(|index| view! {
                        <div class="reel" style= format!("--reel-index:{index}")>
                            <div class="reel-value" aria-hidden="true">
                                <span class=move || format!("symbol {}", club.symbols.get()[index].class())>
                                    {move || club.symbols.get()[index].glyph()}
                                </span>
                            </div>
                            <div class="reel-strip" aria-hidden="true">
                                {Symbol::ALL.into_iter().cycle().skip(index).take(10).map(|symbol| view! {
                                    <span class=format!("symbol {}", symbol.class())>{symbol.glyph()}</span>
                                }).collect_view()}
                            </div>
                        </div>
                    }).collect_view()}
                </div>
                <div class="machine-trim" aria-hidden="true"><span></span><span>"✦"</span><span></span></div>
            </div>
        </div>
    }
}

const WHEEL_COLORS: [&str; 8] = [
    "#ae863f", "#173e32", "#77543b", "#174c3e", "#ae863f", "#36574a", "#a1564e", "#163d33",
];

#[component]
fn WheelBoard(club: Club) -> impl IntoView {
    let step = 360.0 / WHEEL_PAYOUTS.len() as f64;
    let stops = WHEEL_COLORS
        .iter()
        .enumerate()
        .map(|(index, color)| {
            format!(
                "{color} {}deg {}deg",
                index as f64 * step,
                (index + 1) as f64 * step
            )
        })
        .collect::<Vec<_>>()
        .join(", ");

    view! {
        <div class="wheel-board" role="img" aria-label=move || {
            if club.pending_game() == Some(Game::Wheel) {
                "Колесо вращается".into()
            } else {
                format!("Сектор под указателем: ×{}", WHEEL_PAYOUTS[club.wheel_sector.get()])
            }
        }>
            <div class="wheel-pointer" aria-hidden="true"></div>
            <div class="wheel-face"
                style=move || format!(
                    "background:conic-gradient(from {}deg, {stops});--wheel-turn:{}deg",
                    -step / 2.0,
                    club.wheel_turn.get(),
                )
                aria-hidden="true"
            >
                {WHEEL_PAYOUTS.into_iter().enumerate().map(|(index, payout)| view! {
                    <div class="wheel-segment" style=format!("--angle:{}deg", index as f64 * step)>
                        <span>{format!("×{payout}")}</span>
                    </div>
                }).collect_view()}
                <span class="wheel-hub">"✦"</span>
            </div>
        </div>
    }
}

#[component]
fn BlackjackBoard(club: Club) -> impl IntoView {
    let visible_hand = move || {
        club.session
            .with(|session| match &session.pending {
                Some(Pending::Blackjack { hand, .. }) => Some(hand.clone()),
                _ => None,
            })
            .or_else(|| club.hand.get())
    };
    view! {
        <div class="blackjack-board">
            {move || {
                let hand = visible_hand();
                let hide_dealer = club.pending_game() == Some(Game::Blackjack);
                let dealer = hand.as_ref().map(|hand| hand.dealer.clone()).unwrap_or_default();
                let player = hand.map(|hand| hand.player).unwrap_or_default();
                view! {
                    <CardHand title="Дилер" cards=dealer hide_second=hide_dealer />
                    <div class="table-divider" aria-hidden="true"><span>"♠"</span></div>
                    <CardHand title="Вы" cards=player hide_second=false />
                }
            }}
        </div>
    }
}

#[component]
fn CardHand(title: &'static str, cards: Vec<Card>, hide_second: bool) -> impl IntoView {
    let points = if cards.is_empty() || hide_second {
        "—".into()
    } else {
        score(&cards).to_string()
    };
    let card_tiles = if cards.is_empty() {
        (0..2)
            .map(|_| view! { <div class="playing-card placeholder" aria-hidden="true">"♠"</div> })
            .collect_view()
            .into_any()
    } else {
        cards.into_iter().enumerate().map(|(index, card)| {
            if hide_second && index == 1 {
                view! { <div class="playing-card card-back" aria-label="Закрытая карта">"✦"</div> }.into_any()
            } else {
                view! {
                    <div class="playing-card face-up" class:red=card.red() aria-label=format!("{} {}", card.label(), card.suit())>
                        <span class="card-rank" aria-hidden="true">{card.label()}</span>
                        <span class="card-suit" aria-hidden="true">{card.suit()}</span>
                    </div>
                }.into_any()
            }
        }).collect_view().into_any()
    };
    view! {
        <div class="hand">
            <div class="hand-heading"><span>{title}</span><strong>{points}</strong></div>
            <div class="cards">{card_tiles}</div>
        </div>
    }
}

#[component]
fn PlayControls(club: Club) -> impl IntoView {
    let active_hand =
        move || club.game.get() == Game::Blackjack && club.pending_game() == Some(Game::Blackjack);
    let status = move || {
        let game = club.game.get();
        if let Some(pending) = club.pending_game() {
            if pending != game {
                return format!("Раунд в игре «{}» ещё идёт.", pending.name());
            }
            return match game {
                Game::Slots => "Барабаны вращаются…",
                Game::Wheel => "Колесо вращается…",
                Game::Blackjack => "Ваш ход. Возьмите карту или остановитесь.",
            }
            .into();
        }
        let stake = club.stake();
        club.session.with(|session| {
            if stake > session.balance {
                return "Недостаточно фишек для этой ставки.".into();
            }
            let Some(play) = session.history.iter().find(|play| play.game == game) else {
                return "Выберите ставку, чтобы начать.".into();
            };
            if play.payout > 0 {
                format!("{} · выплата {} фишек", play.result, chips(play.payout))
            } else {
                play.result.clone()
            }
        })
    };
    view! {
        <div class="play-controls">
            <div class="control-heading">
                <h2>{move || club.game.get().name()}</h2>
                <p>{move || club.game.get().description()}</p>
            </div>
            <fieldset disabled=move || club.pending_game().is_some()>
                <legend>"Ставка"</legend>
                <div class="stakes">
                    {(0..3).map(|index| view! {
                        <button type="button" class="stake" class:chosen=move || club.stake_index.get() == index
                            aria-pressed=move || club.stake_index.get() == index
                            disabled=move || club.session.with(|session| session.settings.stakes[index] * 2 > session.balance)
                            on:click=move |_| club.stake_index.set(index)
                        >
                            {move || chips(club.session.with(|session| session.settings.stakes[index] * 2))}
                        </button>
                    }).collect_view()}
                </div>
            </fieldset>
            <div class="play-actions">
                <Show when=active_hand fallback=move || view! {
                    <button type="button" class="primary"
                        disabled=move || club.pending_game().is_some() || club.session.with(|session| session.balance) < club.stake()
                        on:click=move |_| club.start(club.game.get_untracked())
                    >
                        <span aria-hidden="true">"✦"</span>
                        {move || match club.game.get() {
                            Game::Slots => "Крутить барабаны",
                            Game::Wheel => "Крутить колесо",
                            Game::Blackjack => "Раздать карты",
                        }}
                    </button>
                }>
                    <div class="hand-actions">
                        <button type="button" class="primary" on:click=move |_| club.play_card(true)>"Взять карту"</button>
                        <button type="button" class="secondary" on:click=move |_| club.play_card(false)>"Стоп"</button>
                    </div>
                </Show>
            </div>
            <div class="round-status" role="status">{status}</div>
        </div>
    }
}

#[component]
fn History(club: Club) -> impl IntoView {
    view! {
        <section class="info-panel history">
            <h2>"Последние раунды"</h2>
            <div class="table-scroll">
                <table>
                    <thead><tr><th>"Игра"</th><th>"Ставка"</th><th>"Выплата"</th></tr></thead>
                    <tbody>
                        {move || club.session.with(|session| {
                            if session.history.is_empty() {
                                return view! { <tr><td class="empty-history" colspan="3">"Завершённые раунды появятся здесь."</td></tr> }.into_any();
                            }
                            session.history.iter().take(5).map(|play| view! {
                                <tr>
                                    <td><span class="history-game">{play.game.name()}</span><small>{play.result.clone()}</small></td>
                                    <td>{chips(play.stake)}</td>
                                    <td class:positive={play.payout > play.stake}>{chips(play.payout)}</td>
                                </tr>
                            }).collect_view().into_any()
                        })}
                    </tbody>
                </table>
            </div>
        </section>
    }
}

#[component]
fn Rules(club: Club) -> impl IntoView {
    view! {
        <section class="info-panel rules">
            <h2>"Таблица выплат"</h2>
            {move || match club.game.get() {
                Game::Slots => view! {
                    <dl class="payouts">
                        {[Symbol::Seven, Symbol::Gem, Symbol::Star, Symbol::Club, Symbol::Moon].into_iter().map(|symbol| view! {
                            <div>
                                <dt><span class=format!("payout-symbol {}", symbol.class()) aria-hidden="true">{symbol.glyph()}</span>{format!("3 × {}", symbol.name())}</dt>
                                <dd>{format!("×{}", symbol.triple_multiplier())}</dd>
                            </div>
                        }).collect_view()}
                        <div><dt>"Два одинаковых символа"</dt><dd>"×1"</dd></div>
                    </dl>
                }.into_any(),
                Game::Wheel => view! {
                    <dl class="payouts">
                        <div><dt>"Пустой сектор · 5 секторов"</dt><dd>"×0"</dd></div>
                        <div><dt>"Возврат · 1 сектор"</dt><dd>"×1"</dd></div>
                        <div><dt>"Двойная выплата · 1 сектор"</dt><dd>"×2"</dd></div>
                        <div><dt>"Главный сектор · 1 сектор"</dt><dd>"×4"</dd></div>
                    </dl>
                }.into_any(),
                Game::Blackjack => view! {
                    <dl class="payouts">
                        <div><dt>"Блэкджек · 21 с двух карт"</dt><dd>"×2,5"</dd></div>
                        <div><dt>"Победа"</dt><dd>"×2"</dd></div>
                        <div><dt>"Ничья"</dt><dd>"×1"</dd></div>
                        <div><dt>"Проигрыш или перебор"</dt><dd>"×0"</dd></div>
                    </dl>
                    <p class="rules-note">"Дилер берёт карты до 17 очков. Туз стоит 1 или 11 очков."</p>
                }.into_any(),
            }}
        </section>
    }
}

#[component]
fn SettingsDialog(club: Club) -> impl IntoView {
    let initial = club
        .session
        .with_untracked(|session| session.settings.clone());
    let balance = RwSignal::new(initial.starting_balance.to_string());
    let bets = initial.stakes.map(|bet| RwSignal::new(bet.to_string()));
    let motion = RwSignal::new(initial.motion);
    let invalid = RwSignal::new(false);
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
                let settings = Settings {
                    starting_balance: balance.get_untracked().parse().unwrap_or_default(),
                    stakes: bets.map(|value| value.get_untracked().parse().unwrap_or_default()),
                    motion: motion.get_untracked(),
                };
                if !settings.valid() {
                    invalid.set(true);
                    return;
                }
                let mut session = club.session.get_untracked();
                session.settings = settings;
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
                <label class="number-field">
                    "Стартовый баланс"
                    <input type="number" min="1" max="1000000" required
                        prop:value=move || balance.get()
                        on:input=move |event| balance.set(event_target_value(&event))
                    />
                </label>
                <p class="field-note">"Применяется при сбросе сессии."</p>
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
                <label class="motion-option">
                    <input type="checkbox" prop:checked=move || motion.get()
                        on:change=move |event| motion.set(event_target_checked(&event))
                    />
                    "Анимация игр"
                </label>
                <Show when=move || invalid.get()>
                    <p class="form-error" role="alert">"Укажите три ставки в порядке возрастания."</p>
                </Show>
                <button class="primary" type="submit">"Сохранить настройки"</button>
                <Show when=move || confirm_reset.get() fallback=move || view! {
                    <button class="reset-button" type="button" disabled=move || matches!(club.pending_game(), Some(Game::Slots | Game::Wheel))
                        on:click=move |_| confirm_reset.set(true)>"Сбросить сессию"</button>
                }>
                    <div class="reset-confirm">
                        <p>"История игр будет очищена, баланс начнётся заново."</p>
                        <button class="reset-button" type="button" on:click=move |_| {
                            club.reset();
                            if let Some(dialog) = dialog.get_untracked() {
                                dialog.close();
                            }
                        }>"Подтвердить сброс"</button>
                        <button class="secondary" type="button" on:click=move |_| confirm_reset.set(false)>"Отмена"</button>
                    </div>
                </Show>
            </form>
        </dialog>
    }
}
