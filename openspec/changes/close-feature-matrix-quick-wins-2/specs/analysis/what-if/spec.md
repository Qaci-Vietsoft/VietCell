# Spec Delta

## ADDED Requirements

### Requirement: Forecast Sheet projects a trend from historical values

Forecast Sheet SHALL take a series of historical numeric values, an optional timeline, a number
of future periods, a confidence level and an optional seasonal cycle length, and SHALL produce a
linear-trend projection for the requested periods. When a seasonal cycle length of 2 or more is
given, the projection SHALL add a seasonal component estimated from the detrended history. The
result SHALL include, for each projected period, a confidence interval around the point forecast.

#### Scenario: A trend with no seasonality projects forward

- **WHEN** Forecast Sheet runs on at least 2 historical values with no seasonal cycle length
- **THEN** each future period gets a point forecast from the linear trend and a confidence
  interval at the requested confidence level

#### Scenario: A seasonal cycle shapes the projection

- **WHEN** a seasonal cycle length of 2 or more is given, and history holds at least two full
  cycles
- **THEN** the projection's point forecasts follow the detrended seasonal pattern in addition to
  the linear trend

#### Scenario: Too little history for the requested season is refused

- **WHEN** a seasonal cycle length of 2 or more is given but history holds fewer than two full
  cycles
- **THEN** the command fails, naming the cycle length, how many values it needs, and how many the
  selected range holds

#### Scenario: Out-of-range inputs are refused

- **WHEN** the number of periods is outside 1 to 1000, the confidence level is outside the open
  interval (0, 1), or the seasonal cycle length is outside 0 to 366
- **THEN** the command fails naming which input is out of range, and nothing is written
