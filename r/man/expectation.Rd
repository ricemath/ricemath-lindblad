\name{expectation}
\alias{expectation}
\title{expectation}
\description{Tells you the average value that a measurement gives on a state. Use it to read out a number such as the mean energy.}
\usage{
expectation(op, rho, d = nrow(op), single = FALSE)
}
\arguments{
\item{op}{measured quantity, matrix of d rows and d columns, in its own unit}
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one complex number, in the unit of op}
