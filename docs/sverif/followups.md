# SVERIF recheck 5 follow-ups

Grade C, 2027-01-01; base b7661328cc976d865e4be15c3e28524758da2bdb.
Only open obligations are listed. Closed-finding evidence is in report.md. No task plan is changed.

## Open findings

| Id | Status | Grade | Required evidence / useful existing check |
|---|---|---|---|
| F10 | open | C | `d7_2_spec_bounds_recomputed_from_c8` and `fresh_rows_follow_route_and_bound_policy` pass stored bound policy. The original eight-times-independent-mirror-error calibration and all scale/call-site semantics remain unproved (D7.2). |
| F16 | open | C | `binding_core_results` passes and supplies fresh core transport rows. Wasm fresh parity passes. The focused runner could not execute C sverif.c, Go or Python parity by their supplied paths; C fixture replay passes, but is not fresh-point parity. These remaining binding executions belong to merge testing; a dispatch-name inventory alone is not parity. |
| F17 | open | C | D3.1/.2/.5/.6 and D3.20/.22/.23 witnesses pass. D3.18 sweep exhaustion, D7.3 complete independent high-precision S coverage and D7.4 unwitnessed defensive branches remain unproved. `second::every_error_branch_is_listed_and_reached` explicitly permits a none entry for zero jump weights. |
| L1 | open | C | D1.11 source limit: `docs/sverif/dod.md` supplies no permitted upstream inventory; offline and provenance rules prohibit supplying an invented crosswalk. Needs a licensed, permitted inventory, not a forbidden source. |
| L2 | open | C | D5.4: `replay::threads_repeat_the_serial_run` is useful concurrency evidence, but does not compare the entire numeric detail structure. Add a concurrent caller-owned full-detail witness. |
| L3 | open | C | D6.1: `public_item_doc_gaps_are_all_in_findings` screens presence only. Item-by-item unit/range/shape/failure/work checks across Rust/header/bindings remain unproved. |
| L4 | open | C | D6.3: `value_lost_only_in_single_precision` and batch bit parity are not a per-function classification and representative rounding check for every f32 prose rule. |
| L5 | open | C | D6.4: `public_functions_have_doc_evidence_or_finding` establishes code-block presence; complete rustdoc execution and per-item binding example coverage remain pending. |
| L6 | open | C | D7.3: `second::every_function_has_a_second_route_that_agrees` uses f64 algebra and sometimes other crate functions, not independent 60-digit S for every function. Generator checks only five Taylor/Pade comparisons. |
| L7 | open | C | D7.4: `second::every_error_branch_is_listed_and_reached` is a literal-reason inventory with explicit none entries; it cannot prove every branch ran or distinguish sweep exhaustion from overflow sharing an error reason. |
| L8 | open | C | D7.6: `tools/gate.sh` execution is forbidden in this session. Required merge check must exit zero and end with GATE GREEN; no such result is claimed here. |

The missing inventory in L1 is a source limit: keep grade C until a permitted licensed source
is supplied. No forbidden source is needed or requested. L8 belongs to merge testing; the
full gate is intentionally not run in this author session. Other items need the specific
witness or semantic review stated above; repair labels alone are not proof.
