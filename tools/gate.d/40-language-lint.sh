# Independent language lint and its isolated selection/error tests.
step "Language lint script regression tests"
node --test tests/lint_script.mjs
step "Every language: lint without building a library"
sh tools/lint.sh --all
