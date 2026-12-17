\name{evolve_rk4_driven}
\alias{evolve_rk4_driven}
\title{evolve_rk4_driven}
\description{Does the same as evolve_rk4, but the energy changes with a cosine drive. Use it for a system under a periodic field.}
\usage{
evolve_rk4_driven(h, jumps, rates, h1, omega, rho0, t, steps, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{h1}{drive matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{omega}{angular frequency, rad per unit time}
\item{rho0}{start state, matrix of d rows and d columns, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{steps}{number of time steps, a whole number}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
