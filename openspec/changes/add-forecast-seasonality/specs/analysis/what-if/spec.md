# Spec Delta

## ADDED Requirements

### Requirement: Forecast Sheet projects future values with confidence bands
Forecast Sheet SHALL fit a linear trend to a numeric values range against an optional timeline
range (defaulting to a plain 1..n sequence), write the historical points alongside the fit, and
project the requested number of future periods with lower and upper bounds at the requested
confidence level.

#### Scenario: A perfectly linear series forecasts on the line
- **WHEN** Forecast Sheet runs on a values range that is exactly linear in its timeline
- **THEN** every forecast point lands on the line and its confidence band has zero width

#### Scenario: Too few numeric values is refused
- **WHEN** Forecast Sheet runs on a values range with fewer than two numeric values
- **THEN** it fails naming the minimum, rather than producing a degenerate forecast

### Requirement: An optional additive seasonal component layers on the trend
Forecast Sheet SHALL accept an optional seasonal cycle length. When given, it SHALL estimate one
additive adjustment per phase of the cycle from the per-phase mean of the trend's residuals,
centred so the adjustments never shift the trend itself, and SHALL apply that adjustment to both
the in-sample fit and every forecast point at its own phase.

#### Scenario: A seasonal cycle too short for the data is refused
- **WHEN** Forecast Sheet runs with a seasonal cycle length but fewer than two complete cycles of
  values
- **THEN** it fails naming how many values that cycle length needs

#### Scenario: A real seasonal pattern narrows the confidence band
- **WHEN** Forecast Sheet runs twice on the same data that has a real repeating pattern, once
  without a seasonal cycle length and once with the matching one
- **THEN** the seasonal run's confidence band is narrower, because the seasonal adjustment is the
  least-squares-optimal correction for its phase and can only reduce unexplained variance

#### Scenario: No seasonal cycle length behaves exactly as before
- **WHEN** Forecast Sheet runs with no seasonal cycle length
- **THEN** its result is identical to a Forecast Sheet that has never been given one
