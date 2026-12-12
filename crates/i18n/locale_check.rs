// The list of required conventions, and a check for them that needs nothing to run.
//
// Included by both `build.rs` and `src/locale.rs`, so the build script and the loader cannot
// drift: there is one list, and adding a convention to it makes both the build and the loader
// require it. A build script cannot use the crate it builds, and duplicating the list would
// mean a convention could be required at build time and optional at run time, or the reverse.
//
// Deliberately free of dependencies. A build script that needed a TOML parser would make the
// whole crate wait on one to compile, for a check that is only looking for keys.

/// Every convention a locale definition must carry, spelled as the file spells it.
pub const REQUIRED: [&str; 22] = [
    "default_paper",
    "decimal_separator",
    "grouping_separator",
    "group_sizes",
    "list_separator",
    "currency_symbol",
    "currency_position",
    "currency_spacing",
    "currency_code",
    "currency_decimals",
    "date_order",
    "short_date",
    "long_date",
    "short_time",
    "long_time",
    "clock",
    "first_weekday",
    "months",
    "months_short",
    "weekdays",
    "weekdays_short",
    "meridiem",
];

/// The conventions this text does not define, in the order they are required.
pub fn missing_conventions(text: &str) -> Vec<&'static str> {
    REQUIRED
        .into_iter()
        .filter(|key| !defines(text, key))
        .collect()
}

/// Whether the text assigns this key at the start of a line.
///
/// Matching the key followed by `=` rather than the key alone is what keeps `months` from
/// counting `months_short` as itself, and what keeps a commented-out line from counting at all.
fn defines(text: &str, key: &str) -> bool {
    text.lines().any(|line| {
        line.trim_start()
            .strip_prefix(key)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    })
}
