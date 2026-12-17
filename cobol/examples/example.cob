*> Purity of a two-level state with the populations 0.75 and 0.25.
identification division.
program-id. example.
data division.
working-storage section.
copy RMLSTAT.
copy RMLDETL.
01 rho.
   05 rho-e occurs 4.
      10 rho-re usage comp-2.
      10 rho-im usage comp-2.
01 purity usage comp-2.
01 pd binary-double unsigned value 2.
01 pn binary-double unsigned value 4.
01 rc binary-long.
01 shown pic 9.999999.
procedure division.
main.
    move 0 to rho-im(1) rho-re(2) rho-im(2) rho-re(3) rho-im(3) rho-im(4)
    move 0.75 to rho-re(1)
    move 0.25 to rho-re(4)
    call "rm_lindblad_purity_of" using by value pd by reference rho
        by value pn by reference purity by reference rm-lindblad-error-detail returning rc
    if rc not = RM-LINDBLAD-OK
        display "error code " rc ": " function trim(rm-detail-field) ": "
            function trim(rm-detail-reason)
        move 1 to return-code
        stop run
    end-if
    move purity to shown
    display "purity " shown
    stop run.
