//go:build faultinject

package nc

import (
	"os"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
)

var faultSel struct {
	once  sync.Once
	ok    bool
	point string
	epoch uint64
}

// fault is the crash-harness hook (conformance-design §6.2): when NC_FAULT_POINT names point
// and NC_FAULT_EPOCH equals epoch, the process sends itself SIGKILL.
// @spec NC-LIB-CONF-023
func fault(point string, epoch uint64) {
	faultSel.once.Do(func() {
		p, okP := os.LookupEnv("NC_FAULT_POINT")
		e, err := strconv.ParseUint(strings.TrimSpace(os.Getenv("NC_FAULT_EPOCH")), 10, 64)
		faultSel.ok, faultSel.point, faultSel.epoch = okP && err == nil, p, e
	})
	if faultSel.ok && faultSel.point == point && faultSel.epoch == epoch {
		syscall.Kill(os.Getpid(), syscall.SIGKILL)
		for {
			time.Sleep(time.Second)
		}
	}
}

// faultCLIPanic panics inside the CLI command dispatch when NC_FAULT_POINT is cli_panic, the
// test trigger of the top-level panic report (runtime-design §7).
// @spec NC-LIB-RT-041
func faultCLIPanic() {
	if os.Getenv("NC_FAULT_POINT") == "cli_panic" {
		panic("faultinject point cli_panic")
	}
}
