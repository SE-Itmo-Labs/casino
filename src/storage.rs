use crate::game::{Pending, Session};

const KEY: &str = "velvet-club.session.v1";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load() -> Session {
    let mut session = local_storage()
        .and_then(|storage| storage.get_item(KEY).ok().flatten())
        .and_then(|serialized| serde_json::from_str::<Session>(&serialized).ok())
        .unwrap_or_default();
    session.settings.normalize();

    let sectors = session.settings.wheel().len();
    session.wheel_sector = session.wheel_sector.filter(|index| *index < sectors);
    if matches!(
        session.pending,
        Some(Pending::Slots { .. } | Pending::Wheel { .. })
    ) {
        session.finish();
        save(&session);
    }
    session
}

pub fn save(session: &Session) -> bool {
    let Some(storage) = local_storage() else {
        return false;
    };
    serde_json::to_string(session)
        .is_ok_and(|serialized| storage.set_item(KEY, &serialized).is_ok())
}
