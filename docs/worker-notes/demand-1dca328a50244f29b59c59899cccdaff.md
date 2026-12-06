Implement MATLAB part 2 within matlab/ and tools/matlab/gen_mex.py.
Read the plan, provenance, gateway generator and existing tests before changing wrappers.
Add failing coverage for slice, buffer, callback and numerical shape behavior.
Regenerate wrappers and run focused checks followed by tools/gate.sh.
Confirmed numerical wrappers are absent; added test_shapes.m first and observed its missing-destroy failure. C signatures contain no callback pointers; driven evolution uses explicit h1 and omega.
Generated typed adapters for all 41 numerical operations and both precisions. Gateway copies buffers, infers lengths, converts matrix order and reports C detail; next build and lint the implementation.
Added scalar singleton broadcasting and updated helper inventory test to require no skipped functions. Focused build and Octave tests are running; lint checks begin now.
