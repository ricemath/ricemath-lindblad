# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package does not use cgo.

## Install from the module proxy

```sh
go get ricemath.com/lindblad@latest
```

For a fixed version, use `@v0.1.1`:

```sh
go get ricemath.com/lindblad@v0.1.1
```

Import the package:

```go
import "ricemath.com/lindblad"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/lindblad"
)

func main() { fmt.Println(lindblad.Version) }
```

Run it with `go run .`. It prints the version.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-lindblad
cd ricemath-lindblad/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

If the folder `cgo` exists in go/, it holds a package that needs a C compiler. Build it with the tag `ricemath_capi`. At this version, no such folder exists.
