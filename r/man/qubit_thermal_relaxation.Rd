\name{qubit_thermal_relaxation}
\alias{qubit_thermal_relaxation}
\title{qubit_thermal_relaxation}
\description{Tells you how a qubit in a warm bath moves to heat balance.}
\usage{
qubit_thermal_relaxation(gamma1, nbar, gamma_phi, omega, rho0, t, single = FALSE)
}
\arguments{
\item{gamma1}{decay rate, 1 per unit time, at least 0}
\item{nbar}{mean number of quanta, no unit, at least 0}
\item{gamma_phi}{dephasing rate, 1 per unit time, at least 0}
\item{omega}{angular frequency, rad per unit time}
\item{rho0}{start state, matrix of d rows and d columns, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
