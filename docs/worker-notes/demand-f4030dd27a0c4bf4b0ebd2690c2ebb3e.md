I will update the gate prerequisite regression to recognize only the specified optional MATLAB tooling cases.
I will preserve enforcement of existing prerequisites and cover representative MATLAB gate changes with Node tests.
I will run focused regression tests and the declared project gate, and record any unavailable part-1 head.
The local part-1 head exposes four MATLAB steps and six literal optional skip lines; generation is unconditional. I will test its actual gate without modifying that head or the implementation scope.
The representative MATLAB gate failed the original exclusion as expected. The updated contract now preserves the six existing skip lines, checks MATLAB skips by step, and executes MATLAB sections with isolated tool stubs; initial focused tests pass.
Expanded coverage found two mutation tests were editing an earlier shared cargo command instead of the MATLAB command. I corrected mutation targeting to the in-memory MATLAB fixture; no gate implementation change is needed.
