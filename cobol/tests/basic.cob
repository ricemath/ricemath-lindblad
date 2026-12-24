*> Checks of the status codes, the error detail, the names and the single-precision calls.
identification division.
program-id. basic.
data division.
working-storage section.
copy RMLSTAT.
copy RMLDETL.
01 rho.
   05 rho-e occurs 4.
      10 rho-re usage comp-2.
      10 rho-im usage comp-2.
01 rho-bytes redefines rho pic x(64).
01 purity usage comp-2.
01 pd binary-double unsigned value 2.
01 pn binary-double unsigned value 4.
01 rc binary-long.
01 kind binary-long.
01 kind-ptr usage pointer.
01 ver-ptr usage pointer.
01 tz binary-double unsigned value 1.
01 th.
   05 th-e occurs 4.
      10 th-re usage comp-1.
      10 th-im usage comp-1.
01 th-n binary-double unsigned value 4.
01 diff usage comp-2.
01 fails pic 9(4) value 0.
linkage section.
01 text-z pic x(64).
procedure division.
main.
    *> A valid call returns OK and the purity of diag(0.75, 0.25).
    move 0.75 to rho-re(1)
    move 0 to rho-im(1) rho-re(2) rho-im(2) rho-re(3) rho-im(3) rho-im(4)
    move 0.25 to rho-re(4)
    call "rm_lindblad_purity_of" using by value pd by reference rho
        by value pn by reference purity by reference rm-lindblad-error-detail returning rc
    if rc not = RM-LINDBLAD-OK
        display "FAIL: purity status " rc
        add 1 to fails
    end-if
    compute diff = function abs(purity - 0.625)
    if diff > 0.000000000001
        display "FAIL: purity value " purity
        add 1 to fails
    end-if
    *> A wrong length gives a status and the program goes on.
    call "rm_lindblad_purity_of" using by value pd by reference rho
        by value 3 by reference purity by reference rm-lindblad-error-detail returning rc
    call "rm_lindblad_error_kind" using by value rc returning kind
    if rc = RM-LINDBLAD-OK or kind not = RM-LINDBLAD-INVALID-INPUT
        display "FAIL: bad length gives status " rc " kind " kind
        add 1 to fails
    end-if
    *> A null pointer for the detail is allowed.
    call "rm_lindblad_purity_of" using by value pd by reference rho
        by value 3 by reference purity by value 0 returning rc
    if rc = RM-LINDBLAD-OK
        display "FAIL: bad length without detail"
        add 1 to fails
    end-if
    *> Names.
    call "rm_lindblad_error_kind_name" using by value kind returning kind-ptr
    set address of text-z to kind-ptr
    if text-z(1:1) = x"00"
        display "FAIL: kind name is empty"
        add 1 to fails
    end-if
    call "rm_lindblad_version" returning ver-ptr
    set address of text-z to ver-ptr
    if text-z(1:1) = x"00"
        display "FAIL: version is empty"
        add 1 to fails
    end-if
    *> A single-precision call with no scalar float: J_z of d 2 is diag(-0.5, 0.5), ascending.
    *> A scalar float BY VALUE is not possible: GnuCOBOL passes COMP-1 BY VALUE as a double.
    call "rm_lindblad_spin_z_f32" using by value pd by reference th by value th-n
        by reference rm-lindblad-error-detail returning rc
    compute diff = function abs(th-re(1) + 0.5) + function abs(th-re(4) - 0.5)
    if rc not = RM-LINDBLAD-OK or diff > 0.000001
        display "FAIL: spin_z_f32 " rc " " th-re(1) " " th-re(4)
        add 1 to fails
    end-if
    if fails = 0
        display "all basic checks passed"
    else
        move 1 to return-code
    end-if
    stop run.
