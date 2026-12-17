# Helpers. The library reads matrices row by row: a matrix is turned into that
# order; a plain vector is taken as already in that order.
.cv <- function(x) {
  if (is.list(x)) x <- unlist(lapply(x, .cv), use.names = FALSE)
  if (is.null(x)) return(complex(0))
  if (is.matrix(x)) x <- t(x)
  as.complex(x)
}

.rv <- function(x) if (is.null(x)) numeric(0) else as.double(x)

.count <- function(x) {
  x <- as.double(x)
  if (length(x) != 1L || !is.finite(x) || x < 0 || x != floor(x) || x > 2^53) {
    stop("d, steps, samples and which must be whole numbers of 0 or more", call. = FALSE)
  }
  x
}

.mat <- function(x, n) matrix(x, n, n, byrow = TRUE)

.run <- function(name, single, d, count, out_len, arrays, reals) {
  if (is.null(d)) {
    stop("d is not set: give the first matrix as a matrix, or give d", call. = FALSE)
  }
  res <- .Call(C_rm_call, name, isTRUE(single), .count(d), as.double(count),
               as.double(out_len), arrays, as.double(reals))
  if (res$code != 0L) {
    kind <- error_kind_name(res$code)
    where <- if (nzchar(res$field)) paste0(" in '", res$field, "'") else ""
    stop(structure(
      class = c("lindblad_error", "error", "condition"),
      list(message = paste0(name, ": ", kind, where, ": ", res$reason), call = NULL,
           code = res$code, kind = kind, field = res$field, reason = res$reason,
           index = res$index)
    ))
  }
  res
}

lindblad_version <- function() .Call(C_rm_version)

error_kind <- function(code) .Call(C_rm_error_kind, as.integer(code))

error_kind_name <- function(code) .Call(C_rm_error_kind_name, as.integer(code))
