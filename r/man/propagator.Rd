\name{propagator}
\alias{propagator}
\title{propagator}
\description{Builds the matrix that moves any state forward by a time t. Use it when you move many states by the same time.}
\usage{
propagator(h, jumps, rates, t, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{t}{time, in the time unit of the rates, at least 0}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix of d*d rows and d*d columns, no unit}
