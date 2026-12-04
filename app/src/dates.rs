//! Dates in Sealwax's language (ADR-033): the weekday and month names and the order of a date's
//! parts come from the catalog, not from the C library's `LC_TIME`, so they follow the language
//! Sealwax shows and not the region. The clock is always 24-hour `HH:MM`.

use gtk4::glib;

/// `14:05`.
pub(crate) fn clock(date: &glib::DateTime) -> String {
    format!("{:02}:{:02}", date.hour(), date.minute())
}

/// `Mon`.
pub(crate) fn weekday_short(date: &glib::DateTime) -> String {
    tr!("date-weekday-short", weekday = date.day_of_week())
}

/// `Monday`.
pub(crate) fn weekday(date: &glib::DateTime) -> String {
    tr!("date-weekday", weekday = date.day_of_week())
}

/// `Sep`.
pub(crate) fn month_short(date: &glib::DateTime) -> String {
    tr!("date-month-short", month = date.month())
}

/// `September`.
pub(crate) fn month(date: &glib::DateTime) -> String {
    tr!("date-month", month = date.month())
}

/// `4 Sep`.
pub(crate) fn day_month(date: &glib::DateTime) -> String {
    tr!(
        "date-day-month",
        day = date.day_of_month(),
        month = month_short(date)
    )
}

/// `4 Sep 2025`.
pub(crate) fn day_month_year(date: &glib::DateTime) -> String {
    tr!(
        "date-day-month-year",
        day = date.day_of_month(),
        month = month_short(date),
        year = date.year()
    )
}

/// `4 September 2025`.
pub(crate) fn long_date(date: &glib::DateTime) -> String {
    tr!(
        "date-long",
        day = date.day_of_month(),
        month = month(date),
        year = date.year()
    )
}

/// `04.09.2025`.
pub(crate) fn numeric(date: &glib::DateTime) -> String {
    tr!(
        "date-numeric",
        day = format!("{:02}", date.day_of_month()),
        month = format!("{:02}", date.month()),
        year = date.year()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_in_the_catalogs_words() {
        // Sunday 4 October 2026, 09:05 UTC.
        let date = glib::DateTime::from_unix_utc(1_791_104_700).expect("a date");
        assert_eq!(clock(&date), "09:05");
        assert_eq!(weekday_short(&date), "Sun");
        assert_eq!(weekday(&date), "Sunday");
        assert_eq!(month_short(&date), "Oct");
        assert_eq!(month(&date), "October");
        assert_eq!(day_month(&date), "4 Oct");
        assert_eq!(day_month_year(&date), "4 Oct 2026");
        assert_eq!(long_date(&date), "4 October 2026");
        assert_eq!(numeric(&date), "04.10.2026");
        let names: Vec<String> = (1..=12)
            .map(|month| {
                let date = glib::DateTime::from_utc(2026, month, 1, 12, 0, 0.0).expect("a date");
                month_short(&date)
            })
            .collect();
        assert_eq!(
            names.join(" "),
            "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec"
        );
        let days: Vec<String> = (5..=11)
            .map(|day| {
                // 5 to 11 January 2026 run Monday to Sunday.
                let date = glib::DateTime::from_utc(2026, 1, day, 12, 0, 0.0).expect("a date");
                weekday_short(&date)
            })
            .collect();
        assert_eq!(days.join(" "), "Mon Tue Wed Thu Fri Sat Sun");
    }
}
