\name{evolve_exact}
\alias{evolve_exact}
\title{evolve_exact}
\description{Gives the state after a time t, with no step error. Use it for small systems when you want the best answer.}
\usage{
evolve_exact(h, jumps, rates, rho0, t, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{rho0}{start state, matrix of d rows and d columns, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
