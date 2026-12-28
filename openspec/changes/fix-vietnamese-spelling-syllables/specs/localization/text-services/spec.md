## ADDED Requirements

### Requirement: Vietnamese spelling checks syllable structure

Spelling checks in Vietnamese, and in the default combined mode, SHALL accept every well-formed
Vietnamese syllable, capitalised or not, and SHALL report ill-formed syllables with suggestions that
are themselves well-formed. A well-formed syllable has a valid initial, a valid rhyme, at most one
tone, a stop-final rhyme only with the acute or dot-below tone, and follows the c/k, g/gh and ng/ngh
rules. User-dictionary words SHALL be accepted and English words checked as before.

#### Scenario: Correct Vietnamese words and names are not reported

- **WHEN** A1 holds "Nguyễn Thị Minh Khai", A2 holds "Hôm nay trời đẹp" and A3 holds "Trường Đại học
  Bách khoa Hà Nội tuyển sinh năm 2027", and the spelling check runs
- **THEN** no issue is reported

#### Scenario: Ill-formed syllables are reported with well-formed suggestions

- **WHEN** A1 holds "trơif nguyênx kao ngé hớc" and the spelling check runs in Vietnamese
- **THEN** each of the five words is reported with its cell, and every suggestion offered is a
  well-formed Vietnamese syllable

#### Scenario: A stop-final syllable with a wrong tone is reported

- **WHEN** A1 holds "học" and A2 holds "hòc" and the spelling check runs in Vietnamese
- **THEN** only "hòc" in A2 is reported
