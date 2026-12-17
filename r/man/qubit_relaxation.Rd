\name{qubit_relaxation}
\alias{qubit_relaxation}
\title{qubit_relaxation}
\description{Tells you how a free qubit decays and loses its phase over time.}
\usage{
qubit_relaxation(gamma1, gamma_phi, omega, rho0, t, single = FALSE)
}
\arguments{
\item{gamma1}{decay rate, 1 per unit time, at least 0}
\item{gamma_phi}{dephasing rate, 1 per unit time, at least 0}
\item{omega}{angular frequency, rad per unit time}
\item{rho0}{start state, matrix of d rows and d columns, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
