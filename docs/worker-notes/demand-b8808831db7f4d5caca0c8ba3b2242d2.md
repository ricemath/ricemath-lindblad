This attempt fixes the reported Python number-form typing and unused-attribute findings.
I will preserve dispatch behavior, generated wrappers, and public exports.
I will run focused Python tests and lint checks; the full gate is reserved for merge tests.
Reproduced 17 pyright errors. Added explicit type narrowing and removed redundant signature assignment; mw-test misroutes Python paths to Cargo, so focused Python execution needs the Python runner.
