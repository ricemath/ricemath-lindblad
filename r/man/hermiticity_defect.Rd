\name{hermiticity_defect}
\alias{hermiticity_defect}
\title{hermiticity_defect}
\description{Tells you how far a matrix is from being Hermitian. Use it to find rounding damage in a state.}
\usage{
hermiticity_defect(a, d = nrow(a), single = FALSE)
}
\arguments{
\item{a}{matrix (for complex_expm its unit is 1 over the unit of t)}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one number, at least 0}
