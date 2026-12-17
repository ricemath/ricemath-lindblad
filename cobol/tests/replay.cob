*> Replays the rows of the library fixtures (f64 rows) through CALL and asks for equal
*> bits, status and error field. The file of rows is named by RICEMATH_LINDBLAD_RESULTS.
identification division.
program-id. replay.
environment division.
input-output section.
file-control.
    select rows assign to dynamic row-path organization is line sequential.
data division.
file section.
fd rows record varying from 1 to 70000 depending on row-len.
01 row-rec pic x(70000).
working-storage section.
copy RMLSTAT.
copy RMLDETL.
01 row-path pic x(512).
01 row-len pic 9(9) comp-5.
01 f1 pic x(16).
01 f2 pic x(16).
01 f3 pic x(16).
01 f4 pic x(100).
01 f5 pic x(36000).
01 f6 pic x(36000).
01 f7 pic x(16).
01 f8 pic x(100).
01 p1 pic x(16).
01 p2 pic x(16).
01 fname pic x(40).
01 fcase pic x(40).
01 txt pic x(16).
01 hexset pic x(16) value "0123456789abcdef".
01 hexch pic x.
01 hexn pic 9(4) comp-5.
01 hi pic 9(4) comp-5.
01 lo pic 9(4) comp-5.
01 byt pic 9(4) comp-5.
01 ix pic 9(9) comp-5.
01 kx pic 9(9) comp-5.
01 ptr pic 9(9) comp-5.
01 flen pic 9(9) comp-5.
01 nin pic 9(9) comp-5.
01 nexp pic 9(9) comp-5.
01 st binary-long.
01 rc binary-long.
01 rows-seen pic 9(9) comp-5 value 0.
01 rows-run pic 9(9) comp-5 value 0.
01 fails pic 9(9) comp-5 value 0.
01 seen-end pic x value "n".
01 toks.
   05 tok usage comp-2 occurs 2100.
01 tokb redefines toks.
   05 tokby pic x(8) occurs 2100.
01 exps.
   05 expv usage comp-2 occurs 2100.
01 expb redefines exps.
   05 expby pic x(8) occurs 2100.
01 outs.
   05 outv usage comp-2 occurs 4200.
01 outb redefines outs.
   05 outby pic x(8) occurs 4200.
01 wk.
   05 wkv usage comp-2 occurs 8400.
01 wk-len binary-double unsigned value 4096.
01 ud binary-double unsigned.
01 un binary-double unsigned.
01 ul binary-double unsigned.
01 ur binary-double unsigned.
01 uo binary-double unsigned.
01 ux binary-double unsigned.
01 uy binary-double unsigned.
01 uw binary-double unsigned.
01 dd usage comp-2.
01 dtot usage comp-2.
01 nch pic 9(9) comp-5.
01 pj pic 9(9) comp-5.
01 cj pic 9(9) comp-5.
01 pr pic 9(9) comp-5.
01 cr pic 9(9) comp-5.
01 prest pic 9(9) comp-5.
01 handled pic x.
01 mode-exp pic x value "n".
procedure division.
main.
    accept row-path from environment "RICEMATH_LINDBLAD_RESULTS"
    if row-path = spaces
        display "FAIL: RICEMATH_LINDBLAD_RESULTS is not set"
        move 1 to return-code
        stop run
    end-if
    open input rows
    perform until seen-end = "y"
        read rows
            at end move "y" to seen-end
            not at end perform one-row
        end-read
    end-perform
    close rows
    display "rows seen " rows-seen ", replayed " rows-run ", failed " fails
    if rows-run < 300
        display "FAIL: too few rows replayed"
        add 1 to fails
    end-if
    if fails = 0
        display "all replay checks passed"
    else
        move 1 to return-code
    end-if
    stop run.

