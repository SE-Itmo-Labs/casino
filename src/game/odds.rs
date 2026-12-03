pub fn choose_outcome<T: Copy>(
    outcomes: &[T],
    chance: Option<u8>,
    roll: impl FnOnce() -> f64,
    choose: impl FnOnce(usize) -> usize,
    is_win: impl Fn(T) -> bool,
) -> T {
    if let Some(chance) = chance {
        let (wins, other): (Vec<_>, Vec<_>) = outcomes
            .iter()
            .copied()
            .partition(|&outcome| is_win(outcome));
        if !wins.is_empty() && !other.is_empty() {
            let pool = if roll() * 100.0 < f64::from(chance) {
                &wins
            } else {
                &other
            };
            return pool[choose(pool.len())];
        }
    }
    outcomes[choose(outcomes.len())]
}
