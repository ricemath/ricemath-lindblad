\name{jump_trajectory}
\alias{jump_trajectory}
\title{jump_trajectory}
\description{Follows one random history of the system up to time t. You give the random numbers.}
\usage{
jump_trajectory(h, jumps, rates, psi0, t, uniforms, d = nrow(h), single = FALSE)
}
\arguments{
\item{h}{energy matrix, Hermitian matrix of d rows and d columns, in rad per unit time}
\item{jumps}{list of jump matrices, each a matrix of d rows and d columns, no unit; list() for none}
\item{rates}{one rate for each jump matrix, 1 per unit time, at least 0}
\item{psi0}{start state vector of d complex numbers, no unit}
\item{t}{time, in the time unit of the rates, at least 0}
\item{uniforms}{random numbers above 0 and below 1, two for each jump}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a list: psi, the state vector at time t, and jumps, their number}
