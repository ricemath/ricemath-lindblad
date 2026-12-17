\name{create}
\alias{create}
\title{create}
\description{Builds the matrix that adds one quantum to a mode. Use it with destroy to build drive terms.}
\usage{
create(d, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
