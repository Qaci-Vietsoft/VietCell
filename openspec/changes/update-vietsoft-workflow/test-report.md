# B?o c?o ki?m th? ??c l?p ? PROVISIONAL

Change: `update-vietsoft-workflow`. Tr?ng th?i hi?n h?nh: **PROVISIONAL ? l??t commit cu?i c?28/29 scenario ??t, 1 timeout; PROC-QA-002 c?n m?; PROC-QA-001 ch? ng??i x?c nh?n ??ng; ch?a c? human G1; ch?a ph?i QA ???c nghi?m thu**.

Agent n?y ch? ??c AGENTS.md, proposal, quy tr?nh ki?m th?/m?u agent v? c?c ??u v?o t?i li?u c?ng khai ???c PIC cho ph?p. Kh?ng ??c design.md, tasks.md, tools/process/check.py, diff/l?ch s? tri?n khai. Kh?ng s?a code s?n ph?m/c?ng c?; kh?ng commit/push.

## B?n ?? ki?m v? l?nh

- L??t RED 1: commit `42a99c5e4910f7f7971280e66957a6d8344c7ad5`, OS `Windows-11-10.0.26300-SP0`, b?t ??u `2026-12-13T16:09:15.936122+00:00`, k?t th?c `2026-12-13T16:09:20.500949+00:00`.
  L?nh: `C:\Users\VUHUY\AppData\Local\Python\pythoncore-3.14-64\python.exe -X utf8 -m unittest discover -s tests/scenario/process -p test_*.py -v`; exit **1**.
  Tool t?n t?i: `False`. Metadata/hash ngu?n: [run.json](evidence/independent-process-red/run.json); log: [unittest.log](evidence/independent-process-red/unittest.log).
- L??t RED 2: commit `42a99c5e4910f7f7971280e66957a6d8344c7ad5`, OS `Windows-11-10.0.26300-SP0`, b?t ??u `2026-12-13T16:10:17.355815+00:00`, k?t th?c `2026-12-13T16:10:18.034577+00:00`.
  L?nh: `C:\Users\VUHUY\AppData\Local\Python\pythoncore-3.14-64\python.exe -X utf8 tests/scenario/process/test_process.py ProcessScenarioTests.test_28_consistent_sources_cannot_reduce_the_37_mvp_scope ProcessScenarioTests.test_29_missing_json_inputs_are_rejected -v`; exit **1**.
  Tool t?n t?i: `False`. Metadata/hash ngu?n: [run.json](evidence/independent-process-red-extra/run.json); log: [unittest.log](evidence/independent-process-red-extra/unittest.log).

Python: 3.14.5 (tags/v3.14.5:5607950, May 10 2026, 10:43:50) [MSC v.1944 64 bit (AMD64)]. C?c test/fixture ch?a n?m trong commit l?c ch?y RED; SHA-256 trong `run.json` r?ng bu?c n?i dung th?c t? ?? ch?y. Kh?ng g?i ??y l? b?n build ???c nghi?m thu.

L??t ??u: 27 test methods, 57 failures g?m subcase; l??t b? sung: 2 methods, 5 failures g?m subcase. C? 29 scenario ??u RED ??ng d? ki?n v? CLI ch?a t?n t?i. T?ng subprocess tr? 2 v? ch?a th? xu?t JSON; suite tr? 1. ??y l? b?ng ch?ng vi?t test tr??c c?ng c?, kh?ng ph?i k?t lu?n l?i s?n ph?m.

## Truy v?t scenario

