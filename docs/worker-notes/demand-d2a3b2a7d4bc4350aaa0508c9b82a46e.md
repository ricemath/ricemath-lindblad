I will inspect the repository plan and the existing WASM number-form implementation.
I will preserve the plain API and use the table and C declarations to drive generated forms.
I will run focused tests and lint checks; the full gate is reserved for merge tests by this run's instructions.
The table and C ratio declarations exist; WASM needs a generator. Added a first focused test and started the offline WASM build; the test currently cannot load an unbuilt artifact. Generating the two existing package files from templates avoids new runtime package dependencies.
The initial missing-form test failed and then passed with generated wrappers. F32, Ratio and I64 declarations are generated; bigint checks and single-rounding rational conversion are shared. Updating coverage exceptions and testing all table examples next.
Generated types and the first focused test pass, and the WASM lint check is clean. Added table-driven tests for all named forms, table examples, invalid bigint/ratio inputs, f32 overflow, and documented ABI exclusions. Building the native fixture replay stream to confirm unchanged plain results.
