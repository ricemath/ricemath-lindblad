caught <- function(code) tryCatch(code, lindblad_error = function(e) e)

test_that("input that the library rejects gives an R error and R goes on", {
  e <- caught(destroy(0))
  expect_s3_class(e, "lindblad_error")
  expect_identical(e$kind, "invalid_input")
  expect_identical(e$field, "d")
  expect_error(destroy(17), class = "lindblad_error")
  expect_error(destroy(1e9), class = "lindblad_error")
  expect_error(destroy(-1), "whole numbers")
  expect_error(destroy(1.5), "whole numbers")
  expect_error(trace_of(diag(2), d = 3), class = "lindblad_error")
  expect_error(correlation_series(diag(2), list(), numeric(0), diag(2), diag(2), diag(2) / 2,
                                  0.1, 1e6), class = "lindblad_error")
  expect_identical(dim(destroy(2)), c(2L, 2L))
})

test_that("matrices are read by row and written by row", {
  a <- destroy(3)
  expect_equal(a[1, 2], 1 + 0i)
  expect_equal(a[2, 3], sqrt(2) + 0i)
  expect_equal(create(3), Conj(t(a)))
})

test_that("the largest sizes run", {
  expect_identical(dim(liouvillian(number_operator(16), list(destroy(16)), 1)), c(256L, 256L))
  expect_identical(dim(complex_expm(matrix(0i, 256, 256), 1)), c(256L, 256L))
})

test_that("the version and the error kinds come from the library", {
  expect_match(lindblad_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
  code <- caught(destroy(0))$code
  expect_identical(error_kind(code), 1L)
  expect_identical(error_kind_name(code), "invalid_input")
})
