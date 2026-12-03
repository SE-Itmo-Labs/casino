use leptos::prelude::*;

use crate::{
    app::Club,
    game::{Game, Symbol, chips},
};

#[component]
pub(super) fn History(club: Club) -> impl IntoView {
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
pub(super) fn Rules(club: Club) -> impl IntoView {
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
