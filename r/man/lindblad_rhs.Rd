\name{lindblad_rhs}
\alias{lindblad_rhs}
\title{lindblad_rhs}
\description{Tells you how fast each entry of a state changes right now. Use it when you write your own time-step loop.}
\usage{
lindblad_rhs(h, jumps, rates, rho, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix: the change of each entry of the state per unit time}
