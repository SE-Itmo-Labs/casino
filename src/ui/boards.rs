use leptos::prelude::*;

use crate::{
    app::Club,
    game::{Card, Game, Outcome, Pending, Sector, Symbol, score},
};

#[component]
pub(super) fn SlotsBoard(club: Club) -> impl IntoView {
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
pub(super) fn WheelBoard(club: Club) -> impl IntoView {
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
pub(super) fn BlackjackBoard(club: Club) -> impl IntoView {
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
                    width="640" height="480" autoplay muted prop:muted=true playsinline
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
