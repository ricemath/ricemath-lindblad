# Worker notes: LINDBLAD-NPM-PUBLISH-JOB-SAFE (bloat fix)

- Plan: the npm workflow and its check already exist at HEAD. The finding is a line-budget (bloat) finding.
- tools/check_npm_workflow.py is 146 lines (budget 150). Run the gate to confirm the state.
- The finding's measured 191 and 199 lines match no file I changed. gen_capi.py is 200 lines, outside my file set.
- Next: run tools/gate.sh, then trim check_npm_workflow.py for margin if needed.