| Ti?u ch? proposal | Scenario | Test | K?t qu? | B?ng ch?ng |
|---|---|---|---|---|
| 1/2 | C?u tr?c h?p l? c?n pending; release b? t? ch?i | `test_01_valid_structure_remains_pending_and_release_is_refused` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_01_valid_structure_remains_pending_and_release_is_refused_01.json) |
| 1 | Thi?u t?ng b?ng trong s?u b?ng theo d?i | `test_02_each_required_tracking_table_is_required` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_02_each_required_tracking_table_is_required_01.json) |
| 1/4 | Thi?u m? CEL | `test_03_csv_missing_cel_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_03_csv_missing_cel_is_rejected_01.json) |
| 1/4 | M? CEL tr?ng ho?c ngo?i snapshot | `test_04_csv_duplicate_or_unknown_cel_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_04_csv_duplicate_or_unknown_cel_is_rejected_01.json) |
| 1/4 | CSV l?ch ??t snapshot | `test_05_csv_phase_mismatch_with_snapshot_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_05_csv_phase_mismatch_with_snapshot_is_rejected_01.json) |
| 1 | CSV l?i th?i sau thay ??i status JSON | `test_06_csv_stale_status_against_current_wbs_json_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_06_csv_stale_status_against_current_wbs_json_is_rejected_01.json) |
| 1/4 | JSON hi?n h?nh l?ch ??t snapshot | `test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected_01.json) |
| 3 | B?n ??u v?o JSON h?ng | `test_08_invalid_json_is_rejected_without_traceback` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_08_invalid_json_is_rejected_without_traceback_01.json) |
| 3 | CSV quote h?ng ? t?ng b?ng | `test_09_malformed_csv_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_09_malformed_csv_is_rejected_01.json) |
| 3 | CSV thi?u header ho?c th?a c?t | `test_10_csv_missing_header_or_extra_column_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_10_csv_missing_header_or_extra_column_is_rejected_01.json) |
| 1/3 | KB sai SHA-256 | `test_11_kb_wrong_hash_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_11_kb_wrong_hash_is_rejected_01.json) |
| 3 | KB thi?u file | `test_12_kb_missing_file_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_12_kb_missing_file_is_rejected_01.json) |
| 3 | Manifest d?ng ???ng d?n tho?t repo/tuy?t ??i ngo?i repo | `test_13_manifest_path_escape_is_rejected_even_when_hash_matches` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_13_manifest_path_escape_is_rejected_even_when_hash_matches_01.json) |
| 3 | Ngu?n Downloads t?ng h?p kh?ng b? ghi/??i mtime | `test_14_checker_does_not_write_downloads_source` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_14_checker_does_not_write_downloads_source_01.json) |
| 2 | Gate accepted thi?u reviewer/th?i ?i?m/evidence | `test_15_accepted_gate_requires_reviewer_time_and_evidence` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_15_accepted_gate_requires_reviewer_time_and_evidence_01.json) |
| 2/3 | Gate accepted tr? file evidence kh?ng t?n t?i | `test_16_accepted_gate_missing_evidence_file_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_16_accepted_gate_missing_evidence_file_is_rejected_01.json) |
| 3 | Evidence tho?t repo/tuy?t ??i ngo?i repo | `test_17_evidence_path_escape_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_17_evidence_path_escape_is_rejected_01.json) |
| 2 | Evidence HTTP b? t? ch?i | `test_18_http_evidence_is_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_18_http_evidence_is_rejected_01.json) |
| 2 | H? s? accepted cho ph?p file n?i b? v? HTTPS | `test_19_accepted_records_allow_local_file_and_https_evidence` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_19_accepted_records_allow_local_file_and_https_evidence_01.json) |
| 2 | Tr?ng th?i gate ch?a bi?t v?n pending | `test_20_unknown_gate_status_remains_pending` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_20_unknown_gate_status_remains_pending_01.json) |
| 2 | T?ng DoD/G1/G2/G3/G4 pending ??u ch?n release | `test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending_01.json) |
| 2 | Thi?u gate b?t bu?c ch?n release | `test_22_missing_required_gate_blocks_release` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_22_missing_required_gate_blocks_release_01.json) |
| 2/5 | PM ch?a ch?t m?c ch?n release | `test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates_01.json) |
| 4 | 48 CEL v? ph?n b?37/8/3; tr?ng th?i kh?p JSON hi?n h?nh | `test_24_current_repository_preserves_48_cel_and_37_mvp_statuses` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_24_current_repository_preserves_48_cel_and_37_mvp_statuses_01.json) |
| 4 | Header ti?ng Vi?t v? tr??ng duy?t ch?a c? ?? tr?ng | `test_25_current_register_headers_and_unrecorded_approvals_are_preserved` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_25_current_register_headers_and_unrecorded_approvals_are_preserved_01.json) |
| 4 | Checklist xong kh?ng t? chuy?n th?nh accepted | `test_26_completed_checklist_cannot_be_promoted_without_acceptance` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_26_completed_checklist_cannot_be_promoted_without_acceptance_01.json) |
| 5 | G2/G3/G4 c? ng?y ri?ng; PM pending v? xung ??t l?ch ???c ghi | `test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red/scenarios/test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict_01.json) |
| 4/5 | Kh?ng gi?m37MVP b?ng s?a ??ng th?i c?c ngu?n | `test_28_consistent_sources_cannot_reduce_the_37_mvp_scope` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red-extra/scenarios/test_28_consistent_sources_cannot_reduce_the_37_mvp_scope_01.json) |
| 3 | Thi?u t?ng file JSON ??u v?o | `test_29_missing_json_inputs_are_rejected` | RED d? ki?n; ch?a ki?m ???c ch?c n?ng | [CLI log](evidence/independent-process-red-extra/scenarios/test_29_missing_json_inputs_are_rejected_01.json) |

M?i file scenario log ghi nguy?n l?nh, root fixture, m? tho?t, stdout v? stderr. Test c? subcase l?u th?m `_02.json`, `_03.json`... c?ng th? m?c. Fixture ch? sao ch?p m??i file d? li?u ???c li?t k? t??ng minh; kh?ng sao ch?p to?n repo/target, kh?ng ch?a design/tasks. Evidence/reviewer/th?i ?i?m accepted trong fixture l? d? li?u t?ng h?p, kh?ng ph?i ch? k?/ph? duy?t th?t. KB ki?m hash d?ng m?t file t?ng h?p nh?.

## Tr??ng h?p ngo?i d? li?u b?nh th??ng

?? chu?n b? t? ??ng: JSON/CSV h?ng ho?c thi?u, CEL l?/tr?ng/thi?u, status CSV c?, phase l?ch, gi?m MVP ??ng b? qua c?c ngu?n, hash/file KB sai, manifest/evidence tho?t repo, HTTP evidence, thi?u metadata accepted, gate ch?a bi?t/thi?u, sentinel Downloads kh?ng b? ??i. Ch?c n?ng c?a c?c ca n?y ch?a th? k?t lu?n ? l??t RED.

## Ph?t hi?n v? vi?c c?n ch?

- RED ch? x?c nh?n ch?a c? CLI tr??c tri?n khai; ch?a c? finding ch?c n?ng ?? h?/??ng m?c l?i.
- Ch? PIC b?o implementation ready; agent ??c l?p s? ch?y l?i nguy?n b?, ghi commit/hash c?a b?n th?c t?, k?t qu? t?ng scenario v? log. Agent tri?n khai kh?ng ???c s?a/t?t b? scenario n?y.
- Human G1 ??ng proposal/delta, human review b?o c?o QA, approval PR hi?n h?nh v? acceptance/release readiness v?n **pending**. Ch?a x?c nh?n G2/G3/G4, ch?a x?c th?c danh t?nh/nghi?p v? c?a approval, ch?a c? ki?m th? ng??i d?ng, macOS, coverage hay k?t lu?n CI to?n repo t? b?o c?o n?y.
- L?ch ngu?n ghi test17/12, ??ng g?i18/12 sau G2 16/12 l? ph? thu?c c?n PM ?i?u ch?nh; kh?ng s?a Excel g?c/ngu?n Downloads, kh?ng gi?m37d?ng MVP.

## L??t ki?m b?n tri?n khai 01 ? PROVISIONAL, ch?a ??t

Commit HEAD: `42a99c5e4910f7f7971280e66957a6d8344c7ad5`; c?ng c? ? working tree ch?a commit, r?ng bu?c b?ng SHA-256 `tools/process/check.py` = `5d3c2a517d98c712d0ced81ba8c5a751346653b8820ad137ce620e7911ae537f`. OS `Windows-11-10.0.26300-SP0`; b?t ??u `2026-12-13T16:11:21.333621+00:00`; k?t th?c `2026-12-13T16:11:32.616901+00:00`.

L?nh: `C:\Users\VUHUY\AppData\Local\Python\pythoncore-3.14-64\python.exe -X utf8 -m unittest discover -s tests/scenario/process -p test_*.py -v`; exit **1**. K?t qu?: **28/29 methods ??t; 1 fail**. Kh?ng n?i l?ng test. Sau l??t n?y PIC x?c nh?n public contract pending l? danh s?ch ID gate c? th?; agent ki?m th? t?ng assertion test20/21/23 ph?i ch?a g1/gate_id/pm-assignment ?? lo?i false positive t? candidate/legacy pending. Kh?ng ??c code khi b? sung. [Metadata/hash t?t c? ??u v?o](evidence/independent-process-built-01/run.json), [log to?n b?](evidence/independent-process-built-01/unittest.log).

| Scenario/test | K?t qu? m?y ki?m | Evidence |
|---|---|---|
| `test_01_valid_structure_remains_pending_and_release_is_refused` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_01_valid_structure_remains_pending_and_release_is_refused_01.json) |
| `test_02_each_required_tracking_table_is_required` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_02_each_required_tracking_table_is_required_01.json) |
| `test_03_csv_missing_cel_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_03_csv_missing_cel_is_rejected_01.json) |
| `test_04_csv_duplicate_or_unknown_cel_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_04_csv_duplicate_or_unknown_cel_is_rejected_01.json) |
| `test_05_csv_phase_mismatch_with_snapshot_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_05_csv_phase_mismatch_with_snapshot_is_rejected_01.json) |
| `test_06_csv_stale_status_against_current_wbs_json_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_06_csv_stale_status_against_current_wbs_json_is_rejected_01.json) |
| `test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected_01.json) |
| `test_08_invalid_json_is_rejected_without_traceback` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_08_invalid_json_is_rejected_without_traceback_01.json) |
| `test_09_malformed_csv_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_09_malformed_csv_is_rejected_01.json) |
| `test_10_csv_missing_header_or_extra_column_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_10_csv_missing_header_or_extra_column_is_rejected_01.json) |
| `test_11_kb_wrong_hash_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_11_kb_wrong_hash_is_rejected_01.json) |
| `test_12_kb_missing_file_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_12_kb_missing_file_is_rejected_01.json) |
| `test_13_manifest_path_escape_is_rejected_even_when_hash_matches` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_13_manifest_path_escape_is_rejected_even_when_hash_matches_01.json) |
| `test_14_checker_does_not_write_downloads_source` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_14_checker_does_not_write_downloads_source_01.json) |
| `test_15_accepted_gate_requires_reviewer_time_and_evidence` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_15_accepted_gate_requires_reviewer_time_and_evidence_01.json) |
| `test_16_accepted_gate_missing_evidence_file_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_16_accepted_gate_missing_evidence_file_is_rejected_01.json) |
| `test_17_evidence_path_escape_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_17_evidence_path_escape_is_rejected_01.json) |
| `test_18_http_evidence_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_18_http_evidence_is_rejected_01.json) |
| `test_19_accepted_records_allow_local_file_and_https_evidence` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_19_accepted_records_allow_local_file_and_https_evidence_01.json) |
| `test_20_unknown_gate_status_remains_pending` | Kh?ng ??t ? PROC-QA-001 | [CLI log](evidence/independent-process-built-01/scenarios/test_20_unknown_gate_status_remains_pending_01.json) |
| `test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending_01.json) |
| `test_22_missing_required_gate_blocks_release` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_22_missing_required_gate_blocks_release_01.json) |
| `test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates_01.json) |
| `test_24_current_repository_preserves_48_cel_and_37_mvp_statuses` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_24_current_repository_preserves_48_cel_and_37_mvp_statuses_01.json) |
| `test_25_current_register_headers_and_unrecorded_approvals_are_preserved` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_25_current_register_headers_and_unrecorded_approvals_are_preserved_01.json) |
| `test_26_completed_checklist_cannot_be_promoted_without_acceptance` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_26_completed_checklist_cannot_be_promoted_without_acceptance_01.json) |
| `test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict_01.json) |
| `test_28_consistent_sources_cannot_reduce_the_37_mvp_scope` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_28_consistent_sources_cannot_reduce_the_37_mvp_scope_01.json) |
| `test_29_missing_json_inputs_are_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-01/scenarios/test_29_missing_json_inputs_are_rejected_01.json) |

### PROC-QA-001 ? ?? ngh? Cao, ?ang m?

- Ti?u ch?: proposal m?c ki?m tooling ??c l?p s?2 n?i tr?ng th?i ch?a bi?t v?n l? pending; m?c1 cho ph?p h? s? ??ng c?u tr?c tr?0 d? ch?a nghi?m thu.
- T?i hi?n: ch?y `test_20_unknown_gate_status_remains_pending`; fixture d?ng gate `g1` c? status `unknown-not-reviewed`, c? reviewer/th?i ?i?m/evidence t?ng h?p, r?i g?i CLI kh?ng c? `--release`.
- Mong ??i: exit0, `ok=true`, gate ch?a bi?t c?n pending, `release_ready=false`; d?ng `--release` ph?i t? ch?i.
- Th?c t?: exit1, `ok=false`, errors ch?a `release-gates: unknown gate status: g1`; pending kh?ng c? gate g1. Test d?ng ? assertion exit0.
- Evidence: [stdout/stderr v? l?nh t?i hi?n](evidence/independent-process-built-01/scenarios/test_20_unknown_gate_status_remains_pending_01.json).
- ?? ngh? m?c Cao v? m?t h?nh vi trong ph?m vi tooling sai ti?u ch? ?? ghi; ch?a ???c ng??i duy?t x?c nh?n m?c, ch?a ???c ??ng/h?. Ch? PIC s?a c?ng c? v? b?o revision ?? agent ??c l?p ki?m l?i. Kh?ng ??i test ?? nh?n k?t qu? ??t.

Human G1, review b?o c?o QA, PR approval hi?n h?nh v? release readiness v?n pending. 28 test ??t k? thu?t kh?ng thay c?c c?ng n?y.

## L??t ki?m b?n tri?n khai 02 ? PROVISIONAL, ??t k? thu?t

L? do ch?y l?i: PIC ?? s?a PROC-QA-001; agent ki?m th? t?ng ki?m ID pending theo public contract ?? ???c x?c nh?n, kh?ng n?i l?ng scenario.

Commit HEAD: `42a99c5e4910f7f7971280e66957a6d8344c7ad5`; c?ng c? working tree ch?a commit, SHA-256 `tools/process/check.py` = `fe0ecac69e3f626faee2c56764d8186b47f55e73033fa9d030793228035cb5ba`. Test SHA-256 = `e180bb5230d29614e4b5a35f7cfde4abc4636063fbee17b0c7bc41a54131e7bf`. OS `Windows-11-10.0.26300-SP0`; b?t ??u `2026-12-13T16:13:30.634710+00:00`; k?t th?c `2026-12-13T16:14:03.545361+00:00`.

L?nh: `C:\Users\VUHUY\AppData\Local\Python\pythoncore-3.14-64\python.exe -X utf8 -m unittest discover -s tests/scenario/process -p test_*.py -v`; exit **0**. K?t qu? **29/29 methods ??t k? thu?t**. [Metadata/hash ??u v?o](evidence/independent-process-built-02/run.json), [log to?n b?](evidence/independent-process-built-02/unittest.log).

| Scenario/test | K?t qu? m?y ki?m | Evidence |
|---|---|---|
| `test_01_valid_structure_remains_pending_and_release_is_refused` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_01_valid_structure_remains_pending_and_release_is_refused_01.json) |
| `test_02_each_required_tracking_table_is_required` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_02_each_required_tracking_table_is_required_01.json) |
| `test_03_csv_missing_cel_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_03_csv_missing_cel_is_rejected_01.json) |
| `test_04_csv_duplicate_or_unknown_cel_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_04_csv_duplicate_or_unknown_cel_is_rejected_01.json) |
| `test_05_csv_phase_mismatch_with_snapshot_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_05_csv_phase_mismatch_with_snapshot_is_rejected_01.json) |
| `test_06_csv_stale_status_against_current_wbs_json_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_06_csv_stale_status_against_current_wbs_json_is_rejected_01.json) |
| `test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected_01.json) |
| `test_08_invalid_json_is_rejected_without_traceback` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_08_invalid_json_is_rejected_without_traceback_01.json) |
| `test_09_malformed_csv_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_09_malformed_csv_is_rejected_01.json) |
| `test_10_csv_missing_header_or_extra_column_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_10_csv_missing_header_or_extra_column_is_rejected_01.json) |
| `test_11_kb_wrong_hash_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_11_kb_wrong_hash_is_rejected_01.json) |
| `test_12_kb_missing_file_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_12_kb_missing_file_is_rejected_01.json) |
| `test_13_manifest_path_escape_is_rejected_even_when_hash_matches` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_13_manifest_path_escape_is_rejected_even_when_hash_matches_01.json) |
| `test_14_checker_does_not_write_downloads_source` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_14_checker_does_not_write_downloads_source_01.json) |
| `test_15_accepted_gate_requires_reviewer_time_and_evidence` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_15_accepted_gate_requires_reviewer_time_and_evidence_01.json) |
| `test_16_accepted_gate_missing_evidence_file_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_16_accepted_gate_missing_evidence_file_is_rejected_01.json) |
| `test_17_evidence_path_escape_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_17_evidence_path_escape_is_rejected_01.json) |
| `test_18_http_evidence_is_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_18_http_evidence_is_rejected_01.json) |
| `test_19_accepted_records_allow_local_file_and_https_evidence` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_19_accepted_records_allow_local_file_and_https_evidence_01.json) |
| `test_20_unknown_gate_status_remains_pending` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_20_unknown_gate_status_remains_pending_01.json) |
| `test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending_01.json) |
| `test_22_missing_required_gate_blocks_release` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_22_missing_required_gate_blocks_release_01.json) |
| `test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates_01.json) |
| `test_24_current_repository_preserves_48_cel_and_37_mvp_statuses` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_24_current_repository_preserves_48_cel_and_37_mvp_statuses_01.json) |
| `test_25_current_register_headers_and_unrecorded_approvals_are_preserved` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_25_current_register_headers_and_unrecorded_approvals_are_preserved_01.json) |
| `test_26_completed_checklist_cannot_be_promoted_without_acceptance` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_26_completed_checklist_cannot_be_promoted_without_acceptance_01.json) |
| `test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict_01.json) |
| `test_28_consistent_sources_cannot_reduce_the_37_mvp_scope` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_28_consistent_sources_cannot_reduce_the_37_mvp_scope_01.json) |
| `test_29_missing_json_inputs_are_rejected` | ??t k? thu?t ? PROVISIONAL | [CLI log](evidence/independent-process-built-02/scenarios/test_29_missing_json_inputs_are_rejected_01.json) |

