# Install

## Requirements

- The Go version in the `go` line of [go.mod](go.mod).
- No C compiler.

## Install from the module proxy

```sh
go get ricemath.com/uncertain@latest
```

Use a fixed version:

```sh
go get ricemath.com/uncertain@v0.1.1
```

Import the package:

```go
import "ricemath.com/uncertain"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/uncertain"
)

func main() {
	x, _ := uncertain.New(3, 0.4)
	fmt.Println(x.Mul(x).StdDev())
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your application. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-uncertain
cd ricemath-uncertain/go
go test ./...
```

Some tests read files outside go/. They run only in a clone.

## For maintainers

The optional package `ricemath.com/uncertain/cgo` links the C library of this repository. It builds only with the build tag `ricemath_capi`.
