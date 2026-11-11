//! The server health every engine reports in the same shape.

/// How bad one figure is; the order is the severity, so the worst level is the greatest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Nothing to worry about.
    Ok,
    /// The figure could not be read.
    Unknown,
    /// Needs attention soon.
    Warn,
    /// Needs attention now.
    Bad,
}

/// One figure of a server's health.
#[derive(Clone, Debug, PartialEq)]
pub struct HealthItem {
    /// What the figure measures.
    pub label: String,
    /// The figure, formatted for the user.
    pub value: String,
    /// How the figure is judged.
    pub level: Level,
}

/// The health of one server: every figure and the one that goes in the pill.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Health {
    /// Every figure, in display order.
    pub items: Vec<HealthItem>,
    /// The one short figure the pill shows, such as "disk 72 % free".
    pub headline: String,
}

impl Health {
    /// The most severe level of any item; Unknown when there are no items.
    pub fn worst(&self) -> Level {
        self.items
            .iter()
            .map(|item| item.level)
            .max()
            .unwrap_or(Level::Unknown)
    }
}

const UNITS: [&str; 7] = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];

/// A size in binary units with one decimal and a comma, such as "1,5 GB".
pub fn bytes(n: u64) -> String {
    let n = u128::from(n);
    let mut unit = 0;
    let mut divisor: u128 = 1;
    while unit < UNITS.len() - 1 && n >= divisor * 1024 {
        divisor *= 1024;
        unit += 1;
    }
    if unit == 0 {
        return format!("{n} B");
    }
    let mut tenths = (n * 10 + divisor / 2) / divisor;
    if tenths >= 10240 && unit < UNITS.len() - 1 {
        divisor *= 1024;
        unit += 1;
        tenths = (n * 10 + divisor / 2) / divisor;
    }
    format!("{},{} {}", tenths / 10, tenths % 10, UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn health(levels: &[Level]) -> Health {
        Health {
            items: levels
                .iter()
                .map(|&level| HealthItem {
                    label: "x".to_owned(),
                    value: "y".to_owned(),
                    level,
                })
                .collect(),
            headline: String::new(),
        }
    }

    // A pill that showed the first or last item's level instead of the worst would hide a full
    // disk behind a healthy uptime.
    #[test]
    fn worst_is_bad_over_warn_over_unknown_over_ok() {
        use Level::*;
        assert_eq!(health(&[Ok, Bad, Warn]).worst(), Bad);
        assert_eq!(health(&[Ok, Unknown, Warn]).worst(), Warn);
        assert_eq!(health(&[Ok, Unknown]).worst(), Unknown);
        assert_eq!(health(&[Ok, Ok]).worst(), Ok);
        assert_eq!(health(&[]).worst(), Unknown);
    }

    // The decimal comma and the unit step are what the user reads: 1023 B must not become
    // "1,0 KB", 1024 must, and a value that rounds up to 1024 must move to the next unit.
    #[test]
    fn bytes_uses_binary_units_with_a_decimal_comma() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1024), "1,0 KB");
        assert_eq!(bytes(1536 * 1024 * 1024), "1,5 GB");
        assert_eq!(bytes(1024 * 1024 - 1), "1,0 MB");
    }
}
