Implement the shared language lint entry point and preserve the existing checks.
Inspect repository rules and current gate parts before making changes.
Add focused isolated script tests, including packaged-crate guards.
Run focused checks and the language lint script; leave the whole gate to merge tests.
Focused selector tests fail as expected without tools/lint.sh; implementing the script with existing strict lint options and untracked-file discovery.
