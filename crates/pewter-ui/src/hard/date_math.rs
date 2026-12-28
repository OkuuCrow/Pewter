// Calendar arithmetic: how long a month is and which day of the week it starts
// on. No drawing here, so it is easy to test.

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A month of a year. `month` runs from 1 to 12.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Month {
    pub year: u16,
    pub month: u8,
}

impl Month {
    pub fn days(self) -> u8 {
        let every = |years| self.year.is_multiple_of(years);
        let leap = every(4) && (!every(100) || every(400));
        match self.month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// The weekday of the first of the month, with Sunday as 0.
    pub fn first_weekday(self) -> u8 {
        // Sakamoto's method. The table shifts each month into place, and
        // January and February count as the end of the year before.
        const SHIFT: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut year = u32::from(self.year);
        if self.month < 3 {
            year = year.saturating_sub(1);
        }
        let index = usize::from(self.month.saturating_sub(1));
        let shift = SHIFT.get(index).copied().unwrap_or(0);
        ((year + year / 4 - year / 100 + year / 400 + shift + 1) % 7) as u8
    }

    pub fn previous(self) -> Month {
        match self.month {
            0 | 1 => Month {
                year: self.year.saturating_sub(1),
                month: 12,
            },
            month => Month {
                month: month - 1,
                ..self
            },
        }
    }

    pub fn next(self) -> Month {
        match self.month {
            12.. => Month {
                year: self.year.saturating_add(1),
                month: 1,
            },
            month => Month {
                month: month + 1,
                ..self
            },
        }
    }

    pub fn name(self) -> String {
        let index = usize::from(self.month.saturating_sub(1));
        let month = MONTHS.get(index).unwrap_or(&"");
        format!("{month} {}", self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(year: u16, month: u8) -> Month {
        Month { year, month }
    }

    #[test]
    fn leap_years_follow_the_hundred_year_rules() {
        assert_eq!(month(2024, 2).days(), 29);
        assert_eq!(month(2026, 2).days(), 28);
        assert_eq!(month(1900, 2).days(), 28);
        assert_eq!(month(2000, 2).days(), 29);
    }

    #[test]
    fn months_start_on_the_right_day() {
        // Tuesday, Sunday, and Saturday.
        assert_eq!(month(2026, 12).first_weekday(), 2);
        assert_eq!(month(2026, 2).first_weekday(), 0);
        assert_eq!(month(2000, 1).first_weekday(), 6);
    }

    #[test]
    fn stepping_goes_over_the_new_year() {
        assert_eq!(month(2026, 12).next(), month(2027, 1));
        assert_eq!(month(2027, 1).previous(), month(2026, 12));
    }
}
