pub const WHEEL_MIN_SECTORS: usize = 2;
pub const WHEEL_MAX_SECTORS: usize = 24;
pub(super) const DEFAULT_WHEEL: &str = "Двойная выплата | 2\nБез приза | 0\nБез приза | 0\nБез приза | 0\nБез приза | 0\nВозврат ставки | 1\nГлавный приз | 4\nБез приза | 0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sector {
    pub label: String,
    pub multiplier: Option<u64>,
}

pub fn parse_wheel(text: &str) -> Result<Vec<Sector>, String> {
    let mut sectors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (label, multiplier) = match line.split_once('|') {
            Some((label, value)) => {
                let multiplier = value
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(|value| *value <= 100);
                let Some(multiplier) = multiplier else {
                    return Err(format!(
                        "Строка {}: укажите множитель от 0 до 100.",
                        index + 1
                    ));
                };
                (label.trim(), Some(multiplier))
            }
            None => (line, None),
        };
        if label.is_empty() || label.chars().count() > 80 {
            return Err(format!(
                "Строка {}: название должно содержать от 1 до 80 символов.",
                index + 1
            ));
        }
        sectors.push(Sector {
            label: label.into(),
            multiplier,
        });
        if sectors.len() > WHEEL_MAX_SECTORS {
            break;
        }
    }
    if !(WHEEL_MIN_SECTORS..=WHEEL_MAX_SECTORS).contains(&sectors.len()) {
        return Err(format!(
            "Укажите от {WHEEL_MIN_SECTORS} до {WHEEL_MAX_SECTORS} непустых строк."
        ));
    }
    Ok(sectors)
}

impl Sector {
    pub fn is_win(&self) -> bool {
        self.multiplier.is_none_or(|value| value > 1)
    }
}
