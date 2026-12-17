\name{purity_of}
\alias{purity_of}
\title{purity_of}
\description{Tells you if a state is pure or mixed. 1 means pure; a lower number means more mixed.}
\usage{
purity_of(rho, d = nrow(rho), single = FALSE)
}
\arguments{
\item{rho}{state (density matrix), matrix of d rows and d columns, no unit}
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{one number, no unit}
