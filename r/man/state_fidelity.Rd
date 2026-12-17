\name{state_fidelity}
\alias{state_fidelity}
\title{state_fidelity}
\description{Tells you how close two states are. 1 means equal; 0 means fully different.}
\usage{
state_fidelity(rho, sigma, d = nrow(rho), single = FALSE)
}
\arguments{
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{sigma}{second state, matrix of d rows and d columns, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one number from 0 to 1}
