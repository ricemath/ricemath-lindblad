Will inspect the Perl loader and its existing tests after reading repository rules.
Will add regressions for Alien library selection and fallback before changing the loader.
Will update runtime metadata and installation documentation, then run focused checks and the project gate.
Regression tests fail on the original loader (unlisted sibling and library_for); generated metadata test also added before implementation.
Loader now filters listed files by exact platform basename and prefers library_for; focused tests and perlcritic pass. Standalone gate now blocks Alien while using the explicit library path.
Full gate is running; prerequisite regressions, source checks, documentation checks and formatting have passed so far.