PROC-QA-001: ki?m l?i k? thu?t ??t; normal CLI exit0 gi? `g1` trong pending, `--release` t? ch?i. M?c ?? ngh? Cao v? l?ch s? finding ???c gi? nguy?n; quy?t ??nh ??ng/h? c?n ch? ng??i c? th?m quy?n. [Normal CLI evidence](evidence/independent-process-built-02/scenarios/test_20_unknown_gate_status_remains_pending_01.json), [release rejection evidence](evidence/independent-process-built-02/scenarios/test_20_unknown_gate_status_remains_pending_02.json).

Ch? SHA commit cu?i ?? r?ng bu?c l??t ki?m v?i revision ?? commit. Human G1, human review b?o c?o QA, PR approval hi?n h?nh v? release readiness v?n pending. B?o c?o n?y kh?ng x?c nh?n CI to?n repo, macOS, coverage hay ng??i d?ng th?.

## L??t ki?m revision ?? commit ? PROVISIONAL, ch?a ??t v? timeout

L? do ch?y: PIC ?? commit/push c?ng c? v? scenario; c?n ki?m revision ch?nh x?c sau commit.

Revision `2fa5fda2b2a71e358defe17d752a320a0b34d998`. HEAD v? SHA-256 t?t c? input gi? nguy?n tr??c/sau l??t ch?y (`source_stable_during_run=true`). Tool SHA-256 `fe0ecac69e3f626faee2c56764d8186b47f55e73033fa9d030793228035cb5ba` v? test SHA-256 `e180bb5230d29614e4b5a35f7cfde4abc4636063fbee17b0c7bc41a54131e7bf` tr?ng l??t built-02. OS `Windows-11-10.0.26300-SP0`; b?t ??u `2026-12-13T16:15:41.600366+00:00`; k?t th?c `2026-12-13T16:17:31.692982+00:00`.

