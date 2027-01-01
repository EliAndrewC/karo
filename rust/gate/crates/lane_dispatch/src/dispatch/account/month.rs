// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
// The keys' month. It turns at 12:01 AM America/New_York on the 1st, when the month's credits are back (the GM, 2027-01-01), and the one
// month is used wherever a key's month is asked: a spent mark, the dollars counted, `KARO_SPENT_BEFORE_<ACCOUNT>` and `make tiers`.
//
// The zone's rule (summer time from the second Sunday of March to 2 AM on the first Sunday of November) settles each turn by the month
// alone: the 1st of April to November begins in summer time, UTC-4, and the 1st of any other month in winter time, UTC-5.

// The UTC moment at which the keys' month `month` (`YYYY-MM`) begins.
#[must_use]
pub fn turn(month: &str) -> String {
    let summer = ("04"..="11").contains(&month.get(5..).unwrap_or_default());
    format!("{month}-01T0{}:01:00Z", if summer { 4 } else { 5 })
}

// The keys' month, `YYYY-MM`, that the UTC time `utc` falls in; its own first words where they name no month.
#[must_use]
pub fn of(utc: &str) -> String {
    let month = utc.get(..7).unwrap_or(utc);
    if utc >= turn(month).as_str() {
        return month.to_owned();
    }
    let parts = month.split_once('-');
    let parts = parts.and_then(|(y, m)| Some((y.parse::<u32>().ok()?, m.parse::<u32>().ok()?)));
    match parts {
        Some((y, 1)) => format!("{:04}-12", y.saturating_sub(1)),
        Some((y, m)) => format!("{y:04}-{:02}", m.saturating_sub(1)),
        None => month.to_owned(),
    }
}

#[cfg(test)]
mod tests;
