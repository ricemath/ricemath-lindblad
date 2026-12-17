\name{von_neumann_entropy}
\alias{von_neumann_entropy}
\title{von_neumann_entropy}
\description{Tells you how mixed a state is, in one number. 0 means pure; larger means more mixed.}
\usage{
von_neumann_entropy(rho, d = nrow(rho), single = FALSE)
}
\arguments{
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one number, no unit}
