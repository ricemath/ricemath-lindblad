Inspected the named package pages and found the pip/npm install commands are unpinned; README and docs availability notes no longer name registry release versions.
Added a standard-library checker with self-tests for pip `==version` and npm `@version` pins and wired it into the gate after user-page checks.
Focused checks passed: checker self-test and scan, user-page self-test and scan, npm workflow self-test, and `git diff --check`.
Kept the Go module proxy tag because it is part of the install command; kept language minimum versions, not-yet statements, archive filenames, and changelog history.
