use leptos::prelude::*;

use crate::{app::Club, game::chips};

#[component]
pub(super) fn WalletHeader(club: Club) -> impl IntoView {
    let unlimited = move || club.session.with(|session| session.wallet.unlimited);
    let button_label = move || {
        if unlimited() {
            "Вернуть обычный баланс"
        } else {
            "Включить бесконечные фишки"
        }
    };
    view! {
        <div class="wallet">
            <span class="chip-icon" aria-hidden="true">"✦"</span>
            <div>
                <span class="wallet-label">"Баланс"</span>
                <strong>
                    <span class="wallet-value" class:infinity=unlimited>
                        {move || club.session.with(|session| {
                            if session.wallet.unlimited { "∞".into() } else { chips(session.wallet.funds) }
                        })}
                    </span>
                    <span>" фишек"</span>
                </strong>
            </div>
            <button type="button" class="wallet-infinity"
                title=button_label aria-label=button_label aria-pressed=unlimited
                disabled=move || club.pending_game().is_some()
                on:click=move |_| club.toggle_infinity()
            >"∞"</button>
        </div>
    }
}

#[component]
pub(super) fn CheatCodes(club: Club) -> impl IntoView {
    let code = RwSignal::new(String::new());
    let result = RwSignal::new(None::<Result<&'static str, &'static str>>);
    view! {
        <details class="cheat-codes">
            <summary>"Чит-коды"</summary>
            <p><code>"CASH1000"</code>" добавляет 1 000, "<code>"INFINITY"</code>" включает безлимит, "<code>"RESET1000"</code>" возвращает 1 000."</p>
            <form on:submit=move |event| {
                event.prevent_default();
                let outcome = club.redeem(&code.get_untracked());
                if outcome.is_ok() {
                    code.set(String::new());
                }
                result.set(Some(outcome));
            }>
                <fieldset disabled=move || club.pending_game().is_some()>
                    <input type="text" aria-label="Чит-код" placeholder="Чит-код" maxlength="24" autocomplete="off"
                        prop:value=move || code.get()
                        on:input=move |event| code.set(event_target_value(&event))
                    />
                    <button class="secondary" type="submit">"Применить"</button>
                </fieldset>
                {move || result.get().map(|result| view! {
                    <p role="status" class:form-error=result.is_err()>{result.unwrap_or_else(|error| error)}</p>
                })}
            </form>
        </details>
    }
}
