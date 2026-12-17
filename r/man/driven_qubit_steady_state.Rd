\name{driven_qubit_steady_state}
\alias{driven_qubit_steady_state}
\title{driven_qubit_steady_state}
\description{Tells you the state that a qubit reaches under a steady drive with loss.}
\usage{
driven_qubit_steady_state(omega_rabi, detuning, gamma1, gamma_phi, single = FALSE)
}
\arguments{
\item{omega_rabi}{drive strength, rad per unit time}
\item{detuning}{drive frequency minus qubit frequency, rad per unit time}
\item{gamma1}{decay rate, 1 per unit time, at least 0}
\item{gamma_phi}{dephasing rate, 1 per unit time, at least 0}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
