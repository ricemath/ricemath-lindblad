! Checks of the Fortran binding. Values are the closed forms of the functions and the results
! the C library gives in capi/examples/example.c. A failed check stops the program with code 1.
program check
  use, intrinsic :: iso_c_binding
  use ricemath_lindblad
  implicit none
  integer :: failures
  failures = 0

  call test_purity()
  call test_normalize()
  call test_expm()
  call test_operators()
  call test_trace_and_expectation()
  call test_steady_state()
  call test_errors()
  call test_names()

  if (failures /= 0) then
    print '(a,i0,a)', "FAILED: ", failures, " check(s)"
    stop 1
  end if
  print '(a)', "all checks passed"

contains

  subroutine expect(ok, name)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: name
    if (.not. ok) then
      print '(2a)', "FAIL: ", name
      failures = failures + 1
    end if
  end subroutine expect

  logical function near(a, b)
    real(c_double), intent(in) :: a, b
    near = abs(a - b) <= 1.0e-12_c_double * max(1.0_c_double, abs(b))
  end function near

  subroutine test_purity()
    complex(c_double) :: rho(4)
    real(c_double) :: p
    type(rm_error_detail) :: detail
    rho = [(0.75_c_double, 0.0_c_double), (0.0_c_double, 0.0_c_double), (0.0_c_double, 0.0_c_double), (0.25_c_double, 0.0_c_double)]
    call expect(rm_lindblad_purity_of(2_c_size_t, rho, 4_c_size_t, p, detail) == RM_OK, "purity status")
    call expect(near(p, 0.625_c_double), "purity value")
  end subroutine test_purity

  subroutine test_normalize()
    complex(c_double) :: psi(2), ket(2)
    real(c_double) :: norm
    type(rm_error_detail) :: detail
    psi = [(3.0_c_double, 0.0_c_double), (4.0_c_double, 0.0_c_double)]
    call expect(rm_lindblad_normalize_ket(2_c_size_t, psi, 2_c_size_t, ket, 2_c_size_t, norm, detail) &
                == RM_OK, "normalize status")
    call expect(near(norm, 5.0_c_double), "normalize norm")
    call expect(near(real(ket(1)), 0.6_c_double) .and. near(real(ket(2)), 0.8_c_double), "normalize ket")
  end subroutine test_normalize

  subroutine test_expm()
    complex(c_double) :: a(1), e(1), work(2)
    type(rm_error_detail) :: detail
    a = (-1.0_c_double, 0.0_c_double)
    call expect(rm_lindblad_complex_expm(1_c_size_t, a, 1_c_size_t, 1.0_c_double, e, 1_c_size_t, &
                work, 2_c_size_t, detail) == RM_OK, "expm status")
    call expect(near(real(e(1)), exp(-1.0_c_double)), "expm value")
  end subroutine test_expm

  subroutine test_operators()
    complex(c_double) :: n(9), zdiag(9)
    type(rm_error_detail) :: detail
    call expect(rm_lindblad_number_operator(3_c_size_t, n, 9_c_size_t, detail) == RM_OK, "number status")
    call expect(near(real(n(1)), 0.0_c_double) .and. near(real(n(5)), 1.0_c_double) &
                .and. near(real(n(9)), 2.0_c_double), "number diagonal")
    call expect(rm_lindblad_spin_z(3_c_size_t, zdiag, 9_c_size_t, detail) == RM_OK, "spin_z status")
    call expect(near(abs(real(zdiag(1))), 1.0_c_double) .and. near(real(zdiag(5)), 0.0_c_double), &
                "spin_z diagonal")
  end subroutine test_operators

  subroutine test_trace_and_expectation()
    complex(c_double) :: n(9), rho(9), t, e
    real(c_double) :: defect
    type(rm_error_detail) :: detail
    rho = (0.0_c_double, 0.0_c_double)
    rho(5) = (1.0_c_double, 0.0_c_double)
    call expect(rm_lindblad_number_operator(3_c_size_t, n, 9_c_size_t, detail) == RM_OK, "number status 2")
    call expect(rm_lindblad_trace_of(3_c_size_t, rho, 9_c_size_t, t, detail) == RM_OK, "trace status")
    call expect(near(real(t), 1.0_c_double), "trace value")
    call expect(rm_lindblad_expectation(3_c_size_t, n, 9_c_size_t, rho, 9_c_size_t, e, detail) == RM_OK, &
                "expectation status")
    call expect(near(real(e), 1.0_c_double), "expectation value")
    call expect(rm_lindblad_hermiticity_defect(3_c_size_t, n, 9_c_size_t, defect, detail) == RM_OK, &
                "defect status")
    call expect(near(defect, 0.0_c_double), "defect value")
  end subroutine test_trace_and_expectation

  ! Decay of a qubit: the steady state of the driven qubit with no drive is a valid state.
  subroutine test_steady_state()
    complex(c_double) :: rho(4), t
    type(rm_error_detail) :: detail
    call expect(rm_lindblad_driven_qubit_steady_state(1.0_c_double, 0.0_c_double, 1.0_c_double, &
                0.0_c_double, rho, 4_c_size_t, detail) == RM_OK, "driven steady status")
    call expect(rm_lindblad_trace_of(2_c_size_t, rho, 4_c_size_t, t, detail) == RM_OK, "steady trace status")
    call expect(near(real(t), 1.0_c_double), "steady trace is one")
  end subroutine test_steady_state

  ! Input the C library rejects gives a status code; the program goes on.
  subroutine test_errors()
    complex(c_double) :: rho(3)
    real(c_double) :: p
    integer(c_int32_t) :: code
    type(rm_error_detail) :: detail
    rho = (0.0_c_double, 0.0_c_double)
    code = rm_lindblad_purity_of(2_c_size_t, rho, 3_c_size_t, p, detail)
    call expect(code /= RM_OK, "short buffer gives an error")
    call expect(rm_status_kind(code) == RM_INVALID_INPUT, "short buffer is invalid_input")
    call expect(detail%code == code, "detail holds the code")
    code = rm_lindblad_purity_of(0_c_size_t, rho, 0_c_size_t, p, detail)
    call expect(code /= RM_OK, "zero size gives an error")
  end subroutine test_errors

  subroutine test_names()
    call expect(len(rm_version_f()) > 0, "version text")
    call expect(rm_error_kind_name_f(RM_INVALID_INPUT) == "invalid_input", "kind name")
  end subroutine test_names

end program check
