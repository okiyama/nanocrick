package nc

import (
	"runtime"
	"testing"
)

// memSource serves records from memory.
type memSource struct {
	recs []WireRecord
	pos  uint64
}

func (s *memSource) Pull(buf []WireRecord) (int, error) {
	n := copy(buf, s.recs[s.pos:])
	s.pos += uint64(n)
	return n, nil
}
func (s *memSource) Seek(i uint64) error        { s.pos = i; return nil }
func (s *memSource) LenRecords() (uint64, bool) { return uint64(len(s.recs)), true }

// countSink counts records without keeping them.
type countSink struct{ n uint64 }

func (s *countSink) Push(recs []WireRecord) error { s.n += uint64(len(recs)); return nil }
func (s *countSink) Sync() (uint64, error)        { return s.n, nil }
func (s *countSink) Truncate(n uint64) error      { s.n = n; return nil }
func (s *countSink) LenRecords() (uint64, error)  { return s.n, nil }

// dataStream is n data records of the G1 generator (no barrier), then END_OF_STREAM.
func dataStream(n uint64) []WireRecord {
	c := dgGolden(false, n+10)
	c.recordCount = n
	recs := dgGenerate(c)
	// Drop the final CHECKPOINT so the run commits nothing.
	return append(recs[:len(recs)-2], recs[len(recs)-1])
}

func mallocsOfRun(t *testing.T, recs []WireRecord, partition []int) uint64 {
	t.Helper()
	cfg := Config{Savepoint: t.TempDir() + "/sp", SlotCount: 3000, Profile: ProfileAccount, Layout: LayoutFraudAuth,
		Partition: partition, BatchSize: 64, RingCapacity: 16}
	runtime.GC()
	var a, b runtime.MemStats
	runtime.ReadMemStats(&a)
	rep, err := run(cfg, &memSource{recs: recs}, &countSink{}, &countSink{}, fraudChain())
	runtime.ReadMemStats(&b)
	if err != nil || rep.Stop != StopEndOfStream {
		t.Fatalf("run: %+v %v", rep, err)
	}
	return b.Mallocs - a.Mallocs
}

// Steady-state record processing allocates nothing per record: a run 10x longer performs the
// same number of heap allocations (C2), for every partition.
// @spec NC-LIB-RT-033
func TestRunAllocationsDoNotGrowWithRecords(t *testing.T) {
	small, large := dataStream(20_000), dataStream(200_000)
	for _, p := range partitions {
		mallocsOfRun(t, small, p) // warm the runtime's pools
		s := mallocsOfRun(t, small, p)
		l := mallocsOfRun(t, large, p)
		// 180,000 more records; allow a few allocations of runtime noise, never one per record or batch.
		if l > s+32 {
			t.Errorf("p=%v: %d allocations for 20k records, %d for 200k", p, s, l)
		}
	}
}

// The stage loop (operators of a stage plus the terminal stage) allocates nothing per sub-batch.
// @spec NC-LIB-RT-033
func TestStageLoopAllocatesNothing(t *testing.T) {
	recs := dataStream(5000)
	src := &cycleSource{recs: recs[:len(recs)-1]} // no END_OF_STREAM: the loop never ends
	cfg := Config{Savepoint: t.TempDir() + "/sp", SlotCount: 3000, Profile: ProfileAccount, Layout: LayoutFraudAuth,
		Partition: []int{3}, BatchSize: 64, RingCapacity: 16, VerifyOwnership: false}
	p, err := newPipeline(cfg, src, &countSink{}, &countSink{}, fraudChain())
	if err != nil {
		t.Fatal(err)
	}
	st := p.stages[0]
	for i := 0; i < 200; i++ {
		if _, err := st.step(); err != nil {
			t.Fatal(err)
		}
	}
	n := testing.AllocsPerRun(500, func() {
		if _, err := st.step(); err != nil {
			t.Fatal(err)
		}
	})
	if n != 0 {
		t.Fatalf("%v allocations per sub-batch", n)
	}
}

// cycleSource serves its records over and over.
type cycleSource struct {
	recs []WireRecord
	pos  int
}

func (s *cycleSource) Pull(buf []WireRecord) (int, error) {
	n := copy(buf, s.recs[s.pos:])
	s.pos = (s.pos + n) % len(s.recs)
	return n, nil
}
func (s *cycleSource) Seek(i uint64) error        { s.pos = int(i); return nil }
func (s *cycleSource) LenRecords() (uint64, bool) { return 0, false }