L?nh: `C:\Users\VUHUY\AppData\Local\Python\pythoncore-3.14-64\python.exe -X utf8 -m unittest discover -s tests/scenario/process -p test_*.py -v`; suite exit **1**. K?t qu? **28/29 methods ??t, 1 method c? subcase timeout**; t?ng109.685gi?y. [Metadata/hash tr??c-sau](evidence/independent-process-final/run.json), [log v? traceback](evidence/independent-process-final/unittest.log).

| Scenario/test | K?t qu? m?y ki?m | Evidence |
|---|---|---|
| `test_01_valid_structure_remains_pending_and_release_is_refused` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_01_valid_structure_remains_pending_and_release_is_refused_01.json) |
| `test_02_each_required_tracking_table_is_required` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_02_each_required_tracking_table_is_required_01.json) |
| `test_03_csv_missing_cel_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_03_csv_missing_cel_is_rejected_01.json) |
| `test_04_csv_duplicate_or_unknown_cel_is_rejected` | Ch?a x?c minh ? timeout subcase CEL-99.99 (PROC-QA-002) | [Evidence](evidence/independent-process-final/scenarios/test_04_csv_duplicate_or_unknown_cel_is_rejected_02-timeout.json) |
| `test_05_csv_phase_mismatch_with_snapshot_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_05_csv_phase_mismatch_with_snapshot_is_rejected_01.json) |
| `test_06_csv_stale_status_against_current_wbs_json_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_06_csv_stale_status_against_current_wbs_json_is_rejected_01.json) |
| `test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected_01.json) |
| `test_08_invalid_json_is_rejected_without_traceback` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_08_invalid_json_is_rejected_without_traceback_01.json) |
| `test_09_malformed_csv_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_09_malformed_csv_is_rejected_01.json) |
| `test_10_csv_missing_header_or_extra_column_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_10_csv_missing_header_or_extra_column_is_rejected_01.json) |
| `test_11_kb_wrong_hash_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_11_kb_wrong_hash_is_rejected_01.json) |
| `test_12_kb_missing_file_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_12_kb_missing_file_is_rejected_01.json) |
| `test_13_manifest_path_escape_is_rejected_even_when_hash_matches` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_13_manifest_path_escape_is_rejected_even_when_hash_matches_01.json) |
| `test_14_checker_does_not_write_downloads_source` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_14_checker_does_not_write_downloads_source_01.json) |
| `test_15_accepted_gate_requires_reviewer_time_and_evidence` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_15_accepted_gate_requires_reviewer_time_and_evidence_01.json) |
| `test_16_accepted_gate_missing_evidence_file_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_16_accepted_gate_missing_evidence_file_is_rejected_01.json) |
| `test_17_evidence_path_escape_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_17_evidence_path_escape_is_rejected_01.json) |
| `test_18_http_evidence_is_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_18_http_evidence_is_rejected_01.json) |
| `test_19_accepted_records_allow_local_file_and_https_evidence` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_19_accepted_records_allow_local_file_and_https_evidence_01.json) |
| `test_20_unknown_gate_status_remains_pending` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_20_unknown_gate_status_remains_pending_01.json) |
| `test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending_01.json) |
| `test_22_missing_required_gate_blocks_release` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_22_missing_required_gate_blocks_release_01.json) |
| `test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates_01.json) |
| `test_24_current_repository_preserves_48_cel_and_37_mvp_statuses` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_24_current_repository_preserves_48_cel_and_37_mvp_statuses_01.json) |
| `test_25_current_register_headers_and_unrecorded_approvals_are_preserved` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_25_current_register_headers_and_unrecorded_approvals_are_preserved_01.json) |
| `test_26_completed_checklist_cannot_be_promoted_without_acceptance` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_26_completed_checklist_cannot_be_promoted_without_acceptance_01.json) |
| `test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict_01.json) |
| `test_28_consistent_sources_cannot_reduce_the_37_mvp_scope` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_28_consistent_sources_cannot_reduce_the_37_mvp_scope_01.json) |
| `test_29_missing_json_inputs_are_rejected` | ??t k? thu?t ? PROVISIONAL | [Evidence](evidence/independent-process-final/scenarios/test_29_missing_json_inputs_are_rejected_01.json) |