one-row.
    move spaces to f1 f2 f3 f4 f5 f6 f7 f8
    unstring row-rec(1:row-len) delimited by x"09"
        into f1 f2 f3 f4 f5 f6 f7 f8
    if f2 not = "f64"
        exit paragraph
    end-if
    add 1 to rows-seen
    unstring f4 delimited by ":" into p1 p2 fname fcase
    move 0 to nin nexp
    perform parse-inputs
    perform parse-expected
    compute st = function numval(f7)
    if st not = 0
        move 2000 to nexp
    end-if
    move low-values to outs
    move low-values to wk
    initialize rm-lindblad-error-detail
    move "y" to handled
    perform dispatch
    if handled = "n"
        subtract 1 from rows-seen
        exit paragraph
    end-if
    add 1 to rows-run
    perform verify.

parse-inputs.
    move 0 to nin
    if f5 = "-" exit paragraph end-if
    compute flen = function length(function trim(f5))
    move 1 to ptr
    perform until ptr > flen
        move spaces to txt
        unstring f5 delimited by ";" into txt with pointer ptr
        add 1 to nin
        perform decode-hex
    end-perform.

decode-hex.
    *> txt holds 16 hex digits, most significant first; the memory is little-endian.
    perform varying ix from 1 by 1 until ix > 8
        move txt(2 * ix - 1:1) to hexch
        perform hex-digit
        move hexn to hi
        move txt(2 * ix:1) to hexch
        perform hex-digit
        move hexn to lo
        compute byt = hi * 16 + lo
        compute kx = 9 - ix
        if mode-exp = "y"
            move function char(byt + 1) to expby(nin)(kx:1)
        else
            move function char(byt + 1) to tokby(nin)(kx:1)
        end-if
    end-perform.

hex-digit.
    move 0 to hexn
    inspect hexset tallying hexn for characters before initial hexch.

parse-expected.
    move 0 to nexp
    move "y" to mode-exp
    if f6 not = "-"
        compute flen = function length(function trim(f6))
        move 1 to ptr
        move nin to un
        move 0 to nin
        perform until ptr > flen
            move spaces to txt
            unstring f6 delimited by ";" into txt with pointer ptr
            add 1 to nin
            perform decode-hex
        end-perform
        move nin to nexp
        move un to nin
    end-if
    move "n" to mode-exp.

