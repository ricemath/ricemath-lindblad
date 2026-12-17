\name{trace_distance}
\alias{trace_distance}
\title{trace_distance}
\description{Tells you how well you can tell two states apart. 0 means equal; 1 means fully different.}
\usage{
trace_distance(rho, sigma, d = nrow(rho), single = FALSE)
}
\arguments{
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{sigma}{second state, matrix of d rows and d columns, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one number from 0 to 1}
