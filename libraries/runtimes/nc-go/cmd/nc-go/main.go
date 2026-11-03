// Command nc-go is the Go host runtime CLI (runtime-design §7):
//
//	nc-go run --in PATH --out PATH --dlq PATH --savepoint BASE --profile P --layout L --slots N
//	          --operators OPS --partition PART [--batch B] [--ring R] [--stop-at-epoch E] [--verify-ownership]
//	nc-go savepoint verify FILE | export BASE --out FILE | inspect FILE
package main

import (
	"os"
	"os/signal"
	"syscall"

	"nanocrick/nc"
)

// @spec NC-LIB-RT-041
func main() {
	// A write to a pipe with no reader returns EPIPE (an NC-E-IO failure with the JSON line)
	// instead of killing the process (runtime-design §7).
	signal.Ignore(syscall.SIGPIPE)
	os.Exit(nc.Main(os.Args[1:], os.Stdout, os.Stderr))
}
