\name{trace_of}
\alias{trace_of}
\title{trace_of}
\description{Tells you the total of the diagonal. Use it to check that a state still has total 1.}
\usage{
trace_of(a, d = nrow(a), single = FALSE)
}
\arguments{
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one complex number}
