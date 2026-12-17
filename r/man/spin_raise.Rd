\name{spin_raise}
\alias{spin_raise}
\title{spin_raise}
\description{Builds the spin matrix that raises the spin value by one step. Use it to build spin_x and spin_y, or as a drive.}
\usage{
spin_raise(d, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
