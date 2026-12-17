\name{correlation_series}
\alias{correlation_series}
\title{correlation_series}
\description{Does the same for many equally spaced delays. Use it to draw a whole curve.}
\usage{
correlation_series(h, jumps, rates, a, b, rho, dtau, samples, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{b}{second operator, matrix of d rows and d columns, in its own unit}
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{dtau}{time between samples, in the time unit of the rates, at least 0}
\item{samples}{number of samples, a whole number, at most 65536}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one complex number for each sample}
