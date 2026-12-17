\name{thermal_state}
\alias{thermal_state}
\title{thermal_state}
\description{Builds the state of a mode in heat balance. Use it as a start state, or to compare with a steady state.}
\usage{
thermal_state(d, nbar, single = FALSE)
}
\arguments{
\item{d}{number of levels, a whole number from 1 to 16}
\item{nbar}{mean number of quanta, no unit, at least 0}
\item{single}{TRUE computes in single precision; FALSE is the default}
}
\value{a matrix}
