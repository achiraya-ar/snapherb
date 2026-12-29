//! Pure calendar-grid helpers shared by the date range picker.

use chrono::{Datelike, Days, NaiveDate};

pub const WEEKDAY_HEADERS: [&str; 7] = ["อา.", "จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส."];
pub const GRID_DAYS: usize = 42;

pub fn first_of_month(date: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(date)
}

pub fn shift_month(month: NaiveDate, delta: i32) -> NaiveDate {
    let mut year = month.year();
    let mut month_number = month.month() as i32 + delta;
    while month_number < 1 {
        month_number += 12;
        year -= 1;
    }
    while month_number > 12 {
        month_number -= 12;
        year += 1;
    }
    NaiveDate::from_ymd_opt(year, month_number as u32, 1).unwrap_or_else(|| first_of_month(month))
}

pub fn end_of_month(month: NaiveDate) -> NaiveDate {
    let next = shift_month(month, 1);
    next.checked_sub_days(Days::new(1)).unwrap_or(next)
}

/// Six full weeks (42 days) starting on the Sunday on or before the 1st.
pub fn month_grid(month: NaiveDate) -> Vec<NaiveDate> {
    let first = first_of_month(month);
    let offset = first.weekday().num_days_from_sunday() as u64;
    let start = first.checked_sub_days(Days::new(offset)).unwrap_or(first);
    (0..GRID_DAYS as u64)
        .filter_map(|days| start.checked_add_days(Days::new(days)))
        .collect()
}

pub fn normalize_range(a: NaiveDate, b: NaiveDate) -> (NaiveDate, NaiveDate) {
    if a <= b { (a, b) } else { (b, a) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("date")
    }

    #[test]
    fn shift_month_crosses_year_boundaries() {
        assert_eq!(shift_month(date(2026, 1, 1), -1), date(2025, 12, 1));
        assert_eq!(shift_month(date(2026, 12, 1), 1), date(2027, 1, 1));
        assert_eq!(shift_month(date(2026, 10, 15), 0), date(2026, 10, 1));
        assert_eq!(shift_month(date(2026, 10, 1), -13), date(2025, 9, 1));
    }

    #[test]
    fn end_of_month_handles_leap_years() {
        assert_eq!(end_of_month(date(2028, 2, 1)), date(2028, 2, 29));
        assert_eq!(end_of_month(date(2026, 2, 1)), date(2026, 2, 28));
        assert_eq!(end_of_month(date(2026, 12, 1)), date(2026, 12, 31));
    }

    #[test]
    fn month_grid_starts_on_sunday_and_contains_the_whole_month() {
        let grid = month_grid(date(2026, 10, 15));
        assert_eq!(grid.len(), GRID_DAYS);
        assert_eq!(grid[0].weekday().num_days_from_sunday(), 0);
        assert!(grid.contains(&date(2026, 10, 1)));
        assert!(grid.contains(&date(2026, 10, 31)));
        // 1 Oct 2026 is a Thursday, so the grid starts on 27 Sep 2026.
        assert_eq!(grid[0], date(2026, 9, 27));
        assert_eq!(grid[41], date(2026, 11, 7));
    }

    #[test]
    fn normalize_range_orders_endpoints() {
        let a = date(2026, 10, 31);
        let b = date(2026, 10, 1);
        assert_eq!(normalize_range(a, b), (b, a));
        assert_eq!(normalize_range(b, a), (b, a));
    }
}
