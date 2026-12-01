use super::*;

#[test]
fn jackpot_probability_excludes_unintended_sevens() {
    assert_eq!(spin_slots(100, 0.999_999, |_| panic!()), [Symbol::Seven; 3]);
    assert_eq!(spin_slots(5, 0.049, |_| panic!()), [Symbol::Seven; 3]);
    assert_ne!(spin_slots(5, 0.05, |_| 0), [Symbol::Seven; 3]);
    for index in 0..Symbol::COUNT.pow(3) - 1 {
        assert_ne!(spin_slots(0, 0.0, |_| index), [Symbol::Seven; 3]);
    }
}

#[test]
fn slot_series_caps_rounds_and_retains_recorded_points() {
    let mut session = Session::default();
    let round = Pending::Slots {
        stake: 20,
        symbols: [Symbol::Seven; 3],
        points: Some([10, 10, 10]),
    };
    for _ in 0..SERIES_ROUNDS {
        assert!(session.begin(round.clone()));
        session.settings.symbol_points[0] = 100;
        session.finish();
    }
    assert!(session.slots.complete());
    assert!(!session.begin(round));
    assert_eq!(
        session
            .slots
            .rounds
            .iter()
            .map(|round| round.total())
            .sum::<u32>(),
        90
    );
    assert_eq!(session.history[0].payout, 500);
}

#[test]
fn blackjack_requires_three_hands_and_classifies_the_match() {
    for (rounds, expected) in [
        ([Outcome::Win, Outcome::Loss, Outcome::Draw], Outcome::Draw),
        ([Outcome::Win, Outcome::Win, Outcome::Loss], Outcome::Win),
        ([Outcome::Win, Outcome::Loss, Outcome::Loss], Outcome::Loss),
    ] {
        let mut series = BlackjackSeries {
            rounds: rounds[..2].to_vec(),
            ..Default::default()
        };
        series.assign_question(|_| panic!("No question before the third round"));
        assert_eq!(series.result(), None);
        series.rounds.push(rounds[2]);
        assert_eq!(series.result(), Some(expected));
        series.assign_question(|count| count - 1);
        series.assign_question(|_| panic!("A completed match retains its question"));
        assert_eq!(series.question, Some(expected.questions().len() - 1));
    }
}

#[test]
fn wheel_keeps_custom_labels_order_and_duplicate_sectors() {
    let text = "Перерыв\r\n\r\nШоколад | 3\nШоколад   \n";
    let sectors = parse_wheel(text).unwrap();
    assert_eq!(
        sectors
            .iter()
            .map(|sector| sector.label.as_str())
            .collect::<Vec<_>>(),
        ["Перерыв", "Шоколад", "Шоколад"]
    );
    assert_eq!(sectors[1].multiplier, Some(3));
    assert_eq!(sectors[2].multiplier, None);
    assert!(parse_wheel("Только один").is_err());
    assert!(parse_wheel("Колесо\nПриз | 101").is_err());
    assert!(parse_wheel("Колесо\n | 2").is_err());
}

#[test]
fn previous_saved_session_keeps_history_and_can_settle_pending_round() {
    let legacy = r#"{
        "settings":{"starting_balance":750,"stakes":[10,25,50],"motion":false},
        "balance":0,
        "history":[{"game":"Wheel","stake":20,"payout":0,"result":"Пустой сектор"}],
        "pending":{"Slots":{"stake":20,"symbols":["Gem","Star","Moon"]}}
    }"#;
    let mut session: Session = serde_json::from_str(legacy).unwrap();
    session.finish();
    assert_eq!(session.history.len(), 2);
    assert_eq!(
        session.slots.rounds[0].symbols,
        [Symbol::Strawberry, Symbol::Grapes, Symbol::Lemon]
    );
    assert_eq!(session.settings.jackpot_chance, 5);
    assert!(session.begin(Pending::Blackjack {
        stake: 20,
        hand: Hand::deal(|size| size - 1)
    }));
}
