# nc-go — the Go host runtime (`nanocrick/nc`)

Package `nc` (this directory) is the Go binding of the ABI copybooks (`abi.go`, layout asserts in
`abi_layout.go`), live state, A/B Merkle savepoints, the stage pipeline and the reference fraud
operators. `cmd/nc-go` is the CLI of `docs/intent/libraries/runtime/runtime-design.md` §7;
`cmd/nc-layout` prints the binding's `fields.txt` listing for the layout check. The design is
runtime LLD §6.2. The module uses the Go standard library only and builds offline.

## Build and test

```sh
cd libraries/runtimes/nc-go
. ./env.sh                       # GOPATH/GOCACHE inside this directory, GOTOOLCHAIN=local, GOPROXY=off
go test ./...                    # unit, golden-matrix, CLI and allocation tests (-short: a smaller matrix)
go build -o bin/nc-go ./cmd/nc-go
go build -tags faultinject -o bin/nc-go-fault ./cmd/nc-go   # crash-harness fault points, cli_panic
```

## Conformance

```sh
cd libraries/conformance/runner
NC_GO_BIN=$PWD/../../runtimes/nc-go/bin/nc-go       cargo run --release -- matrix --runtime nc-go
NC_GO_FAULT_BIN=$PWD/../../runtimes/nc-go/bin/nc-go-fault cargo run --release -- crash
NC_GO_BIN=$PWD/../../runtimes/nc-go/bin/nc-go       cargo run --release -- rss
```

The runner needs `go version` to succeed (`go` on `PATH`). The layout dumper is
`libraries/conformance/layout/dumpers/go.sh FIELDS_TXT`.
