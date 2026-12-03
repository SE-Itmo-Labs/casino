mod boards;
mod controls;
mod history;
mod odds;
mod scenes;
mod settings;
mod wallet;

use leptos::prelude::*;

use self::{
    boards::{BlackjackBoard, SlotsBoard, WheelBoard},
    controls::PlayControls,
    history::{History, Rules},
    scenes::{RouletteStage, SlotsScene},
    settings::SettingsDialog,
    wallet::WalletHeader,
};
use crate::{app::Club, game::Game};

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
                    <WalletHeader club />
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
