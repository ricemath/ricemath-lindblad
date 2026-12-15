//! SIMD kernels of the batch functions, behind the cargo feature `simd`.

#[cfg(target_arch = "x86_64")]
#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics need unsafe; each block has a SAFETY comment"
)]
pub(crate) mod x86_64;

#[cfg(target_arch = "aarch64")]
#[expect(
    unsafe_code,
    reason = "NEON intrinsics need unsafe; each block has a SAFETY comment"
)]
pub(crate) mod aarch64;

#[cfg(target_arch = "aarch64")]
#[expect(
    unsafe_code,
    reason = "NEON intrinsics need unsafe; each block has a SAFETY comment"
)]
pub(crate) mod aarch64;
