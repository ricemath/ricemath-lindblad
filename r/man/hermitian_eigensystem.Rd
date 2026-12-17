\name{hermitian_eigensystem}
\alias{hermitian_eigensystem}
\title{hermitian_eigensystem}
\description{Gives the eigenvalues and the matching eigenvectors of a Hermitian matrix. Use it when you need the directions too.}
\usage{
hermitian_eigensystem(a, d = nrow(a), single = FALSE)
}
\arguments{
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a list: values, smallest first, and vectors, one in each column}
