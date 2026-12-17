# Replays every row of the repository fixtures, as the native library computed it,
# and asks for equal bits, status and error field. tools/gate.sh writes the rows
# and names the file in RICEMATH_LINDBLAD_RESULTS.

# i integer, r real, z complex, c counted complex, v rest complex, u rest real,
# m model (d, counted h, counted jumps, counted rates).
layouts <- c(
  complex_expm = "icr", lindblad_rhs = "mv", liouvillian = "m", effective_hamiltonian = "m",
  evolve_adaptive = "mcrr", normalize_ket = "iv", jump_probabilities = "mv", apply_jump = "miv",
  expectation = "icv", trace_of = "iv", hermiticity_defect = "iv", purity_of = "iv",
  hermitian_eigenvalues = "iv", von_neumann_entropy = "iv", trace_distance = "icv",
  hermitian_eigensystem = "iv", state_fidelity = "icv", destroy = "i", create = "i",
  number_operator = "i", thermal_state = "ir", coherent_ket = "iz", spin_z = "i",
  spin_raise = "i", spin_lower = "i", spin_x = "i", spin_y = "i", propagator = "mr",
  evolve_exact = "mcr", two_time_correlation = "mcccr", correlation_series = "mcccri",
  evolve_rk4 = "mcri", evolve_rk4_driven = "mcrcri", steady_state = "m", no_jump_evolve = "mcr",
  jump_trajectory = "mcru", qubit_relaxation = "rrrcr", driven_qubit_steady_state = "rrrr",
  qubit_thermal_relaxation = "rrrrcr", bloch_vector = "v", bloch_state = "rrr"
)
scalar_first <- c("evolve_adaptive", "normalize_ket", "jump_probabilities", "no_jump_evolve",
                  "jump_trajectory")

decode <- function(s) {
  if (s == "-") return(numeric(0))
  words <- strsplit(s, ";", fixed = TRUE)[[1]]
  at <- rep(seq(1, 15, 2), length(words)) + rep((seq_along(words) - 1) * 16, each = 8)
  text <- paste(words, collapse = "")
  bytes <- as.raw(strtoi(substring(text, at, at + 1), 16L))
  readBin(bytes, "double", length(words), size = 8, endian = "big")
}

encode <- function(x) {
  if (length(x) == 0) return("-")
  bytes <- matrix(as.character(writeBin(x, raw(), size = 8, endian = "big")), 8)
  paste(apply(bytes, 2, paste, collapse = ""), collapse = ";")
}

arguments <- function(layout, data) {
  position <- 0
  take <- function(n) {
    stopifnot(position + n <= length(data))
    out <- data[position + seq_len(n)]
    position <<- position + n
    out
  }
  pairs <- function(n) {
    a <- take(2 * n)
    complex(real = a[seq(1, by = 2, length.out = n)],
            imaginary = a[seq(2, by = 2, length.out = n)])
  }
  args <- list()
  model_d <- NULL
  for (kind in strsplit(layout, "")[[1]]) {
    rest <- length(data) - position
    if (kind == "m") {
      model_d <- take(1)
      h <- pairs(take(1))
      jumps <- pairs(take(1))
      args <- c(args, list(h, jumps, take(take(1))))
      stopifnot(!is.null(model_d))
    } else {
      value <- switch(kind, i = take(1), r = take(1), u = take(rest), z = pairs(1),
                      c = pairs(take(1)), v = pairs(rest %/% 2))
      args <- c(args, list(value))
    }
  }
  stopifnot(position == length(data))
  list(args = args, d = model_d)
}

flat <- function(x) if (is.matrix(x)) as.vector(t(x)) else x

parts <- function(x) {
  if (is.complex(x)) as.vector(rbind(Re(x), Im(x))) else as.double(x)
}

outputs <- function(name, result) {
  if (name == "hermitian_eigensystem") {
    values <- list(result$values, flat(result$vectors))
  } else if (name %in% scalar_first) {
    scalar <- result[[2]]
    values <- list(scalar, flat(result[[1]]))
  } else {
    values <- list(flat(result))
  }
  unlist(lapply(values, parts))
}

replay <- function(line) {
  cells <- strsplit(line, "\t", fixed = TRUE)[[1]]
  single <- cells[2] == "f32"
  name <- strsplit(cells[4], ":", fixed = TRUE)[[1]][3]
  layout <- layouts[[name]]
  data <- decode(cells[5])
  read <- arguments(layout, data)
  args <- read$args
  d <- read$d
  fun <- getExportedValue("ricemathlindblad", name)
  if (!is.null(d)) {
    args$d <- d
  } else if ("d" %in% names(formals(fun)) && substr(layout, 1, 1) == "i") {
    names(args) <- c("d", character(length(args) - 1))
  }
  args$single <- single
  status <- 0L
  field <- "-"
  actual <- "-"
  tryCatch(
    actual <- encode(outputs(name, do.call(fun, args))),
    lindblad_error = function(e) {
      status <<- e$code
      if (nzchar(e$field)) field <<- e$field
    }
  )
  same <- status == as.integer(cells[7]) && field == cells[8] && actual == cells[6]
  list(name = name, precision = cells[2],
       difference = if (same) NA_character_ else
         sprintf("%s %s: status %d/%s field %s/%s", cells[2], cells[4], status, cells[7],
                 field, cells[8]))
}

test_that("every fixture row gives the same bits, status and field as the C library", {
  path <- Sys.getenv("RICEMATH_LINDBLAD_RESULTS")
  skip_if(path == "", "RICEMATH_LINDBLAD_RESULTS is not set")
  lines <- readLines(path)
  rows <- lines[-length(lines)]
  expect_identical(lines[length(lines)], paste("END", length(rows)))
  results <- lapply(rows, replay)
  differences <- Filter(Negate(is.na), vapply(results, `[[`, "", "difference"))
  expect_identical(head(differences, 10), character(0))
  for (precision in c("f32", "f64")) {
    seen <- vapply(Filter(function(r) r$precision == precision, results), `[[`, "", "name")
    expect_setequal(seen, names(layouts))
  }
})
