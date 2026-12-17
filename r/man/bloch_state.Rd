\name{bloch_state}
\alias{bloch_state}
\title{bloch_state}
\description{Turns three ball coordinates into a qubit state. It is the reverse of bloch_vector.}
\usage{
bloch_state(x, y, z, single = FALSE)
}
\arguments{
\item{x}{first Bloch component, no unit}
\item{y}{second Bloch component, no unit}
\item{z}{third Bloch component, no unit}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
