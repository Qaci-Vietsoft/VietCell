//! Interface tests, all of which run with no display.
//!
//! The harness lays out and draws into a buffer, so these pass on a machine with no X server, no
//! Wayland compositor and no window manager. `support::no_display` proves that rather than
//! assuming it.
#[cfg(test)]
mod support;

#[cfg(test)]
mod accessibility;

#[cfg(test)]
mod commands;

#[cfg(test)]
mod editing;

#[cfg(test)]
mod history;

#[cfg(test)]
mod status;

#[cfg(test)]
mod reachability;

#[cfg(test)]
mod documented;

#[cfg(test)]
mod viewport;

#[cfg(test)]
mod drawn;

#[cfg(test)]
mod headless;

#[cfg(test)]
mod ribbon;

#[cfg(test)]
mod files;

#[cfg(test)]
mod home;

#[cfg(test)]
mod insert;

#[cfg(test)]
mod clipboard;

#[cfg(test)]
mod recovery;

#[cfg(test)]
mod editing_tools;

#[cfg(test)]
mod axis_format;

#[cfg(test)]
mod view;

#[cfg(test)]
mod data;

#[cfg(test)]
mod review;

#[cfg(test)]
mod formulas_audit;

#[cfg(test)]
mod objects;

#[cfg(test)]
mod pagelayout;

#[cfg(test)]
mod macro_record;

#[cfg(test)]
mod bigfeatures;

#[cfg(test)]
mod table_design;

#[cfg(test)]
mod comments;

#[cfg(test)]
mod protection;

#[cfg(test)]
mod data_outline;

#[cfg(test)]
mod grid_selection;

#[cfg(test)]
mod keyboard_shortcuts;

#[cfg(test)]
mod table_filter_arrow;

#[cfg(test)]
mod grid_filter_values;

#[cfg(test)]
mod grid_context_menu;

#[cfg(test)]
mod goto;

#[cfg(test)]
mod everyday_shortcuts;

#[cfg(test)]
mod autofit;

#[cfg(test)]
mod status_aggregates;

#[cfg(test)]
mod paste_special;

#[cfg(test)]
mod prefill_selection_scenarios;

#[cfg(test)]
mod prefill_selection_qa;

#[cfg(test)]
mod fix_checkbox_on_number_cell_display_scenarios;
