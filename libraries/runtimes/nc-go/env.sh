# Source from libraries/runtimes/nc-go: offline, self-contained Go build environment.
here=$(cd "$(dirname "${BASH_SOURCE:-$0}")" && pwd)
export GOFLAGS=-mod=mod GOPATH="$here/.gopath" GOCACHE="$here/.gocache" GOTOOLCHAIN=local GOPROXY=off
