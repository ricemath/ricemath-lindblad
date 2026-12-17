\name{spin_lower}
\alias{spin_lower}
\title{spin_lower}
\description{Builds the spin matrix that lowers the spin value by one step. Use it as a loss channel for a spin.}
\usage{
spin_lower(d, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
