\name{normalize_ket}
\alias{normalize_ket}
\title{normalize_ket}
\description{Scales a state vector so its length is 1.}
\usage{
normalize_ket(psi, d = length(psi), single = FALSE)
}
\arguments{
\item{psi}{state vector of d complex numbers, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a list: psi, the vector of length 1, and norm, the old length}
