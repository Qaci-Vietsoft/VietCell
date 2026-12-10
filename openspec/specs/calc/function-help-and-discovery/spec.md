# calc/function-help-and-discovery Specification

## Purpose

Helps a user find the function they need and understand its arguments, in Vietnamese or English,
without leaving the application — including finding an English-named function by searching for
what it does in Vietnamese.

## Requirements

### Requirement: Every function carries a translated description and argument help

Each function SHALL have a one-sentence description and a short help text per argument, both
translatable with English as the key. A function registered without them SHALL fail a repository
check.

#### Scenario: Help is complete for every function

- **WHEN** the catalogue is checked
- **THEN** every function has a description and help for each declared argument, or the check
  fails naming the gap

#### Scenario: Vietnamese help is shown

- **WHEN** a function's help is requested with the interface language set to Vietnamese
- **THEN** the description and argument help are Vietnamese, falling back to English only where a
  translation is missing

#### Scenario: Argument help matches the declaration

- **WHEN** a function's declared arguments and its help entries are compared
- **THEN** they correspond one to one, which a test asserts

### Requirement: Search finds a function by name and by description in either language

Function search SHALL match against the interchange name and against the description in the
active language and in English, so a Vietnamese user can find a function by describing what it
does. Matching SHALL be case-insensitive and diacritic-insensitive for search.

#### Scenario: Vietnamese description finds an English-named function

- **WHEN** a user searches a Vietnamese word from a function's Vietnamese description
- **THEN** that function is in the results

#### Scenario: Search ignores diacritics

- **WHEN** a user types the Vietnamese search term without its diacritics
- **THEN** the matching functions are still found, because search is diacritic-insensitive by
  this requirement

#### Scenario: Partial name matches

- **WHEN** a user types the first few letters of a function name
- **THEN** functions whose names begin with those letters are listed first

### Requirement: Functions are browsable by category with a stable order

The catalogue SHALL be listable by category, and the order within a category SHALL be stable
across runs and locales so a user's muscle memory holds. Category names SHALL be translated.

#### Scenario: Category listing is stable

- **WHEN** a category is listed twice, once under each interface language
- **THEN** the functions appear in the same order both times

#### Scenario: Category names are translated

- **WHEN** the category list is shown in Vietnamese
- **THEN** each category name is Vietnamese while the functions inside keep their interchange
  names

### Requirement: A recently-used list is kept per user

VietCell SHALL remember the functions a user has used recently, in most-recent-first order,
bounded by a documented count, stored in the user's preferences rather than in the workbook.

#### Scenario: Using a function promotes it

- **WHEN** a user enters a formula using a function
- **THEN** that function is first in the recently-used list

#### Scenario: The list is bounded

- **WHEN** more functions are used than the documented count
- **THEN** the least recently used falls off the list

#### Scenario: The list is not stored in the workbook

- **WHEN** a workbook is saved and inspected
- **THEN** it contains no recently-used list, and opening it on another machine shows that
  machine's own list

### Requirement: Help and discovery are available headless

Listing categories, listing a category's functions, describing one function with its arguments,
and searching SHALL each be available through the command line and the agent interface, with the
same content the interface shows.

#### Scenario: Describing a function from the command line

- **WHEN** a user asks the command line to describe a function
- **THEN** its name, category, arguments with help, and description are printed in the interface
  language

#### Scenario: Agent search returns the same results

- **WHEN** the agent interface searches for a term
- **THEN** it receives the same ordered results the interface would show

### Requirement: Help text is data and does not act

Function descriptions and argument help SHALL be treated as display text. Rendering them SHALL
NOT execute a command, follow a link, or fetch a resource, including when they are read through
the agent interface.

#### Scenario: Help text is inert

- **WHEN** help text containing instruction-like phrasing is displayed or returned to an agent
- **THEN** nothing happens beyond the text being shown

#### Scenario: Translation catalogues cannot inject behaviour

- **WHEN** a translated help string contains markup or a command-like sequence
- **THEN** it is displayed as text and no behaviour changes
