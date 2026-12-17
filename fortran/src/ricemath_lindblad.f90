! Fortran binding of the C library of capi/. Every function of the header,
! double precision variants. Each function returns the status code of the C library.
module ricemath_lindblad
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_complex, rm_error_detail
  public :: RM_OK, RM_INVALID_INPUT, RM_NO_VALUE, RM_NULL_POINTER, RM_PANIC, RM_UNKNOWN_ERROR
  public :: rm_error_kind_name_f, rm_version_f, rm_status_kind

  integer(c_int32_t), parameter :: RM_OK = 0
  integer(c_int32_t), parameter :: RM_INVALID_INPUT = 1
  integer(c_int32_t), parameter :: RM_NO_VALUE = 2
  integer(c_int32_t), parameter :: RM_NULL_POINTER = 3
  integer(c_int32_t), parameter :: RM_PANIC = 4
  integer(c_int32_t), parameter :: RM_UNKNOWN_ERROR = 5

  type, bind(C) :: rm_complex
    real(c_double) :: re
    real(c_double) :: im
  end type rm_complex

  type, bind(C) :: rm_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_error_detail
  public :: rm_lindblad_complex_expm, &
    & rm_lindblad_lindblad_rhs, &
    & rm_lindblad_liouvillian, &
    & rm_lindblad_effective_hamiltonian, &
    & rm_lindblad_evolve_adaptive, &
    & rm_lindblad_normalize_ket, &
    & rm_lindblad_jump_probabilities, &
    & rm_lindblad_apply_jump, &
    & rm_lindblad_expectation, &
    & rm_lindblad_trace_of, &
    & rm_lindblad_hermiticity_defect, &
    & rm_lindblad_purity_of, &
    & rm_lindblad_hermitian_eigenvalues, &
    & rm_lindblad_von_neumann_entropy, &
    & rm_lindblad_trace_distance, &
    & rm_lindblad_hermitian_eigensystem, &
    & rm_lindblad_state_fidelity, &
    & rm_lindblad_destroy, &
    & rm_lindblad_create, &
    & rm_lindblad_number_operator, &
    & rm_lindblad_thermal_state, &
    & rm_lindblad_coherent_ket, &
    & rm_lindblad_spin_z, &
    & rm_lindblad_spin_raise, &
    & rm_lindblad_spin_lower, &
    & rm_lindblad_spin_x, &
    & rm_lindblad_spin_y, &
    & rm_lindblad_propagator, &
    & rm_lindblad_evolve_exact, &
    & rm_lindblad_two_time_correlation, &
    & rm_lindblad_correlation_series, &
    & rm_lindblad_evolve_rk4, &
    & rm_lindblad_evolve_rk4_driven, &
    & rm_lindblad_steady_state, &
    & rm_lindblad_no_jump_evolve, &
    & rm_lindblad_jump_trajectory, &
    & rm_lindblad_qubit_relaxation, &
    & rm_lindblad_driven_qubit_steady_state, &
    & rm_lindblad_qubit_thermal_relaxation, &
    & rm_lindblad_bloch_vector, &
    & rm_lindblad_bloch_state

  interface
    function c_error_kind(code) bind(C, name="rm_lindblad_error_kind")
      import
      integer(c_int32_t) :: c_error_kind
      integer(c_int32_t), value :: code
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_lindblad_error_kind_name")
      import
      type(c_ptr) :: c_error_kind_name
      integer(c_int32_t), value :: code
    end function c_error_kind_name
    function c_version() bind(C, name="rm_lindblad_version")
      import
      type(c_ptr) :: c_version
    end function c_version
    function rm_lindblad_complex_expm(n, a, a_len, t, out, out_len, work, work_len, &
      detail) &
      bind(C, name="rm_lindblad_complex_expm")
      import
      integer(c_int32_t) :: rm_lindblad_complex_expm
      integer(c_size_t), value :: n
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: t
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_complex_expm
    function rm_lindblad_lindblad_rhs(d, h, h_len, jumps, jumps_len, rates, rates_len, &
      rho, rho_len, out, out_len, work, work_len, detail) &
      bind(C, name="rm_lindblad_lindblad_rhs")
      import
      integer(c_int32_t) :: rm_lindblad_lindblad_rhs
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_lindblad_rhs
    function rm_lindblad_liouvillian(d, h, h_len, jumps, jumps_len, rates, rates_len, &
      out, out_len, work, work_len, detail) &
      bind(C, name="rm_lindblad_liouvillian")
      import
      integer(c_int32_t) :: rm_lindblad_liouvillian
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_liouvillian
    function rm_lindblad_effective_hamiltonian(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, out, out_len, detail) &
      bind(C, name="rm_lindblad_effective_hamiltonian")
      import
      integer(c_int32_t) :: rm_lindblad_effective_hamiltonian
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_effective_hamiltonian
    function rm_lindblad_evolve_adaptive(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, rho0, rho0_len, t, tol, out, out_len, work, work_len, steps, detail) &
      bind(C, name="rm_lindblad_evolve_adaptive")
      import
      integer(c_int32_t) :: rm_lindblad_evolve_adaptive
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: rho0(*)
      integer(c_size_t), value :: rho0_len
      real(c_double), value :: t
      real(c_double), value :: tol
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: steps
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_evolve_adaptive
    function rm_lindblad_normalize_ket(d, psi, psi_len, out, out_len, norm, detail) &
      bind(C, name="rm_lindblad_normalize_ket")
      import
      integer(c_int32_t) :: rm_lindblad_normalize_ket
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(out) :: norm
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_normalize_ket
    function rm_lindblad_jump_probabilities(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, psi, psi_len, out, out_len, total, detail) &
      bind(C, name="rm_lindblad_jump_probabilities")
      import
      integer(c_int32_t) :: rm_lindblad_jump_probabilities
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(out) :: total
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_jump_probabilities
    function rm_lindblad_apply_jump(d, h, h_len, jumps, jumps_len, rates, rates_len, &
      which, psi, psi_len, out, out_len, detail) &
      bind(C, name="rm_lindblad_apply_jump")
      import
      integer(c_int32_t) :: rm_lindblad_apply_jump
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      integer(c_size_t), value :: which
      complex(c_double), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_apply_jump
    function rm_lindblad_expectation(d, op, op_len, rho, rho_len, out, detail) &
      bind(C, name="rm_lindblad_expectation")
      import
      integer(c_int32_t) :: rm_lindblad_expectation
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: op(*)
      integer(c_size_t), value :: op_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_expectation
    function rm_lindblad_trace_of(d, a, a_len, out, detail) &
      bind(C, name="rm_lindblad_trace_of")
      import
      integer(c_int32_t) :: rm_lindblad_trace_of
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_trace_of
    function rm_lindblad_hermiticity_defect(d, a, a_len, out, detail) &
      bind(C, name="rm_lindblad_hermiticity_defect")
      import
      integer(c_int32_t) :: rm_lindblad_hermiticity_defect
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_hermiticity_defect
    function rm_lindblad_purity_of(d, rho, rho_len, out, detail) &
      bind(C, name="rm_lindblad_purity_of")
      import
      integer(c_int32_t) :: rm_lindblad_purity_of
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_purity_of
    function rm_lindblad_hermitian_eigenvalues(d, a, a_len, out, out_len, work, &
      work_len, detail) &
      bind(C, name="rm_lindblad_hermitian_eigenvalues")
      import
      integer(c_int32_t) :: rm_lindblad_hermitian_eigenvalues
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_hermitian_eigenvalues
    function rm_lindblad_von_neumann_entropy(d, rho, rho_len, work, work_len, out, &
      detail) &
      bind(C, name="rm_lindblad_von_neumann_entropy")
      import
      integer(c_int32_t) :: rm_lindblad_von_neumann_entropy
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_von_neumann_entropy
    function rm_lindblad_trace_distance(d, rho, rho_len, sigma, sigma_len, work, &
      work_len, out, detail) &
      bind(C, name="rm_lindblad_trace_distance")
      import
      integer(c_int32_t) :: rm_lindblad_trace_distance
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_trace_distance
    function rm_lindblad_hermitian_eigensystem(d, a, a_len, work, work_len, values, &
      values_len, vectors, vectors_len, detail) &
      bind(C, name="rm_lindblad_hermitian_eigensystem")
      import
      integer(c_int32_t) :: rm_lindblad_hermitian_eigensystem
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: values(*)
      integer(c_size_t), value :: values_len
      complex(c_double), intent(out) :: vectors(*)
      integer(c_size_t), value :: vectors_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_hermitian_eigensystem
    function rm_lindblad_state_fidelity(d, rho, rho_len, sigma, sigma_len, work, &
      work_len, out, detail) &
      bind(C, name="rm_lindblad_state_fidelity")
      import
      integer(c_int32_t) :: rm_lindblad_state_fidelity
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_state_fidelity
    function rm_lindblad_destroy(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_destroy")
      import
      integer(c_int32_t) :: rm_lindblad_destroy
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_destroy
    function rm_lindblad_create(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_create")
      import
      integer(c_int32_t) :: rm_lindblad_create
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_create
    function rm_lindblad_number_operator(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_number_operator")
      import
      integer(c_int32_t) :: rm_lindblad_number_operator
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_number_operator
    function rm_lindblad_thermal_state(d, nbar, out, out_len, detail) &
      bind(C, name="rm_lindblad_thermal_state")
      import
      integer(c_int32_t) :: rm_lindblad_thermal_state
      integer(c_size_t), value :: d
      real(c_double), value :: nbar
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_thermal_state
    function rm_lindblad_coherent_ket(d, alpha, out, out_len, detail) &
      bind(C, name="rm_lindblad_coherent_ket")
      import
      integer(c_int32_t) :: rm_lindblad_coherent_ket
      integer(c_size_t), value :: d
      type(rm_complex), value :: alpha
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_coherent_ket
    function rm_lindblad_spin_z(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_spin_z")
      import
      integer(c_int32_t) :: rm_lindblad_spin_z
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_spin_z
    function rm_lindblad_spin_raise(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_spin_raise")
      import
      integer(c_int32_t) :: rm_lindblad_spin_raise
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_spin_raise
    function rm_lindblad_spin_lower(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_spin_lower")
      import
      integer(c_int32_t) :: rm_lindblad_spin_lower
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_spin_lower
    function rm_lindblad_spin_x(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_spin_x")
      import
      integer(c_int32_t) :: rm_lindblad_spin_x
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_spin_x
    function rm_lindblad_spin_y(d, out, out_len, detail) &
      bind(C, name="rm_lindblad_spin_y")
      import
      integer(c_int32_t) :: rm_lindblad_spin_y
      integer(c_size_t), value :: d
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_spin_y
    function rm_lindblad_propagator(d, h, h_len, jumps, jumps_len, rates, rates_len, t, &
      out, out_len, work, work_len, detail) &
      bind(C, name="rm_lindblad_propagator")
      import
      integer(c_int32_t) :: rm_lindblad_propagator
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      real(c_double), value :: t
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_propagator
    function rm_lindblad_evolve_exact(d, h, h_len, jumps, jumps_len, rates, rates_len, &
      rho0, rho0_len, t, out, out_len, work, work_len, detail) &
      bind(C, name="rm_lindblad_evolve_exact")
      import
      integer(c_int32_t) :: rm_lindblad_evolve_exact
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: rho0(*)
      integer(c_size_t), value :: rho0_len
      real(c_double), value :: t
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_evolve_exact
    function rm_lindblad_two_time_correlation(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, a, a_len, b, b_len, rho, rho_len, tau, work, work_len, out, detail) &
      bind(C, name="rm_lindblad_two_time_correlation")
      import
      integer(c_int32_t) :: rm_lindblad_two_time_correlation
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      complex(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), value :: tau
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      complex(c_double), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_two_time_correlation
    function rm_lindblad_correlation_series(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, a, a_len, b, b_len, rho, rho_len, dtau, out, out_len, work, work_len, &
      detail) &
      bind(C, name="rm_lindblad_correlation_series")
      import
      integer(c_int32_t) :: rm_lindblad_correlation_series
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      complex(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), value :: dtau
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_correlation_series
    function rm_lindblad_evolve_rk4(d, h, h_len, jumps, jumps_len, rates, rates_len, &
      rho0, rho0_len, t, steps, out, out_len, work, work_len, detail) &
      bind(C, name="rm_lindblad_evolve_rk4")
      import
      integer(c_int32_t) :: rm_lindblad_evolve_rk4
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: rho0(*)
      integer(c_size_t), value :: rho0_len
      real(c_double), value :: t
      integer(c_size_t), value :: steps
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_evolve_rk4
    function rm_lindblad_evolve_rk4_driven(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, h1, h1_len, omega, rho0, rho0_len, t, steps, out, out_len, work, &
      work_len, detail) &
      bind(C, name="rm_lindblad_evolve_rk4_driven")
      import
      integer(c_int32_t) :: rm_lindblad_evolve_rk4_driven
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: h1(*)
      integer(c_size_t), value :: h1_len
      real(c_double), value :: omega
      complex(c_double), intent(in) :: rho0(*)
      integer(c_size_t), value :: rho0_len
      real(c_double), value :: t
      integer(c_size_t), value :: steps
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_evolve_rk4_driven
    function rm_lindblad_steady_state(d, h, h_len, jumps, jumps_len, rates, rates_len, &
      out, out_len, work, work_len, detail) &
      bind(C, name="rm_lindblad_steady_state")
      import
      integer(c_int32_t) :: rm_lindblad_steady_state
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_steady_state
    function rm_lindblad_no_jump_evolve(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, psi, psi_len, t, out, out_len, work, work_len, survival, detail) &
      bind(C, name="rm_lindblad_no_jump_evolve")
      import
      integer(c_int32_t) :: rm_lindblad_no_jump_evolve
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      real(c_double), value :: t
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: survival
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_no_jump_evolve
    function rm_lindblad_jump_trajectory(d, h, h_len, jumps, jumps_len, rates, &
      rates_len, psi0, psi0_len, t, uniforms, uniforms_len, out, out_len, work, &
      work_len, count, detail) &
      bind(C, name="rm_lindblad_jump_trajectory")
      import
      integer(c_int32_t) :: rm_lindblad_jump_trajectory
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      complex(c_double), intent(in) :: jumps(*)
      integer(c_size_t), value :: jumps_len
      real(c_double), intent(in) :: rates(*)
      integer(c_size_t), value :: rates_len
      complex(c_double), intent(in) :: psi0(*)
      integer(c_size_t), value :: psi0_len
      real(c_double), value :: t
      real(c_double), intent(in) :: uniforms(*)
      integer(c_size_t), value :: uniforms_len
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: count
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_jump_trajectory
    function rm_lindblad_qubit_relaxation(gamma1, gamma_phi, omega, rho0, rho0_len, t, &
      out, out_len, detail) &
      bind(C, name="rm_lindblad_qubit_relaxation")
      import
      integer(c_int32_t) :: rm_lindblad_qubit_relaxation
      real(c_double), value :: gamma1
      real(c_double), value :: gamma_phi
      real(c_double), value :: omega
      complex(c_double), intent(in) :: rho0(*)
      integer(c_size_t), value :: rho0_len
      real(c_double), value :: t
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_qubit_relaxation
    function rm_lindblad_driven_qubit_steady_state(omega_rabi, detuning, gamma1, &
      gamma_phi, out, out_len, detail) &
      bind(C, name="rm_lindblad_driven_qubit_steady_state")
      import
      integer(c_int32_t) :: rm_lindblad_driven_qubit_steady_state
      real(c_double), value :: omega_rabi
      real(c_double), value :: detuning
      real(c_double), value :: gamma1
      real(c_double), value :: gamma_phi
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_driven_qubit_steady_state
    function rm_lindblad_qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, &
      rho0_len, t, out, out_len, detail) &
      bind(C, name="rm_lindblad_qubit_thermal_relaxation")
      import
      integer(c_int32_t) :: rm_lindblad_qubit_thermal_relaxation
      real(c_double), value :: gamma1
      real(c_double), value :: nbar
      real(c_double), value :: gamma_phi
      real(c_double), value :: omega
      complex(c_double), intent(in) :: rho0(*)
      integer(c_size_t), value :: rho0_len
      real(c_double), value :: t
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_qubit_thermal_relaxation
    function rm_lindblad_bloch_vector(rho, rho_len, out, out_len, detail) &
      bind(C, name="rm_lindblad_bloch_vector")
      import
      integer(c_int32_t) :: rm_lindblad_bloch_vector
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_bloch_vector
    function rm_lindblad_bloch_state(x, y, z, out, out_len, detail) &
      bind(C, name="rm_lindblad_bloch_state")
      import
      integer(c_int32_t) :: rm_lindblad_bloch_state
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), value :: z
      complex(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_error_detail), intent(inout) :: detail
    end function rm_lindblad_bloch_state
  end interface

contains

  ! Kind of a status code: 0 ok, 1 invalid input, 2 no value, 3 null pointer, 4 panic, 5 unknown.
  function rm_status_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function rm_status_kind

  ! Name of the kind of a status code, for example "invalid_input".
  function rm_error_kind_name_f(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: name
    name = c_to_string(c_error_kind_name(code))
  end function rm_error_kind_name_f

  ! Version text of the C library.
  function rm_version_f() result(text)
    character(len=:), allocatable :: text
    text = c_to_string(c_version())
  end function rm_version_f

  function c_to_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ""
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function c_to_string

end module ricemath_lindblad
