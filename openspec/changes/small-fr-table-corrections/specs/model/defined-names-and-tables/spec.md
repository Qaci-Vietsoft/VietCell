# Spec Delta

## ADDED Requirements

### Requirement: A name bound to a LAMBDA is callable with function syntax
A defined name whose definition is a LAMBDA SHALL be usable as a function call — the name
followed by parentheses holding its arguments — instead of requiring the LAMBDA to be rewritten
inline at every call site. Argument count and type checking SHALL follow the same rules as
calling the LAMBDA directly.

#### Scenario: Named LAMBDA is called like a function
- **WHEN** a formula calls a defined name bound to a two-argument LAMBDA, passing two arguments
- **THEN** the call evaluates exactly as if the LAMBDA had been written inline with those
  arguments

#### Scenario: Wrong argument count is reported as a formula error, not a crash
- **WHEN** a formula calls a named LAMBDA with the wrong number of arguments
- **THEN** the cell holds a formula error value rather than panicking or silently producing a
  wrong number

#### Scenario: A name not bound to a LAMBDA cannot be called
- **WHEN** a formula calls a defined name whose definition is a plain reference, using
  function-call syntax
- **THEN** the cell holds the unknown-name error, the same error a call to an undefined function
  name produces
