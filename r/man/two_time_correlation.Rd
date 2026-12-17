\name{two_time_correlation}
\alias{two_time_correlation}
\title{two_time_correlation}
\description{Tells you how a measurement now relates to a measurement after a delay. Use it for spectra and decay times.}
\usage{
two_time_correlation(h, jumps, rates, a, b, rho, tau, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{b}{second operator, matrix of d rows and d columns, in its own unit}
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{tau}{time lag, in the time unit of the rates, at least 0}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one complex number}
