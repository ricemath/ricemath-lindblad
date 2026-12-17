\name{bloch_vector}
\alias{bloch_vector}
\title{bloch_vector}
\description{Turns a qubit state into three coordinates on a ball. Use it to draw the state.}
\usage{
bloch_vector(rho, single = FALSE)
}
\arguments{
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{three real numbers x, y, z, no unit}
