\name{evolve_adaptive}
\alias{evolve_adaptive}
\title{evolve_adaptive}
\description{Gives the state after a time t, and picks the step size for you to meet an error limit. Use it when you do not know a good step size.}
\usage{
evolve_adaptive(h, jumps, rates, rho0, t, tol, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{rho0}{start state, matrix of d rows and d columns, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{tol}{relative error limit, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a list: rho, the state at time t, and steps, the number of steps}
