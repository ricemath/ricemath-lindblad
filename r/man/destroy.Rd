\name{destroy}
\alias{destroy}
\title{destroy}
\description{Builds the matrix that removes one quantum from a mode. Use it as a loss channel or to build other operators.}
\usage{
destroy(d, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
