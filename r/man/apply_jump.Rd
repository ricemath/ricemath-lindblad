\name{apply_jump}
\alias{apply_jump}
\title{apply_jump}
\description{Gives the state right after one loss channel fired.}
\usage{
apply_jump(h, jumps, rates, which, psi, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{which}{number of the jump matrix, counted from 0}
\item{psi}{state vector of d complex numbers, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{the state vector after the jump}
