package nc

// The in-memory hot path of the fraud-velocity benchmark (fraud-velocity-design.md §1.2): the
// pipeline over records held in memory, with counting sinks and no barrier, so a run reads no
// file, writes no file and commits nothing.

import (
	"os"
	"path/filepath"
	"strconv"
	"syscall"
	"testing"
	"unsafe"
)

// rawNanos reads CLOCK_MONOTONIC_RAW, which clock adjustments (NTP slewing, adjtimex tick changes)
// do not touch, unlike the monotonic clock behind time.Now.
func rawNanos() int64 {
	var ts syscall.Timespec
	if _, _, e := syscall.RawSyscall(syscall.SYS_CLOCK_GETTIME, 4 /* CLOCK_MONOTONIC_RAW */, uintptr(unsafe.Pointer(&ts)), 0); e != 0 {
		panic(e)
	}
	return ts.Nano()
}

// BenchmarkHotPath runs the reference fraud chain over the records of NC_HOTPATH_FIXTURE (a file
// of 128-byte records without CHECKPOINTs, ending with END_OF_STREAM) with NC_HOTPATH_SLOTS slots,
// once per partition and iteration, reporting nanoseconds per consumed record and the run's
// counters. Run it as `go test -run '^$' -bench '^BenchmarkHotPath$' -benchtime 1x -count N`.
// @spec NC-GYM-FRAUD-003
func BenchmarkHotPath(b *testing.B) {
	path := os.Getenv("NC_HOTPATH_FIXTURE")
	if path == "" {
		b.Skip("NC_HOTPATH_FIXTURE is not set")
	}
	slots, err := strconv.ParseUint(os.Getenv("NC_HOTPATH_SLOTS"), 10, 64)
	if err != nil {
		b.Fatalf("NC_HOTPATH_SLOTS: %v", err)
	}
	data, err := os.ReadFile(path)
	if err != nil {
		b.Fatal(err)
	}
	recs := make([]WireRecord, len(data)/WireRecordSize)
	copy(unsafe.Slice((*byte)(unsafe.Pointer(&recs[0])), len(recs)*WireRecordSize), data)
	data = nil
	for _, p := range []struct {
		name  string
		parts []int
	}{{"p3", []int{3}}, {"p21", []int{2, 1}}, {"p111", []int{1, 1, 1}}} {
		b.Run(p.name, func(b *testing.B) {
			for i := 0; i < b.N; i++ {
				cfg := Config{Savepoint: filepath.Join(b.TempDir(), "sp"), SlotCount: slots, Profile: 1, Layout: 1,
					Partition: p.parts, BatchSize: 4096, RingCapacity: 1024}
				t0 := rawNanos()
				rep, err := run(cfg, &memSource{recs: recs}, &countSink{}, &countSink{}, fraudChain())
				ns := rawNanos() - t0
				if err != nil {
					b.Fatal(err)
				}
				b.ReportMetric(float64(ns)/float64(rep.RecordsIn), "ns/record")
				b.ReportMetric(float64(ns), "raw-ns")
				b.ReportMetric(float64(rep.RecordsIn), "in")
				b.ReportMetric(float64(rep.RecordsOut), "out")
				b.ReportMetric(float64(rep.RecordsDLQ), "dlq")
				b.ReportMetric(float64(rep.RecordsDropped), "dropped")
				b.ReportMetric(float64(rep.RecordsControl), "control")
			}
		})
	}
}