dispatch.
    compute ud = function integer(tok(1))
    compute un = (nin - 1) / 2
    evaluate fname
    when "purity_of"
        call "rm_lindblad_purity_of" using by value ud by reference tok(2)
            by value un by reference outv(1) by reference rm-lindblad-error-detail returning rc
    when "hermiticity_defect"
        call "rm_lindblad_hermiticity_defect" using by value ud by reference tok(2)
            by value un by reference outv(1) by reference rm-lindblad-error-detail returning rc
    when "trace_of"
        call "rm_lindblad_trace_of" using by value ud by reference tok(2)
            by value un by reference outv(1) by reference rm-lindblad-error-detail returning rc
    when "normalize_ket"
        call "rm_lindblad_normalize_ket" using by value ud by reference tok(2)
            by value un by reference outv(2) by value un by reference outv(1)
            by reference rm-lindblad-error-detail returning rc
    when "hermitian_eigenvalues"
        call "rm_lindblad_hermitian_eigenvalues" using by value ud by reference tok(2)
            by value un by reference outv(1) by value ud by reference wkv(1)
            by value wk-len by reference rm-lindblad-error-detail returning rc
    when "von_neumann_entropy"
        call "rm_lindblad_von_neumann_entropy" using by value ud by reference tok(2)
            by value un by reference wkv(1) by value wk-len by reference outv(1)
            by reference rm-lindblad-error-detail returning rc
    when "hermitian_eigensystem"
        compute ul = nexp / 2
        compute uo = (nexp - ud) / 2
        call "rm_lindblad_hermitian_eigensystem" using by value ud by reference tok(2)
            by value un by reference wkv(1) by value wk-len
            by reference outv(1) by value ud by reference outv(ud + 1) by value uo
            by reference rm-lindblad-error-detail returning rc
    when "expectation"
        perform counted-split
        call "rm_lindblad_expectation" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur
            by reference outv(1) by reference rm-lindblad-error-detail returning rc
    when "trace_distance"
        perform counted-split
        call "rm_lindblad_trace_distance" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur
            by reference wkv(1) by value wk-len by reference outv(1)
            by reference rm-lindblad-error-detail returning rc
    when "state_fidelity"
        perform counted-split
        call "rm_lindblad_state_fidelity" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur
            by reference wkv(1) by value wk-len by reference outv(1)
            by reference rm-lindblad-error-detail returning rc
    when "destroy"
        perform square-len
        call "rm_lindblad_destroy" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "create"
        perform square-len
        call "rm_lindblad_create" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "number_operator"
        perform square-len
        call "rm_lindblad_number_operator" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "spin_z"
        perform square-len
        call "rm_lindblad_spin_z" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "spin_raise"
        perform square-len
        call "rm_lindblad_spin_raise" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "spin_lower"
        perform square-len
        call "rm_lindblad_spin_lower" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "spin_x"
        perform square-len
        call "rm_lindblad_spin_x" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "spin_y"
        perform square-len
        call "rm_lindblad_spin_y" using by value ud by reference outv(1)
            by value ul by reference rm-lindblad-error-detail returning rc
    when "thermal_state"
        perform square-len
        call "rm_lindblad_thermal_state" using by value ud by value tok(2)
            by reference outv(1) by value ul by reference rm-lindblad-error-detail returning rc
    when "coherent_ket"
        move ud to ul
        call "rm_lindblad_coherent_ket" using by value ud by value tok(2) by value tok(3)
            by reference outv(1) by value ul by reference rm-lindblad-error-detail returning rc
    when "bloch_vector"
        compute un = nin / 2
        call "rm_lindblad_bloch_vector" using by reference tok(1) by value un
            by reference outv(1) by value 3 by reference rm-lindblad-error-detail returning rc
    when "bloch_state"
        call "rm_lindblad_bloch_state" using by value tok(1) by value tok(2) by value tok(3)
            by reference outv(1) by value 4 by reference rm-lindblad-error-detail returning rc
    when "driven_qubit_steady_state"
        call "rm_lindblad_driven_qubit_steady_state" using by value tok(1) by value tok(2)
            by value tok(3) by value tok(4) by reference outv(1) by value 4
            by reference rm-lindblad-error-detail returning rc
    when "complex_expm"
        perform counted-split
        compute dd = tok(ix)
        call "rm_lindblad_complex_expm" using by value ud by reference tok(3)
            by value uo by value dd by reference outv(1) by value ul
            by reference wkv(1) by value wk-len by reference rm-lindblad-error-detail returning rc
    when "qubit_relaxation"
        compute uo = function integer(tok(4))
        compute ix = 5 + 2 * uo
        compute ul = nexp / 2
        call "rm_lindblad_qubit_relaxation" using by value tok(1) by value tok(2)
            by value tok(3) by reference tok(5) by value uo by value tok(ix)
            by reference outv(1) by value ul by reference rm-lindblad-error-detail returning rc
    when "lindblad_rhs"
    when "liouvillian"
    when "effective_hamiltonian"
    when "propagator"
    when "evolve_exact"
    when "steady_state"
    when "jump_probabilities"
    when "apply_jump"
    when "no_jump_evolve"
        perform model-split
        perform dispatch-model
    when other
        move "n" to handled
    end-evaluate.

counted-split.
    *> Layout: d, count, count entries, then the rest (an entry list or one real).
    compute uo = function integer(tok(2))
    compute ix = 3 + 2 * uo
    compute ur = (nin - ix + 1) / 2
    compute ul = nexp / 2
    if fname = "complex_expm"
        compute ul = ud * ud
    end-if.

square-len.
    compute ul = ud * ud
    if ul < 1 move 1 to ul end-if.

model-split.
    *> Layout: d, count, h entries, count, jump entries, count, rates, then the rest.
    compute nch = function integer(tok(2))
    compute pj = 3 + 2 * nch
    compute cj = function integer(tok(pj))
    compute pr = pj + 1 + 2 * cj
    compute cr = function integer(tok(pr))
    compute prest = pr + 1 + cr
    move nch to uo
    move cj to ur
    move cr to ux
    compute uy = (nin - prest + 1) / 2
    compute ul = nexp / 2.

