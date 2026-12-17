//! That the headless path and the interface produce the same document.
//!
//! This is the check behind "every feature works without the interface". If the two drifted, one
//! of them would be doing something the command layer does not describe.
#[cfg(test)]
mod parity;

#[cfg(test)]
mod registry;

#[cfg(test)]
mod goto_automation;
