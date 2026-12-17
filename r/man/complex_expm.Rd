\name{complex_expm}
\alias{complex_expm}
\title{complex_expm}
\description{Computes e to the power of a matrix times a number. Use it for exact evolution or for your own linear systems.}
\usage{
complex_expm(a, t, d = nrow(a), single = FALSE)
}
\arguments{
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{t}{time, in the time unit of the rates, at least 0}
\item{d}{number of levels, a whole number from 1 to 256}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