dispatch-model.
    compute ix = pj + 1
    compute kx = pr + 1
    evaluate fname
    when "lindblad_rhs"
        call "rm_lindblad_lindblad_rhs" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by reference tok(prest) by value uy by reference outv(1) by value ul
            by reference wkv(1) by value wk-len by reference rm-lindblad-error-detail returning rc
    when "liouvillian"
        call "rm_lindblad_liouvillian" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by reference outv(1) by value ul
            by reference wkv(1) by value wk-len by reference rm-lindblad-error-detail returning rc
    when "effective_hamiltonian"
        call "rm_lindblad_effective_hamiltonian" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by reference outv(1) by value ul by reference rm-lindblad-error-detail returning rc
    when "steady_state"
        call "rm_lindblad_steady_state" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by reference outv(1) by value ul
            by reference wkv(1) by value wk-len by reference rm-lindblad-error-detail returning rc
    when "propagator"
        call "rm_lindblad_propagator" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by value tok(prest) by reference outv(1) by value ul
            by reference wkv(1) by value wk-len by reference rm-lindblad-error-detail returning rc
    when "evolve_exact"
        compute uw = function integer(tok(prest))
        compute kx = prest + 1 + 2 * uw
        compute ix = pr + 1
        compute uy = pj + 1
        call "rm_lindblad_evolve_exact" using by value ud by reference tok(3)
            by value uo by reference tok(uy) by value ur by reference tok(ix) by value ux
            by reference tok(prest + 1) by value uw by value tok(kx)
            by reference outv(1) by value ul
            by reference wkv(1) by value wk-len by reference rm-lindblad-error-detail returning rc
    when "no_jump_evolve"
        compute uw = function integer(tok(prest))
        compute kx = prest + 1 + 2 * uw
        compute ix = pr + 1
        compute uy = pj + 1
        compute ul = (nexp - 1) / 2
        call "rm_lindblad_no_jump_evolve" using by value ud by reference tok(3)
            by value uo by reference tok(uy) by value ur by reference tok(ix) by value ux
            by reference tok(prest + 1) by value uw by value tok(kx)
            by reference outv(2) by value ul
            by reference wkv(1) by value wk-len by reference outv(1)
            by reference rm-lindblad-error-detail returning rc
    when "jump_probabilities"
        compute ul = nexp - 1
        compute ix = pj + 1
        call "rm_lindblad_jump_probabilities" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by reference tok(prest) by value uy by reference outv(2) by value ul
            by reference outv(1) by reference rm-lindblad-error-detail returning rc
    when "apply_jump"
        compute uw = function integer(tok(prest))
        compute ix = pj + 1
        compute uy = (nin - prest) / 2
        compute ul = nexp / 2
        call "rm_lindblad_apply_jump" using by value ud by reference tok(3)
            by value uo by reference tok(ix) by value ur by reference tok(kx) by value ux
            by value uw by reference tok(prest + 1) by value uy
            by reference outv(1) by value ul by reference rm-lindblad-error-detail returning rc
    end-evaluate.

verify.
    inspect rm-detail-field replacing all x"00" by space
    if st = 0
        if rc not = 0
            display "FAIL " fname " " fcase ": status " rc " expected 0"
            add 1 to fails
            exit paragraph
        end-if
        perform varying ix from 1 by 1 until ix > nexp
            if outby(ix) not = expby(ix)
                display "FAIL " fname " " fcase ": output " ix " differs"
                add 1 to fails
                exit paragraph
            end-if
        end-perform
    else
        if rc not = st
            display "FAIL " fname " " fcase ": status " rc " expected " st
            add 1 to fails
        else
            if f8 not = "-" and function trim(rm-detail-field) not = function trim(f8)
                display "FAIL " fname " " fcase ": field " function trim(rm-detail-field)
                    " expected " function trim(f8)
                add 1 to fails
            end-if
        end-if
    end-if.
