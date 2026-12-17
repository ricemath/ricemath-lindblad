\name{spin_z}
\alias{spin_z}
\title{spin_z}
\description{Builds the spin matrix for the z direction, for spin j = (d-1)/2. Use it as an energy term in a magnetic field.}
\usage{
spin_z(d, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
