//! How an error travels through a calculation.
//!
//! The rule is that an error propagates through **any** operation that reads it, unless that
//! operation is documented to inspect errors. Two things follow for the shape of this module.
//!
//! First, propagation is the default and must be one call, so an operation does not reach the
//! point of forgetting it. [`propagate`] is that call.
//!
//! Second, "documented to inspect errors" has to be something in the code rather than a comment,
//! or it is not auditable. [`ErrorPolicy`] makes it an argument at every call site: a reviewer
//! can find every inspecting operation by looking for [`ErrorPolicy::Inspect`], and a test can
//! count them.
//!
//! When several operands are errors, the result is the first one **in the order the slice is
//! given**. Evaluation order is the caller's to establish — it knows which subexpression it
//! evaluated first — and this module's contract is simply that it does not reorder. That is what
//! makes the result deterministic instead of depending on how a set happened to iterate.

use super::{CellError, Value};

/// Whether an operation lets errors through or reads them.
///
/// Stated at the call site rather than inferred, so the set of operations that read errors is a
/// list a person can produce rather than a property hidden in each implementation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ErrorPolicy {
    /// An error operand becomes the result, and the operation does not run. The default, and
    /// what almost every operation wants.
    #[default]
    Propagate,
    /// The operation reads error operands itself: a test for errors, a replacement for them, a
    /// report of which one. It must then handle every member of the set, including ones it did
    /// not expect.
    Inspect,
}

/// The first error among `operands`, in the order given.
///
/// `None` when none of them is an error.
pub fn first_error(operands: &[Value]) -> Option<CellError> {
    operands.iter().find_map(Value::as_error)
}

/// What an operation's error policy says to do with its operands.
///
/// `Some(error)` means stop and return that error. `None` means compute. An inspecting operation
/// always gets `None`: it has declared that reading errors is its job.
pub fn blocking_error(policy: ErrorPolicy, operands: &[Value]) -> Option<CellError> {
    match policy {
        ErrorPolicy::Propagate => first_error(operands),
        ErrorPolicy::Inspect => None,
    }
}

/// Run `compute` unless an operand is an error, in which case that error is the result.
///
/// The call to reach for. An operation that genuinely inspects errors does not use this; it
/// takes [`ErrorPolicy::Inspect`] and reads its operands directly.
pub fn propagate<F>(operands: &[Value], compute: F) -> Value
where
    F: FnOnce(&[Value]) -> Value,
{
    match first_error(operands) {
        Some(error) => Value::Error(error),
        None => compute(operands),
    }
}

