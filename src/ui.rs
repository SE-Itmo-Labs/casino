mod scenes;

use leptos::{html, prelude::*};
use scenes::{RouletteBets, RouletteStage, SlotsScene};

use crate::{
    Club,
    game::{Card, Game, Outcome, Pending, SERIES_ROUNDS, Sector, Symbol, chips, score},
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
                            on:click=move |_| club.select(game)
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
                        <div><span class="wallet-label">"Баланс"</span><strong aria-label="Безлимитный баланс"><span class="infinity" aria-hidden="true">"∞"</span><span>" фишек"</span></strong></div>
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
                    <div class="stage"
                        class:slots-stage=move || club.game.get() == Game::Slots
                        class:roulette-stage=move || club.game.get() == Game::Roulette
                    >
                        {move || match club.game.get() {
                            Game::Slots => view! { <SlotsScene club /><SlotsBoard club /> }.into_any(),
                            Game::Wheel => view! { <WheelBoard club /> }.into_any(),
                            Game::Blackjack => view! { <BlackjackBoard club /> }.into_any(),
                            Game::Roulette => view! { <RouletteStage club /> }.into_any(),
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
    let round = Memo::new(move |_| club.last_slot_round());
    view! {
        <div class="slots-board">
            <img class="stage-money" src="assets/money-rain.png" alt="" draggable="false" />
            <div class="machine" class:spinning=spinning>
                <span class="machine-stud top left"></span><span class="machine-stud top right"></span>
                <span class="machine-stud bottom left"></span><span class="machine-stud bottom right"></span>
                <div class="machine-name" aria-hidden="true"><span>"✦"</span>"VELVET"<span>"✦"</span></div>
                <div class="reels" role="img" aria-label=move || {
                    if spinning() {
                        return "Барабаны вращаются".to_owned();
                    }
                    let round = round.get();
                    let symbols = round.symbols.into_iter().zip(round.points)
                        .map(|(symbol, points)| format!("{}: {points}", symbol.name()))
                        .collect::<Vec<_>>().join(", ");
                    format!("Символы и очки: {symbols}")
                }>
                    {(0..3).map(|index| view! {
                        <div class="reel" style= format!("--reel-index:{index}")>
                            <div class="reel-value" aria-hidden="true">
                                <span class="symbol" class:seven=move || round.get().symbols[index] == Symbol::Seven>
                                    {move || round.get().symbols[index].glyph()}
                                </span>
                                <span class="reel-score">{move || format!("+{}", round.get().points[index])}</span>
                            </div>
                            <div class="reel-strip" aria-hidden="true">
                                {Symbol::ALL.into_iter().cycle().skip(index).take(Symbol::COUNT * 2).map(|symbol| view! {
                                    <span class="symbol" class:seven={symbol == Symbol::Seven}>{symbol.glyph()}</span>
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
    view! {
        <div class="wheel-board" role="img" aria-label=move || {
            if club.pending_game() == Some(Game::Wheel) {
                "Колесо вращается".into()
            } else {
                let index = club.session.with(|session| session.wheel_sector).unwrap_or(0);
                club.wheel.with(|sectors| format!("Сектор под указателем: {}", sectors[index].label))
            }
        }>
            <div class="wheel-pointer" aria-hidden="true"></div>
            {move || view! { <WheelFace club sectors=club.wheel.get() /> }}
        </div>
    }
}

#[component]
fn WheelFace(club: Club, sectors: Vec<Sector>) -> impl IntoView {
    let count = sectors.len();
    let step = 360.0 / count as f64;
    let stops = (0..count)
        .map(|index| {
            let color = WHEEL_COLORS[index % WHEEL_COLORS.len()];
            format!(
                "{color} {}deg {}deg",
                index as f64 * step,
                (index + 1) as f64 * step
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    view! {
        <div class="wheel-face" class:many-sectors={count > 9}
            style=move || format!(
                "background:conic-gradient(from {}deg, {stops});--wheel-turn:{}deg",
                -step / 2.0,
                club.wheel_turn.get(),
            )
            aria-hidden="true"
        >
            {sectors.into_iter().enumerate().map(|(index, sector)| {
                let show_label = count <= 9 && sector.label.chars().count() <= 9;
                let marker = if show_label { sector.label.clone() } else { (index + 1).to_string() };
                view! {
                    <div class="wheel-segment" style=format!("--angle:{}deg", index as f64 * step)>
                        <span class:wheel-label=show_label title=sector.label>{marker}</span>
                    </div>
                }
            }).collect_view()}
            <span class="wheel-hub">"✦"</span>
        </div>
    }
}

#[component]
fn BlackjackBoard(club: Club) -> impl IntoView {
    let visible_hand = move || {
        club.session.with(|session| match &session.pending {
            Some(Pending::Blackjack { hand, .. }) => Some(hand.clone()),
            _ => session.blackjack.last_hand.clone(),
        })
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
            <Show when=move || club.motion()
                && club.session.with(|session| session.blackjack.result() == Some(Outcome::Loss))
            >
                <video class="loss-animation" src="assets/blackjack-loss.mp4"
                    width="640" height="480" autoplay muted prop:muted=true playsinline controls
                    aria-label="Анимация поражения в матче"
                ></video>
            </Show>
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
    let complete = move || {
        club.session
            .with(|session| session.series_complete(club.game.get()))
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
                                on:click=move |_| club.stake_index.set(index)
                            >
                                {move || chips(club.session.with(|session| session.settings.stakes[index] * 2))}
                            </button>
                        }).collect_view()}
                    </div>
                </fieldset>
            </Show>
            <Show when=move || club.game.get() == Game::Slots && !complete()>
                <JackpotControl club />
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
                        disabled=move || club.pending_game().is_some()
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
fn JackpotControl(club: Club) -> impl IntoView {
    let chance = move || club.session.with(|session| session.settings.jackpot_chance);
    view! {
        <label class="jackpot-control">
            <span>"Шанс джекпота 777"<strong>{move || format!("{}%", chance())}</strong></span>
            <input id="jackpot-chance" type="range" min="0" max="100" step="1"
                prop:value=move || chance().to_string()
                aria-valuetext=move || format!("{}%", chance())
                disabled=move || club.pending_game() == Some(Game::Slots)
                on:input=move |event| {
                    let Ok(value) = event_target_value(&event).parse::<u8>() else { return };
                    let mut session = club.session.get_untracked();
                    session.settings.jackpot_chance = value.min(100);
                    club.store(session);
                }
            />
        </label>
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
            <h2>{move || match club.game.get() {
                Game::Slots => "Значения символов",
                Game::Wheel => "Список секторов",
                Game::Blackjack | Game::Roulette => "Таблица выплат",
            }}</h2>
            {move || match club.game.get() {
                Game::Slots => view! {
                    <dl class="payouts">
                        {Symbol::ALL.into_iter().map(|symbol| view! {
                            <div>
                                <dt><span class="payout-symbol" class:seven={symbol == Symbol::Seven} aria-hidden="true">{symbol.glyph()}</span>{symbol.name()}</dt>
                                <dd>{move || club.session.with(|session| format!("{} очк.", session.settings.symbol_points[symbol.index()]))}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                    <p class="rules-note">"Очки всех трёх символов идут в зачёт серии. Три семёрки дают выплату ×25."</p>
                }.into_any(),
                Game::Wheel => view! {
                    <dl class="payouts sector-list">
                        {move || club.wheel.get().into_iter().enumerate().map(|(index, sector)| view! {
                            <div class:active-sector=move || club.session.with(|session| session.wheel_sector == Some(index))>
                                <dt><span class="sector-number">{index + 1}</span>{" "}<span>{sector.label}</span></dt>
                                <dd>{sector.multiplier.map(|multiplier| format!("×{multiplier}"))}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                }.into_any(),
                Game::Roulette => view! {
                    <dl class="payouts">
                        <div><dt>"Угаданное число, включая 0"</dt><dd>"×36"</dd></div>
                        <div><dt>"Красное или чёрное"</dt><dd>"×2"</dd></div>
                        <div><dt>"Чётное или нечётное"</dt><dd>"×2"</dd></div>
                    </dl>
                    <p class="rules-note">"Если выпадает 0, выигрывает только ставка на зеро."</p>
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
                    <button class="reset-button" type="button" disabled=move || matches!(club.pending_game(), Some(Game::Slots | Game::Wheel | Game::Roulette))
                        on:click=move |_| confirm_reset.set(true)>"Сбросить сессию"</button>
                }>
                    <div class="reset-confirm">
                        <p>"История и текущие серии будут очищены. Настройки игр сохранятся."</p>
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
