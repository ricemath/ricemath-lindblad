\name{hermitian_eigenvalues}
\alias{hermitian_eigenvalues}
\title{hermitian_eigenvalues}
\description{Gives the basic energy-like numbers of a Hermitian matrix, smallest first. Use it to see the spectrum.}
\usage{
hermitian_eigenvalues(a, d = nrow(a), single = FALSE)
}
\arguments{
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{d real numbers, smallest first, in the unit of a}
