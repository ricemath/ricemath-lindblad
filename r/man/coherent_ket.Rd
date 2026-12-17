\name{coherent_ket}
\alias{coherent_ket}
\title{coherent_ket}
\description{Builds the state of a mode that acts most like a classical wave. Use it as a start state.}
\usage{
coherent_ket(d, alpha, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{alpha}{complex amplitude of the coherent state, no unit}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a state vector of d complex numbers}
