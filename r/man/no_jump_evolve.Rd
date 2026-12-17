\name{no_jump_evolve}
\alias{no_jump_evolve}
\title{no_jump_evolve}
\description{Tells you how a state evolves while no jump happens, and how likely that is.}
\usage{
no_jump_evolve(h, jumps, rates, psi, t, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{psi}{state vector of d complex numbers, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a list: psi, the state vector, and survival, the chance of no jump}
