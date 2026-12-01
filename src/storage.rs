use crate::game::{Pending, Session, WHEEL_PAYOUTS};

const KEY: &str = "velvet-club.session.v1";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load() -> Session {
    let mut session = local_storage()
        .and_then(|storage| storage.get_item(KEY).ok().flatten())
        .and_then(|serialized| serde_json::from_str::<Session>(&serialized).ok())
        .filter(|session| {
            session.settings.valid()
                && !matches!(session.pending, Some(Pending::Wheel { sector, .. }) if sector >= WHEEL_PAYOUTS.len())
        })
        .unwrap_or_default();

    if matches!(
        session.pending,
        Some(Pending::Slots { .. } | Pending::Wheel { .. })
    ) {
        session.finish();
        save(&session);
    }
    session
}

pub fn save(session: &Session) {
    if let Some(storage) = local_storage()
        && let Ok(serialized) = serde_json::to_string(session)
    {
        let _ = storage.set_item(KEY, &serialized);
    }
}
