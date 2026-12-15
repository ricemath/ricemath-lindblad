//! C caller checks for the error-kind helpers that sit beside the `zeros` staging array.
use core::ffi::CStr;
use ricemath_lindblad_capi as capi;

#[test]
fn kind_and_name_match_for_each_code() {
    // Given packed codes of each kind, when the exported helpers run, then kind is code & 255 and the name is exact.
    for (kind, name) in [(1, "invalid_input"), (2, "no_value")] {
        for pos in [0, 1, 7] {
            let code = kind | (pos << 8);
            assert_eq!(capi::rm_lindblad_error_kind(code), kind);
            // SAFETY: the kind name is a static nul-terminated string.
            let s = unsafe { CStr::from_ptr(capi::rm_lindblad_error_kind_name(code)) };
            assert_eq!(s.to_str(), Ok(name));
        }
    }
}
