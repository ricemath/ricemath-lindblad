//! SIMD kernels of the batch functions, behind the cargo feature `simd`.

#[cfg(target_arch = "x86_64")]
#[expect(
    unsafe_code,
    reason = "cannot be removed: AVX2 is detected at run time, so each call from baseline code \
              into a #[target_feature] kernel is unsafe, and so are the pointer load and store \
              (_mm256_loadu_pd, _mm256_storeu_pd) at the MSRV; each block has a SAFETY comment"
)]
pub(crate) mod x86_64;

#[cfg(target_arch = "aarch64")]
#[expect(
    unsafe_code,
    reason = "cannot be removed: rustc (E0133) makes each call into a #[target_feature] kernel \
              unsafe unless the caller has the attribute, even with NEON in the build target, and \
              vld1q_f64 and vst1q_f64 take raw pointers; each block has a SAFETY comment"
)]
pub(crate) mod aarch64;
