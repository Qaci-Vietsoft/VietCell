//! Sorting a column of names by the given name, in Vietnamese order.
//!
//! This is what splitting a name is mostly *for*. A Vietnamese list of people is ordered by the
//! given name, not the family name: a class list, a payroll and a phone book all read down the
//! last token. Doing that needs two things to be right at once -- the split has to find the
//! given name, and the comparison has to be Vietnamese rather than by code point.
//!
//! The test data below is chosen so that the second of those actually matters. `Ánh`, `Ước` and
//! `Vân` sort one way in Vietnamese and a different way by code point, so a comparison that
//! quietly fell back to byte order would fail here rather than pass by luck.

use vietcell_core::ord::{Collation, VietnameseCollation};
use vietcell_functions::vn::name;

fn sorted_by_given_name(names: &[&str]) -> Vec<String> {
    let collation = VietnameseCollation;
    let mut rows: Vec<(String, String)> = names
        .iter()
        .map(|full| (name::split::split(full).given, (*full).to_string()))
        .collect();
    rows.sort_by(|(left, _), (right, _)| collation.text_order(left, right));
    rows.into_iter().map(|(_, full)| full).collect()
}

/// The requirement's scenario: a column of names, split and sorted by the given-name part,
/// follows vi-VN collation.
#[test]
fn a_column_of_names_sorts_by_its_given_names_in_vietnamese_order() {
    let names = [
        "Nguyễn Thị Vân",
        "Trần Văn Ánh",
        "Lê Hoàng Ước",
        "Phạm Minh Bình",
    ];
    assert_eq!(
        sorted_by_given_name(&names),
        [
            "Trần Văn Ánh",
            "Phạm Minh Bình",
            "Lê Hoàng Ước",
            "Nguyễn Thị Vân",
        ],
    );
}

/// The ordering above is not the one byte order gives, which is why the test is worth having:
/// if it were, the test would pass with the collation removed.
#[test]
fn the_vietnamese_order_differs_from_code_point_order_on_this_data() {
    let given = ["Vân", "Ánh", "Ước", "Bình"];

    let collation = VietnameseCollation;
    let mut vietnamese: Vec<&str> = given.to_vec();
    vietnamese.sort_by(|a, b| collation.text_order(a, b));

    let mut by_code_point: Vec<&str> = given.to_vec();
    by_code_point.sort();

    assert_ne!(
        vietnamese, by_code_point,
        "this data does not tell the two orders apart, so it cannot test the collation",
    );
    assert_eq!(vietnamese, ["Ánh", "Bình", "Ước", "Vân"]);
}

/// Sorting by the given name must not become sorting by the family name when the name is short
/// or long: the key is the last token either way.
#[test]
fn the_sort_key_is_the_given_name_whatever_the_name_is_shaped_like() {
    let names = [
        "Vũ An",                    // two tokens
        "Nguyễn Thị Thu Hồng Bình", // five
        "Ánh",                      // one
    ];
    assert_eq!(
        sorted_by_given_name(&names),
        ["Vũ An", "Ánh", "Nguyễn Thị Thu Hồng Bình"],
        "An before Ánh before Bình, by the last token of each",
    );
}

/// The collation knows what it can handle. A name of Vietnamese letters is its business; this
/// says so explicitly, so a future change that narrows the collation's reach is noticed here.
#[test]
fn the_collation_handles_the_given_names_in_this_column() {
    for given in ["Ánh", "Bình", "Ước", "Vân", "An"] {
        assert!(
            VietnameseCollation::handles(given),
            "{given} is a name the Vietnamese collation should order",
        );
    }
}