### PROC-QA-002 ? ?? ngh? Cao, ?ang m?; ch?a x?c ??nh nguy?n nh?n

- T?i hi?n quan s?t ???c: ch?y nguy?n suite tr?n commit2fa5fda nh? l?nh tr?n trong l?c PIC c?ng ch?y full cargo CI; ? test04 subcase CEL-99.99, CLI kh?ng ho?n t?t trong gi?i h?n harness30gi?y, `subprocess.TimeoutExpired` ???c ph?t sinh. Suite exit1; child kh?ng c? m? tho?t CLI ???c x?c nh?n (ghi `null`, kh?ng ch? m? tho?t).
- Mong ??i c?a scenario: m? CEL l? b? t? ch?i b?ng JSON l?i v? m? tho?t kh?c0. Gi?i h?n30gi?y l? guard c?a harness, kh?ng ph?i SLA do proposal ??t.
- Kh?ng suy di?n ??y l? l?i logic hay ?? x?c nh?n CPU/IO g?y ra. C?ng tool/test SHA-256 ?? ??t ? built-02, n?n ??y l? m?t l?n ki?m kh?ng l?p l?i ???c c?n ?i?u tra. Ch?a k?t lu?n revision ?? ??t, ch?a ch?y l?p cho t?i khi pass, ch?a t?ng timeout ho?c t?t scenario.
- Evidence: [traceback ch?nh x?c](evidence/independent-process-final/unittest.log); [b?n ghi timeout ???c d?n t? traceback](evidence/independent-process-final/scenarios/test_04_csv_duplicate_or_unknown_cel_is_rejected_02-timeout.json).
- ?? ngh? m?c Cao do ?ang ch?n x?c minh revision; ng??i c? th?m quy?n x?c nh?n m?c v? quy?t ??nh x? l?. Ch? b?ng ch?ng nguy?n nh?n/kh?c ph?c m?i tr??ng c? th? r?i m?i ch?y l?i c? l? do.

PROC-QA-001 v?n ??t ? l??t revision n?y; ??ng finding c?n human confirmation. Human G1, review QA, current PR approval v? release readiness v?n pending. Kh?ng d?ng l??t built-02 pass ?? b? qua timeout ? l??t commit cu?i.
