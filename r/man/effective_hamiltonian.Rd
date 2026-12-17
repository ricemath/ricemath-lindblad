\name{effective_hamiltonian}
\alias{effective_hamiltonian}
\title{effective_hamiltonian}
\description{Gives the energy matrix with the losses added as a decay. Use it for quantum jump work.}
\usage{
effective_hamiltonian(h, jumps, rates, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix, in rad per unit time}
