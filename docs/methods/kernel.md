# Methods: src/batch/kernel.rs

## batch_kernel

**What it calculates.** The name of the kernel that the batch functions use now: "avx2", "neon" or "scalar".

**Equation.** None. The result is a name, not a number.

**Steps.**
1. When the `simd` feature is on for x86_64, the kernel is "avx2" if the force flag is off and the CPU has AVX2.
2. Else, when the feature is on for aarch64 and the force flag is off, the kernel is "neon".
3. Else the kernel is "scalar".

**Range and errors.** No input and no error. On other targets or without the feature, the answer is "scalar".

**Definition.** The function reports the choice made by the steps above. It has no formula and no outside source.

## force_scalar_kernel

**What it calculates.** Sets a flag that makes the batch functions use the scalar kernel (on = true) or the faster kernel when one exists (on = false).

**Equation.** None. The flag is one stored boolean.

**Steps.**
1. Store the value of `on` in a global atomic flag with relaxed ordering.

**Range and errors.** Any boolean. No error. The flag does not change a result: the kernels give the same values. It changes only which kernel runs.

**Definition.** The function stores the flag; `batch_kernel` and the batch functions read it. It has no outside source.
