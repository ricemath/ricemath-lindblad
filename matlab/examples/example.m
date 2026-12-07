% EXAMPLE Call five modules of ricemath.lindblad and show one error.
% Usage: example; inputs: none; output: fixed text on the console.
% Errors: none; the failing call returns its detail in the second output.
% Copyright (c) 2026 Kevin J. Rice
d = 3;
fprintf('version %s\n', ricemath.lindblad.version());
sz = ricemath.lindblad.spin_z(2, zeros(2));
fprintf('spin_z diagonal %.12g %.12g\n', real(sz(1, 1)), real(sz(2, 2)));
rho = ricemath.lindblad.thermal_state(d, 0.5, zeros(d));
fprintf('thermal trace %.12g\n', real(ricemath.lindblad.trace_of(d, rho)));
fprintf('thermal purity %.12g\n', real(ricemath.lindblad.purity_of(d, rho)));
rho0 = [0, 0; 0, 1];
rho1 = ricemath.lindblad.qubit_relaxation(1, 0, 0, rho0, 1, zeros(2));
fprintf('excited population after t=1: %.12g\n', real(rho1(2, 2)));
[value, fault] = ricemath.lindblad.destroy(0, zeros(1));
fprintf('error: %s (%s), empty value %d\n', fault.message, fault.kind_name, isempty(value));