/// Run `compute` under a stated policy.
///
/// Useful where the policy is data — a function table, say — rather than known at the call site.
pub fn with_policy<F>(policy: ErrorPolicy, operands: &[Value], compute: F) -> Value
where
    F: FnOnce(&[Value]) -> Value,
{
    match blocking_error(policy, operands) {
        Some(error) => Value::Error(error),
        None => compute(operands),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An operation that would be wrong to run on an error: it reads both operands as numbers.
    fn add(operands: &[Value]) -> Value {
        let sum: f64 = operands.iter().filter_map(Value::as_number).sum();
        Value::number(sum)
    }

    /// An operation documented to inspect errors: it reports whether its operand is one.
    fn is_error(operands: &[Value]) -> Value {
        Value::Logical(operands.iter().any(Value::is_error))
    }

    #[test]
    fn arithmetic_on_a_broken_reference_yields_that_error() {
        let operands = [Value::Error(CellError::BrokenReference), Value::number(1.0)];
        assert_eq!(
            propagate(&operands, add),
            Value::Error(CellError::BrokenReference),
            "adding 1 to a broken reference is a broken reference, not 1",
        );
    }

    #[test]
    fn the_operation_does_not_run_at_all_when_an_operand_is_an_error() {
        let operands = [
            Value::number(2.0),
            Value::Error(CellError::DivisionByZero),
            Value::number(3.0),
        ];
        // `add` would have summed the two numbers to 5 and lost the error entirely.
        assert_eq!(
            propagate(&operands, add),
            Value::Error(CellError::DivisionByZero),
        );
    }

    #[test]
    fn the_first_error_in_the_given_order_wins() {
        let operands = [
            Value::Error(CellError::WrongType),
            Value::Error(CellError::DivisionByZero),
        ];
        assert_eq!(
            propagate(&operands, add),
            Value::Error(CellError::WrongType),
            "the first argument's error is the result",
        );

        let reversed = [
            Value::Error(CellError::DivisionByZero),
            Value::Error(CellError::WrongType),
        ];
        assert_eq!(
            propagate(&reversed, add),
            Value::Error(CellError::DivisionByZero),
            "reversing the operands reverses the answer, which is what makes order the rule",
        );
    }

    #[test]
    fn order_is_the_slices_order_and_nothing_else() {
        // Every member, each paired with every other, both ways round. If anything here sorted
        // or hashed the operands instead of reading them in order, some pair would disagree.
        for first in CellError::ALL {
            for second in CellError::ALL {
                let operands = [Value::Error(first), Value::Error(second)];
                assert_eq!(
                    first_error(&operands),
                    Some(first),
                    "{first:?} came first, so {first:?} is the result",
                );
            }
        }
    }

    #[test]
    fn an_error_inspecting_operation_does_not_propagate() {
        let operands = [Value::Error(CellError::NotAvailable)];
        assert_eq!(
            with_policy(ErrorPolicy::Inspect, &operands, is_error),
            Value::Logical(true),
            "an operation documented to test for errors returns its own result",
        );
        assert_eq!(
            blocking_error(ErrorPolicy::Inspect, &operands),
            None,
            "nothing blocks an inspecting operation, whatever its operands are",
        );
    }

    #[test]
    fn an_inspecting_operation_is_unblocked_by_every_member() {
        for member in CellError::ALL {
            let operands = [Value::Error(member)];
            assert_eq!(
                blocking_error(ErrorPolicy::Inspect, &operands),
                None,
                "{member:?} must not block an operation that reads errors",
            );
        }
    }

    #[test]
    fn propagating_is_the_default_policy() {
        let operands = [Value::Error(CellError::UnknownName)];
        assert_eq!(
            ErrorPolicy::default(),
            ErrorPolicy::Propagate,
            "forgetting to state a policy must give the safe one",
        );
        assert_eq!(
            with_policy(ErrorPolicy::default(), &operands, is_error),
            Value::Error(CellError::UnknownName),
            "under the default even an error-reading function does not see the error",
        );
    }

    #[test]
    fn operands_with_no_error_are_computed() {
        let operands = [Value::number(2.0), Value::number(3.0)];
        assert_eq!(first_error(&operands), None);
        assert_eq!(propagate(&operands, add), Value::number(5.0));
        assert_eq!(
            with_policy(ErrorPolicy::Inspect, &operands, is_error),
            Value::Logical(false),
            "an inspecting operation on clean operands reports no error",
        );
    }

    #[test]
    fn no_operands_at_all_is_not_an_error() {
        assert_eq!(first_error(&[]), None);
        assert_eq!(propagate(&[], add), Value::number(0.0));
    }

    #[test]
    fn a_value_that_merely_looks_like_an_error_does_not_propagate() {
        let operands = [Value::text("#REF!"), Value::number(1.0)];
        assert_eq!(
            first_error(&operands),
            None,
            "text spelling an error's interchange text is still text",
        );
        assert_eq!(propagate(&operands, add), Value::number(1.0));
    }

    #[test]
    fn blank_and_logical_operands_do_not_block() {
        let operands = [Value::Blank, Value::Logical(true), Value::number(4.0)];
        assert_eq!(first_error(&operands), None);
        assert_eq!(
            propagate(&operands, add),
            Value::number(4.0),
            "only errors block; what the other kinds coerce to is a separate question",
        );
    }

    #[test]
    fn every_member_propagates() {
        // The rule has no exempt members: there is no error that quietly passes through.
        for member in CellError::ALL {
            let operands = [Value::number(1.0), Value::Error(member)];
            assert_eq!(
                propagate(&operands, add),
                Value::Error(member),
                "{member:?} must propagate like any other",
            );
        }
    }
}
