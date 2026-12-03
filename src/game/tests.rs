use super::*;

#[test]
fn jackpot_probability_excludes_unintended_sevens() {
    assert_eq!(
        spin_slots(100, None, 0.999_999, |_| panic!()),
        [Symbol::Seven; 3]
    );
    assert_eq!(spin_slots(5, None, 0.049, |_| panic!()), [Symbol::Seven; 3]);
    assert_ne!(spin_slots(5, None, 0.05, |_| 0), [Symbol::Seven; 3]);
    for index in 0..Symbol::COUNT.pow(3) - 1 {
        assert_ne!(spin_slots(0, None, 0.0, |_| index), [Symbol::Seven; 3]);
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

#[test]
fn european_roulette_has_one_zero_and_pays_declared_multipliers() {
    use roulette::{Bet, ORDER, RED};

    let mut pockets = ORDER;
    pockets.sort_unstable();
    assert_eq!(pockets, std::array::from_fn(|index| index as u8));
    assert_eq!(RED.len(), 18);

    for bet in [Bet::Red, Bet::Black, Bet::Even, Bet::Odd] {
        assert_eq!(bet.multiplier(0), 0);
        assert_eq!(
            ORDER
                .into_iter()
                .filter(|number| bet.multiplier(*number) == 2)
                .count(),
            18
        );
    }
    assert_eq!(Bet::Number(0).multiplier(0), 36);
    assert_eq!(Bet::Number(32).multiplier(32), 36);
    assert_eq!(Bet::Number(32).multiplier(31), 0);
}

#[test]
fn roulette_settles_the_submitted_bet_exactly_once() {
    use roulette::Bet;

    let mut session = Session::default();
    let round = Pending::Roulette {
        stake: 50,
        bet: Bet::Number(17),
        number: 17,
    };
    assert!(session.begin(round.clone()));
    assert!(!session.begin(round));
    let persisted = serde_json::to_string(&session).unwrap();
    let mut recovered: Session = serde_json::from_str(&persisted).unwrap();
    recovered.roulette.bet = Bet::Red;

    recovered.finish();
    recovered.finish();

    assert_eq!(recovered.roulette.result, Some(17));
    assert_eq!(recovered.history.len(), 1);
    assert_eq!(recovered.history[0].game, Game::Roulette);
    assert_eq!(recovered.history[0].payout, 1800);
}

#[test]
fn wallet_reserves_exact_stake_and_restores_one_payout_after_reload() {
    let mut session = Session::default();
    assert_eq!(session.wallet.funds, 2000);
    session.wallet.funds = 19;
    let round = Pending::Wheel {
        stake: 20,
        sector: 0,
    };
    assert!(!session.begin(round.clone()));
    assert_eq!(session.wallet.funds, 19);
    session.wallet.funds = 20;
    assert!(session.begin(round));
    assert_eq!(session.wallet.funds, 0);

    let data = serde_json::to_string(&session).unwrap();
    let mut recovered: Session = serde_json::from_str(&data).unwrap();
    recovered.finish();
    recovered.finish();
    assert_eq!(recovered.wallet.funds, 40);
    assert_eq!(recovered.history.len(), 1);
}

#[test]
fn cheat_codes_and_unlimited_rounds_preserve_the_finite_reserve() {
    let mut session = Session::default();
    session.wallet.apply(Cheat::parse(" cash1000 ").unwrap());
    session.wallet.apply(Cheat::parse("INFINITY").unwrap());
    assert!(session.wallet.unlimited);
    assert!(session.begin(Pending::Roulette {
        stake: 20,
        bet: Bet::Number(0),
        number: 0,
    }));
    session.finish();
    assert_eq!(session.wallet.funds, 4000);
    assert_eq!(session.history[0].payout, 720);
    let data = serde_json::to_string(&session).unwrap();
    let mut recovered: Session = serde_json::from_str(&data).unwrap();
    assert!(recovered.wallet.unlimited);
    recovered.wallet.apply(Cheat::parse("RESET1000").unwrap());
    assert!(!recovered.wallet.unlimited);
    assert_eq!(recovered.wallet.funds, 2000);
}

#[test]
fn custom_odds_pick_the_correct_pool_and_keep_jackpots_inside_total_wins() {
    let red = |number| Bet::Red.multiplier(number) > 0;
    assert!(red(choose_outcome(
        &roulette::ORDER,
        Some(100),
        || 0.999,
        |_| 0,
        red
    )));
    assert!(!red(choose_outcome(
        &roulette::ORDER,
        Some(0),
        || 0.0,
        |_| 0,
        red
    )));
    assert_eq!(
        choose_outcome(&[0_u8, 1], Some(100), || panic!(), |_| 1, |_| false),
        1
    );

    assert_eq!(spin_slots(10, Some(80), 0.099, |_| 0), [Symbol::Seven; 3]);
    assert_eq!(
        spin_slots(10, Some(80), 0.799, |_| 0),
        [Symbol::Strawberry; 3]
    );
    let [a, b, c] = spin_slots(10, Some(80), 0.80, |_| 0);
    assert!(!(a == b && b == c));
    let mut settings = Settings::default();
    settings.set_win_chance(Game::Slots, Some(1));
    assert_eq!(settings.slot_win_chance, Some(settings.jackpot_chance));
    settings.set_win_chance(Game::Blackjack, Some(100));
    assert_eq!(settings.win_chance(Game::Blackjack), None);
}

#[test]
fn legacy_pending_with_an_unpaid_win_keeps_the_new_balance() {
    let mut session: Session = serde_json::from_str(
        r#"{"pending":{"Roulette":{"stake":20,"bet":{"Number":0},"number":0}}}"#,
    )
    .unwrap();
    session.finish();
    assert_eq!(session.history[0].payout, 720);
    assert_eq!(session.wallet.funds, 2000);
}
