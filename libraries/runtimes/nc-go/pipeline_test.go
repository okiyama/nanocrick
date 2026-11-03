package nc

import (
	"errors"
	"fmt"
	"os"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"
)

// Every Go cell of the conformance matrix, in-process, against the committed golden digests.
// @spec NC-LIB-CONF-021, NC-LIB-RT-011, NC-LIB-RT-012, NC-LIB-RT-013, NC-LIB-RT-014, NC-LIB-RT-016, NC-LIB-RT-017
func TestGoldenMatrix(t *testing.T) {
	fixtures := map[string][]WireRecord{"g1": fixtureG1(), "g2": fixtureG2(), "g3": fixtureG3()}
	batches, rings := []int{1, 7, 4096}, []int{2, 1024}
	if testing.Short() {
		batches, rings = []int{7}, []int{2}
	}
	for _, g := range []string{"g1", "g2", "g3"} {
		want := golden(t, g)
		d := newCell(t, fixtures[g])
		for _, p := range partitions {
			for _, b := range batches {
				for _, r := range rings {
					for _, v := range []bool{false, true} {
						name := fmt.Sprintf("%s p=%v b=%d r=%d v=%v", g, p, b, r, v)
						for _, f := range []string{"egress.bin", "dlq.bin", "sp.a", "sp.b", "export.bin"} {
							os.Remove(d.p(f))
						}
						rep, err := Run(d.config(p, b, r, v), fraudChain())
						if err != nil {
							t.Fatalf("%s: %v", name, err)
						}
						if rep.Stop != StopEndOfStream || rep.RecordsIn != 10_001 || rep.EpochsCommitted != 4 || rep.LastEpoch != 4 {
							t.Fatalf("%s: report %+v", name, rep)
						}
						// C8: every consumed record is counted once.
						if rep.RecordsIn != rep.RecordsOut+rep.RecordsDLQ+rep.RecordsDropped+rep.RecordsControl {
							t.Fatalf("%s: counters %+v", name, rep)
						}
						if got := d.digests(t); got != want {
							t.Fatalf("%s: digests %+v, want %+v", name, got, want)
						}
					}
				}
			}
		}
	}
}

// goroutineID is the calling goroutine's id, read from its stack header.
func goroutineID() uint64 {
	var b [64]byte
	f := strings.Fields(string(b[:runtime.Stack(b[:], false)]))
	id, _ := strconv.ParseUint(f[1], 10, 64)
	return id
}

// Each stage runs on its own goroutine, observed from inside the stage, and adjacent stages are
// joined by one ring of the configured capacity.
// @spec NC-LIB-RT-010
func TestStagesAreGoroutinesJoinedByRings(t *testing.T) {
	g := fixtureG1()
	self := goroutineID()
	for _, p := range partitions {
		for _, r := range []int{2, 1024} {
			pl, err := newPipeline(memConfig(t.TempDir(), p, 7, r), &memSource{recs: g}, &countSink{}, &countSink{}, fraudChain())
			if err != nil {
				t.Fatal(err)
			}
			var mu sync.Mutex
			ids := map[int]uint64{}
			pl.onStageStart = func(stage int) {
				mu.Lock()
				ids[stage] = goroutineID()
				mu.Unlock()
			}
			if rep, err := pl.execute(); err != nil || rep.Stop != StopEndOfStream {
				t.Fatalf("p=%v r=%d: %+v %v", p, r, rep, err)
			}
			seen := map[uint64]bool{self: true}
			for i := range p {
				id, ok := ids[i]
				if !ok || seen[id] {
					t.Errorf("p=%v r=%d: stage %d ran on goroutine %d (ok=%v), already seen %v", p, r, i, id, ok, seen)
				}
				seen[id] = true
			}
			for i := 1; i < len(p); i++ {
				a, b := pl.stages[i-1], pl.stages[i]
				if a.out == nil || a.out != b.inRing || cap(b.inRing) != r {
					t.Errorf("p=%v r=%d: ring %d", p, r, i)
				}
			}
			if len(ids) != len(p) || pl.stages[len(p)-1].out != nil || pl.stages[0].inRing != nil {
				t.Errorf("p=%v r=%d: %d stages, %v", p, r, len(ids), ids)
			}
		}
	}
}

// --stop-at-epoch stops after the commit; a restart continues to the uninterrupted bytes, even
// with garbage past the committed sink offsets.
// @spec NC-LIB-RT-023, NC-LIB-STATE-030, NC-LIB-STATE-035, NC-LIB-STATE-036, NC-LIB-STATE-037, NC-LIB-STATE-039, NC-LIB-STATE-043
func TestStopAtEpochThenRestore(t *testing.T) {
	want := golden(t, "g3")
	for _, p := range partitions {
		d := newCell(t, fixtureG3())
		cfg := d.config(p, 7, 2, false)
		cfg.StopAtEpoch = 2
		rep, err := Run(cfg, fraudChain())
		if err != nil || rep.Stop != StopAtEpoch || rep.LastEpoch != 2 || rep.EpochsCommitted != 2 || rep.RecordsIn != 5000 {
			t.Fatalf("p=%v stop: %+v %v", p, rep, err)
		}
		for _, f := range []string{"egress.bin", "dlq.bin"} {
			fh, _ := os.OpenFile(d.p(f), os.O_APPEND|os.O_WRONLY, 0)
			fh.Write(make([]byte, 128*3+40))
			fh.Close()
		}
		os.WriteFile(d.p("sp.a.tmp"), []byte("stale"), 0o644)
		rep, err = Run(d.config(p, 4096, 1024, false), fraudChain())
		if err != nil || rep.Stop != StopEndOfStream || rep.RecordsIn != 5001 || rep.EpochsCommitted != 2 || rep.LastEpoch != 4 {
			t.Fatalf("p=%v resume: %+v %v", p, rep, err)
		}
		if _, err := os.Stat(d.p("sp.a.tmp")); !os.IsNotExist(err) {
			t.Fatal("stale tmp kept")
		}
		if got := d.digests(t); got != want {
			t.Fatalf("p=%v: %+v", p, got)
		}
	}
}

func runErr(t *testing.T, cfg Config, ops []Operator) *Error {
	t.Helper()
	_, err := Run(cfg, ops)
	var ne *Error
	if !errors.As(err, &ne) {
		t.Fatalf("want *Error, got %v", err)
	}
	return ne
}

// @spec NC-LIB-STATE-024, NC-LIB-RT-025, NC-LIB-RT-026
func TestEndOfInputAndTruncation(t *testing.T) {
	g := fixtureG1()
	// Clean EOF without END_OF_STREAM after record 3000 (epoch 1 committed at 2499): no commit at EOF.
	d := newCell(t, g[:3000])
	rep, err := Run(d.config([]int{2, 1}, 7, 2, false), fraudChain())
	if err != nil || rep.Stop != StopEndOfInput || rep.EpochsCommitted != 1 || rep.RecordsIn != 3000 {
		t.Fatalf("eof: %+v %v", rep, err)
	}
	if _, err := os.Stat(d.p("sp.b")); !os.IsNotExist(err) {
		t.Fatal("committed at EOF")
	}
	// Bytes after END_OF_STREAM are never read.
	d = newCell(t, append(append([]WireRecord{}, g[:2500]...), g[10000], g[2501]))
	rep, err = Run(d.config([]int{3}, 4096, 2, false), fraudChain())
	if err != nil || rep.Stop != StopEndOfStream || rep.RecordsIn != 2501 {
		t.Fatalf("eos: %+v %v", rep, err)
	}
	// A partial trailing record: every complete record (and its barrier) first, then 65.
	for _, b := range []int{1, 7, 4096} {
		d = newCell(t, g[:2600])
		f, _ := os.OpenFile(d.p("in.bin"), os.O_APPEND|os.O_WRONLY, 0)
		f.Write(make([]byte, 50))
		f.Close()
		e := runErr(t, d.config([]int{1, 1, 1}, b, 2, false), fraudChain())
		if e.Code != "NC-E-INPUT-TRUNCATED" || e.ExitCode != 65 || e.Report == nil || e.Report.EpochsCommitted != 1 || e.Report.RecordsIn != 2600 {
			t.Fatalf("b=%d truncated: %+v %+v", b, e, e.Report)
		}
	}
}

// @spec NC-LIB-STATE-031, NC-LIB-STATE-032, NC-LIB-STATE-033, NC-LIB-STATE-034, NC-LIB-STATE-036, NC-LIB-STATE-037, NC-LIB-STATE-044
func TestRestoreFailures(t *testing.T) {
	g := fixtureG1()
	d := newCell(t, g)
	if _, err := Run(d.config([]int{3}, 4096, 1024, false), fraudChain()); err != nil {
		t.Fatal(err)
	}
	a, _ := os.ReadFile(d.p("sp.a"))
	b, _ := os.ReadFile(d.p("sp.b"))
	eg, _ := os.ReadFile(d.p("egress.bin"))
	reset := func() {
		os.WriteFile(d.p("sp.a"), a, 0o644)
		os.WriteFile(d.p("sp.b"), b, 0o644)
		os.WriteFile(d.p("egress.bin"), eg, 0o644)
	}
	check := func(what, code string, exit int, cfg Config) {
		t.Helper()
		e := runErr(t, cfg, fraudChain())
		if e.Code != code || e.ExitCode != exit {
			t.Errorf("%s: %s %d (%s)", what, e.Code, e.ExitCode, e.Detail)
		}
		reset()
	}
	cfg := d.config([]int{3}, 4096, 1024, false)
	os.WriteFile(d.p("sp.a"), make([]byte, 8192), 0o644)
	os.WriteFile(d.p("sp.b"), []byte("x"), 0o644)
	check("both invalid", "NC-E-SAVEPOINT-INVALID", 65, cfg)
	os.WriteFile(d.p("sp.a"), b, 0o644)
	check("equal epochs", "NC-E-INVARIANT", 70, cfg)
	c2 := cfg
	c2.SlotCount = 3001
	check("slot count", "NC-E-SAVEPOINT-CONFIG", 78, c2)
	writeRecs(t, d.p("short.bin"), g[:9000])
	c3 := cfg
	c3.In = d.p("short.bin")
	check("short ingress", "NC-E-INPUT-MISMATCH", 65, c3)
	g2 := append([]WireRecord{}, g...)
	g2[9999].SequenceID = 5
	writeRecs(t, d.p("other.bin"), g2)
	c3.In = d.p("other.bin")
	check("barrier mismatch", "NC-E-INPUT-MISMATCH", 65, c3)
	os.Truncate(d.p("egress.bin"), 0)
	check("sink short", "NC-E-SINK-SHORT", 65, cfg)
	c4 := cfg
	c4.Out = d.p("missing/egress.bin")
	check("sink parent", "NC-E-IO", 74, c4)
	c5 := cfg
	c5.StopAtEpoch = 4
	check("stop-at-epoch <= restored", "NC-E-USAGE", 64, c5)
}

// @spec NC-LIB-RT-001, NC-LIB-RT-003, NC-LIB-RT-004, NC-LIB-ABI-051, NC-LIB-ABI-052
func TestBuildChecks(t *testing.T) {
	d := newCell(t, fixtureG1())
	cfg := d.config([]int{3}, 4096, 1024, false)
	bad := func(what, code string, c Config, ops []Operator) {
		t.Helper()
		e := runErr(t, c, ops)
		if e.Code != code {
			t.Errorf("%s: %s (%s)", what, e.Code, e.Detail)
		}
		if _, err := os.Stat(d.p("egress.bin")); !os.IsNotExist(err) {
			t.Errorf("%s: sink created", what)
		}
	}
	c := cfg
	c.Partition = []int{2, 2}
	bad("partition sum", "NC-E-PARTITION", c, fraudChain())
	c.Partition = []int{3, 0}
	bad("partition zero", "NC-E-PARTITION", c, fraudChain())
	bad("ownership", "NC-E-OWNERSHIP-OVERLAP", d.config([]int{2}, 1, 2, false), []Operator{FraudSpend(), FraudSpend()})
	bad("abi", "NC-E-ABI-MISMATCH", cfg, []Operator{FraudSpend(), FraudVelocity(), &testOp{inner: FraudGeo(), abi: 2}})
	c = cfg
	c.Profile = ProfileEntity
	bad("profile", "NC-E-PROFILE-MISMATCH", c, fraudChain())
	for _, u := range []func(*Config){
		func(c *Config) { c.SlotCount = 0 }, func(c *Config) { c.SlotCount = 1<<32 + 1 }, func(c *Config) { c.BatchSize = 0 },
		func(c *Config) { c.BatchSize = 1<<20 + 1 }, func(c *Config) { c.RingCapacity = 3 }, func(c *Config) { c.RingCapacity = 1 << 21 },
		func(c *Config) { c.RingCapacity = 0 },
	} {
		c := cfg
		u(&c)
		bad("usage", "NC-E-USAGE", c, fraudChain())
	}
}

// testOp wraps a fraud operator and misbehaves at one record (sequence_id == at).
type testOp struct {
	inner   Operator
	abi     uint32
	at      uint64
	verdict int // >= 0: returned instead of the real verdict
	write   int // >= 0: slot byte written before returning
	panics  bool
	// clobber: at a record it had to skip (incoming verdict not Pass), set its verdict to Pass.
	clobber bool
	// ret: at the batch holding the record, return m = 0 (retZero) or m = len(recs)+1 (retOver).
	ret int
}

const (
	retZero = 1
	retOver = 2
)

func (o *testOp) Info() OpInfo {
	i := o.inner.Info()
	if o.abi != 0 {
		i.ABIVersion = o.abi
	}
	return i
}

func (o *testOp) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
		if recs[i].SequenceID == o.at && o.ret != 0 {
			if o.ret == retZero {
				return 0
			}
			return len(recs) + 1
		}
		if recs[i].SequenceID == o.at && o.clobber && v[i] != Pass {
			v[i] = Pass
			continue
		}
		if recs[i].SequenceID == o.at && (ctx.OpIndex == 0 || v[i] == Pass) {
			if o.panics {
				panic("operator panic")
			}
			if o.write >= 0 {
				st.slotBytes(recs[i].DomainID)[o.write] ^= 0x5A
			}
			if o.verdict >= 0 {
				v[i] = Verdict(o.verdict)
				return i + 1
			}
		}
		m := o.inner.ApplyBatch(ctx, recs[i:i+1], st, v[i:i+1])
		if m != 1 {
			panic("inner")
		}
		if v[i] == Reject {
			return i + 1
		}
	}
	return len(recs)
}

// Misbehaving operators halt with exit 70, no DLQ record and no commit.
// @spec NC-LIB-ABI-053, NC-LIB-ABI-054, NC-LIB-ABI-059, NC-LIB-ABI-060, NC-LIB-ABI-062, NC-LIB-RT-013
func TestMisbehavingOperatorsHalt(t *testing.T) {
	g := fixtureG1()
	at := g[10].SequenceID
	mk := func(k int, o testOp) []Operator {
		ops := fraudChain()
		o.inner, o.at = ops[k], at
		ops[k] = &o
		return ops
	}
	type tc struct {
		name, code, violation string
		k                     int
		op                    testOp
		parts                 [][]int
		verify                bool
	}
	cases := []tc{
		{"bad verdict 4", "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 1, testOp{verdict: 4, write: -1}, partitions, false},
		{"bad verdict 255", "NC-E-OPERATOR-PROTOCOL", "bad_verdict", 2, testOp{verdict: 255, write: -1}, partitions, false},
		{"reject at k>0", "NC-E-OPERATOR-PROTOCOL", "misplaced_reject", 1, testOp{verdict: 3, write: -1}, partitions, false},
		{"emit not last", "NC-E-OPERATOR-PROTOCOL", "misplaced_emit", 0, testOp{verdict: 1, write: -1}, partitions, false},
		{"panic", "NC-E-OPERATOR-TRAP", "panic", 1, testOp{verdict: -1, write: -1, panics: true}, partitions, false},
		{"ownership", "NC-E-OPERATOR-PROTOCOL", "ownership", 1, testOp{verdict: -1, write: 40}, [][]int{{3}}, true},
		{"write before reject", "NC-E-OPERATOR-PROTOCOL", "write_before_reject", 0, testOp{verdict: 3, write: 0}, [][]int{{3}}, true},
	}
	for _, c := range cases {
		for _, p := range c.parts {
			for _, b := range []int{1, 7, 4096} {
				d := newCell(t, g)
				e := runErr(t, d.config(p, b, 2, c.verify), mk(c.k, c.op))
				// A panic names the first record of the panicking ApplyBatch call (runtime-design
				// §6.2), which is the faulting record itself when the call holds one record.
				seqOK := e.SequenceID == at
				if c.violation == "panic" && b > 1 {
					seqOK = e.SequenceID <= at && e.SequenceID+uint64(b) > at
				}
				if e.Code != c.code || e.ExitCode != 70 || e.Violation != c.violation || !e.HasOp || e.OpIndex != uint32(c.k) || !seqOK {
					t.Errorf("%s p=%v b=%d: %+v", c.name, p, b, e)
					continue
				}
				if fi, err := os.Stat(d.p("dlq.bin")); err != nil || fi.Size() != 0 {
					t.Errorf("%s p=%v: DLQ written", c.name, p)
				}
				if _, err := os.Stat(d.p("sp.a")); !os.IsNotExist(err) {
					t.Errorf("%s p=%v: committed", c.name, p)
				}
				// Data records 0..10 of G1 have sequence_id = index + 1, so records_in = sequence_id.
				if e.Report == nil || e.Report.RecordsIn != e.SequenceID {
					t.Errorf("%s p=%v: report %+v", c.name, p, e.Report)
				}
			}
		}
	}
}

// tickStream is G1, or G1 generated without CRCs, with valid TICKs (CRC present exactly when crc)
// in place of the data records at indices 10, 2600 and 5000.
func tickStream(crc bool) []WireRecord {
	c := dgGolden(false, 2500)
	c.crc = crc
	g := dgGenerate(c)
	for _, i := range []int{10, 2600, 5000} {
		g[i] = dgControl(StatusTick, uint64(1000+i), g[i].TimestampNs, crc)
	}
	return g
}

// failingSource serves its records up to index after, then fails every Pull with an I/O error.
type failingSource struct {
	memSource
	after uint64
}

func (s *failingSource) Pull(buf []WireRecord) (int, error) {
	if s.pos >= s.after {
		return 0, newErr("NC-E-IO", "injected read failure at record %d", s.pos)
	}
	if uint64(len(buf)) > s.after-s.pos {
		buf = buf[:s.after-s.pos]
	}
	return s.memSource.Pull(buf)
}

func memConfig(dir string, partition []int, batch, ring int) Config {
	return Config{Savepoint: dir + "/sp", SlotCount: 3000, Profile: ProfileAccount, Layout: LayoutFraudAuth,
		Partition: partition, BatchSize: batch, RingCapacity: ring}
}

// When operators in several stages fault, each stage first finishes the records handed to it
// that precede the earliest upstream fault, and the fault with the smallest ingress index is
// reported with records_in following it: op 1 at sequence_id 10 (index 9) beats op 0 at
// sequence_id 400 on every run, and beats a later source I/O error (which alone exits 74), so
// the exit code cannot vary either.
// @spec NC-LIB-ABI-054, NC-LIB-ABI-062, NC-LIB-RT-041
func TestEarliestFaultAcrossStagesIsReported(t *testing.T) {
	g := fixtureG1()
	dir := t.TempDir()
	n := 200
	if testing.Short() {
		n = 40
	}
	check := func(what string, i int, err error) {
		t.Helper()
		var e *Error
		if !errors.As(err, &e) || e.Code != "NC-E-OPERATOR-PROTOCOL" || e.ExitCode != 70 || e.OpIndex != 1 || e.SequenceID != 10 ||
			e.Violation != "bad_verdict" || e.Report == nil || e.Report.RecordsIn != 10 {
			t.Fatalf("%s run %d: %+v (report %+v)", what, i, err, e.Report)
		}
	}
	for i := 0; i < n; i++ {
		ops := []Operator{&testOp{inner: FraudSpend(), at: 400, verdict: int(Emit), write: -1},
			&testOp{inner: FraudVelocity(), at: 10, verdict: 4, write: -1}, FraudGeo()}
		_, err := run(memConfig(dir, []int{1, 1, 1}, 7, 1024), &memSource{recs: g}, &countSink{}, &countSink{}, ops)
		check("two operator faults", i, err)
	}
	for i := 0; i < n; i++ {
		ops := []Operator{FraudSpend(), &testOp{inner: FraudVelocity(), at: 10, verdict: 4, write: -1}, FraudGeo()}
		_, err := run(memConfig(dir, []int{1, 1, 1}, 7, 1024), &failingSource{memSource: memSource{recs: g}, after: 50},
			&countSink{}, &countSink{}, ops)
		check("source I/O error after a buffered fault", i, err)
	}
	// The I/O error alone is NC-E-IO (74).
	_, err := run(memConfig(dir, []int{1, 1, 1}, 7, 1024), &failingSource{memSource: memSource{recs: g}, after: 50},
		&countSink{}, &countSink{}, fraudChain())
	if e := asError(err); err == nil || e.Code != "NC-E-IO" || e.ExitCode != 74 {
		t.Fatalf("source I/O error alone: %v", err)
	}
}

// goexitOp ends its goroutine with runtime.Goexit at one record.
type goexitOp struct {
	Operator
	at uint64
}

func (o *goexitOp) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
		if recs[i].SequenceID == o.at {
			runtime.Goexit()
		}
	}
	return o.Operator.ApplyBatch(ctx, recs, st, v)
}

// A stage goroutine that ends by runtime.Goexit still closes its ring on the way out, so no
// other stage stays blocked on it; the run halts with NC-E-INVARIANT (exit 70).
// @spec NC-LIB-RT-010, NC-LIB-RT-041
func TestStageEndingByGoexitBlocksNoOtherStage(t *testing.T) {
	g := fixtureG1()
	for k := 0; k < 3; k++ {
		ops := fraudChain()
		ops[k] = &goexitOp{Operator: ops[k], at: 10}
		done := make(chan error, 1)
		go func() {
			_, err := run(memConfig(t.TempDir(), []int{1, 1, 1}, 1, 2), &memSource{recs: g}, &countSink{}, &countSink{}, ops)
			done <- err
		}()
		select {
		case err := <-done:
			if e := asError(err); err == nil || e.Code != "NC-E-INVARIANT" || e.ExitCode != 70 {
				t.Errorf("Goexit in stage %d: %v", k, err)
			}
		case <-time.After(30 * time.Second):
			t.Fatalf("Goexit in stage %d: the run is blocked", k)
		}
	}
}

// --stop-at-epoch E stops at the first committed epoch >= E when the barriers skip E.
// @spec NC-LIB-RT-023
func TestStopAtEpochSkippedByTheBarriers(t *testing.T) {
	g := fixtureG1()
	// Barriers at indices 2499, 4999, 7499, 9999 carry epochs 1, 3, 5, 7.
	for i, e := range map[int]uint64{4999: 3, 7499: 5, 9999: 7} {
		g[i] = dgControl(StatusCheckpoint, e, g[i].TimestampNs, true)
	}
	for _, p := range partitions {
		for _, c := range []struct{ stopAt, last, epochs, in uint64 }{{2, 3, 2, 5000}, {4, 5, 3, 7500}, {7, 7, 4, 10_000}} {
			d := newCell(t, g)
			cfg := d.config(p, 7, 2, false)
			cfg.StopAtEpoch = c.stopAt
			rep, err := Run(cfg, fraudChain())
			if err != nil || rep.Stop != StopAtEpoch || rep.LastEpoch != c.last || rep.EpochsCommitted != c.epochs || rep.RecordsIn != c.in {
				t.Errorf("p=%v --stop-at-epoch %d: %+v %v", p, c.stopAt, rep, err)
			}
		}
	}
}

// --stop-at-epoch E that never commits ends normally at the end of the stream or input.
// @spec NC-LIB-RT-023, NC-LIB-RT-025
func TestStopAtEpochNeverReached(t *testing.T) {
	g := fixtureG1()
	for _, p := range partitions {
		d := newCell(t, g)
		cfg := d.config(p, 7, 2, false)
		cfg.StopAtEpoch = 5
		rep, err := Run(cfg, fraudChain())
		if err != nil || rep.Stop != StopEndOfStream || rep.LastEpoch != 4 || rep.EpochsCommitted != 4 || rep.RecordsIn != 10_001 {
			t.Errorf("p=%v end_of_stream: %+v %v", p, rep, err)
		}
		d = newCell(t, g[:3000])
		cfg = d.config(p, 7, 2, false)
		cfg.StopAtEpoch = 2
		rep, err = Run(cfg, fraudChain())
		if err != nil || rep.Stop != StopEndOfInput || rep.LastEpoch != 1 || rep.EpochsCommitted != 1 || rep.RecordsIn != 3000 {
			t.Errorf("p=%v end_of_input: %+v %v", p, rep, err)
		}
	}
}

// --stop-at-epoch E committed before a truncated tail is reached stops with exit 0.
// @spec NC-LIB-RT-026, NC-LIB-RT-023
func TestStopAtEpochBeforeATruncatedTail(t *testing.T) {
	g := fixtureG1()
	for _, p := range partitions {
		for _, b := range []int{1, 7, 4096} {
			d := newCell(t, g[:2600])
			f, _ := os.OpenFile(d.p("in.bin"), os.O_APPEND|os.O_WRONLY, 0)
			f.Write(make([]byte, 50))
			f.Close()
			cfg := d.config(p, b, 2, false)
			cfg.StopAtEpoch = 1
			rep, err := Run(cfg, fraudChain())
			if err != nil || rep.Stop != StopAtEpoch || rep.LastEpoch != 1 || rep.EpochsCommitted != 1 || rep.RecordsIn != 2500 {
				t.Errorf("p=%v b=%d: %+v %v", p, b, rep, err)
			}
		}
	}
}

// After a restore, last_epoch is the restored epoch on every exit that commits nothing,
// including the error exits after the restore.
// @spec NC-LIB-RT-041, NC-LIB-RT-004
func TestLastEpochAfterARestoreOnEveryExit(t *testing.T) {
	g := fixtureG1()
	d := newCell(t, g)
	if _, err := Run(d.config([]int{3}, 4096, 1024, false), fraudChain()); err != nil {
		t.Fatal(err)
	}
	g2 := append([]WireRecord{}, g...)
	g2[9999].SequenceID = 5
	writeRecs(t, d.p("other.bin"), g2)
	eg, _ := os.ReadFile(d.p("egress.bin"))
	for _, c := range []struct {
		what string
		args []string
		exit int
		code string
	}{
		{"stop-at-epoch at the restored epoch", d.args("3", "--stop-at-epoch", "4"), 64, "NC-E-USAGE"},
		{"stop-at-epoch below the restored epoch", d.args("1,1,1", "--stop-at-epoch", "2"), 64, "NC-E-USAGE"},
		{"input mismatch", set(d.args("3"), "--in", d.p("other.bin")), 65, "NC-E-INPUT-MISMATCH"},
		{"sink short", d.args("2,1"), 65, "NC-E-SINK-SHORT"},
		{"clean end", d.args("3"), 0, "NC-OK"},
	} {
		if c.code == "NC-E-SINK-SHORT" {
			os.Truncate(d.p("egress.bin"), 0)
		}
		code, line, _ := cli(c.args)
		if code != c.exit || jsonCode(line) != c.code || !strings.Contains(line, `"epochs_committed":0,"last_epoch":4,`) {
			t.Errorf("%s: %d %s", c.what, code, line)
		}
		os.WriteFile(d.p("egress.bin"), eg, 0o644)
	}
}

// tickGuard fails the run if its operator is ever handed a TICK.
type tickGuard struct{ Operator }

func (o tickGuard) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
		if recs[i].StatusFlag == StatusTick {
			panic("an operator was handed a TICK")
		}
	}
	return o.Operator.ApplyBatch(ctx, recs, st, v)
}

// A valid TICK, with or without CRC, is counted in records_in and records_control and reaches no
// operator, egress or DLQ. The digests are nc-rust's (`nc-rust run ... --batch 7 --ring 2`
// and `savepoint export`) on the same two streams, for partitions 3 and 1,1,1.
// @spec NC-LIB-RT-024
func TestValidTicksMatchNcRust(t *testing.T) {
	want := map[bool]digests{
		true: {"f23a708b19fe45c60ecc333ea7cab663048e608df5047b21a67ed0a8f6821022",
			"2297db320326119c6c7f1b582dfb2c36b4a74508f25005a35a43d10601323ce3",
			"d301c4f859ee2fc96b9557c0932063805180de36a54756c5ee45f859f84d08f0"},
		false: {"de5a0f9e34e1e89c176dd3c90590eb975ee1c57c1a5b0522581ce07e9e547e49",
			"dcfdc246371fa7ecaa8c33c6bafd5334d5222fcb143d86339b004319d2bf041f",
			"d301c4f859ee2fc96b9557c0932063805180de36a54756c5ee45f859f84d08f0"},
	}
	// nc-rust's stop line: records_in 10001, out 54, dlq 10, dropped 9929, control 8 (3 TICKs,
	// 4 CHECKPOINTs, END_OF_STREAM), epochs_committed 4, last_epoch 4, end_of_stream.
	wantRep := RunReport{RecordsIn: 10_001, RecordsOut: 54, RecordsDLQ: 10, RecordsDropped: 9929, RecordsControl: 8,
		EpochsCommitted: 4, LastEpoch: 4, Stop: StopEndOfStream}
	for _, crc := range []bool{true, false} {
		d := newCell(t, tickStream(crc))
		for _, p := range [][]int{{3}, {1, 1, 1}} {
			for _, b := range []int{1, 7, 4096} {
				for _, f := range []string{"egress.bin", "dlq.bin", "sp.a", "sp.b", "export.bin"} {
					os.Remove(d.p(f))
				}
				ops := fraudChain()
				for k := range ops {
					ops[k] = tickGuard{ops[k]}
				}
				rep, err := Run(d.config(p, b, 2, false), ops)
				if err != nil || rep != wantRep {
					t.Fatalf("crc=%v p=%v b=%d: %+v %v", crc, p, b, rep, err)
				}
				if got := d.digests(t); got != want[crc] {
					t.Fatalf("crc=%v p=%v b=%d: digests %+v", crc, p, b, got)
				}
			}
		}
	}
}

// The host checks the extent an operator returns: a changed verdict on a record it had to skip,
// m == 0 and m > n are each a protocol violation (bad_verdict).
// @spec NC-LIB-ABI-054, NC-LIB-ABI-055
func TestHostChecksSkippedVerdictsAndTheReturnedExtent(t *testing.T) {
	g := fixtureG1()
	at := g[10].SequenceID
	cases := []struct {
		name  string
		ops   func() []Operator
		parts [][]int
	}{
		// op 0 drops the record and op 1, in the same stage, overwrites its verdict.
		{"skipped verdict changed", func() []Operator {
			return []Operator{&testOp{inner: FraudSpend(), at: at, verdict: int(Drop), write: -1},
				&testOp{inner: FraudVelocity(), at: at, verdict: -1, write: -1, clobber: true}, FraudGeo()}
		}, [][]int{{3}, {2, 1}}},
		{"m == 0", func() []Operator {
			return []Operator{FraudSpend(), &testOp{inner: FraudVelocity(), at: at, verdict: -1, write: -1, ret: retZero}, FraudGeo()}
		}, partitions},
		{"m > n", func() []Operator {
			return []Operator{FraudSpend(), &testOp{inner: FraudVelocity(), at: at, verdict: -1, write: -1, ret: retOver}, FraudGeo()}
		}, partitions},
	}
	for _, c := range cases {
		for _, p := range c.parts {
			for _, b := range []int{1, 7, 4096} {
				_, err := run(memConfig(t.TempDir(), p, b, 2), &memSource{recs: g}, &countSink{}, &countSink{}, c.ops())
				var e *Error
				if !errors.As(err, &e) || e.Code != "NC-E-OPERATOR-PROTOCOL" || e.ExitCode != 70 || e.OpIndex != 1 || e.Violation != "bad_verdict" {
					t.Errorf("%s p=%v b=%d: %v", c.name, p, b, err)
					continue
				}
				// With one record per call the reported record is the misbehaving one.
				if b == 1 && (e.SequenceID != at || e.Report == nil || e.Report.RecordsIn != at) {
					t.Errorf("%s p=%v b=1: %+v %+v", c.name, p, e, e.Report)
				}
			}
		}
	}
}

// Within a stage, an operator's fault does not hide an earlier fault of a later operator: the
// later operators still run over the records before it, and a faulting stage forwards those
// records to the next stage. With op 1 and op 2 faulting at sequence_id 10 and 5 (and the
// reverse), the fault at sequence_id 5 is reported with records_in 5 in every cell.
// @spec NC-LIB-ABI-054, NC-LIB-ABI-062, NC-LIB-RT-014, NC-LIB-RT-041
func TestEarliestFaultWithinAndAcrossStagesIsReported(t *testing.T) {
	g := fixtureG1()
	dir := t.TempDir()
	for _, early := range []int{2, 1} {
		late := 3 - early
		for _, p := range partitions {
			for _, b := range []int{1, 7, 4096} {
				for _, r := range []int{2, 1024} {
					ops := fraudChain()
					ops[early] = &testOp{inner: ops[early], at: 5, verdict: 4, write: -1}
					ops[late] = &testOp{inner: ops[late], at: 10, verdict: 4, write: -1}
					_, err := run(memConfig(dir, p, b, r), &memSource{recs: g}, &countSink{}, &countSink{}, ops)
					var e *Error
					if !errors.As(err, &e) || e.Code != "NC-E-OPERATOR-PROTOCOL" || e.ExitCode != 70 || e.OpIndex != uint32(early) ||
						e.SequenceID != 5 || e.Violation != "bad_verdict" || e.Report == nil || e.Report.RecordsIn != 5 {
						t.Errorf("op %d@5, op %d@10, p=%v b=%d r=%d: %v", early, late, p, b, r, err)
					}
				}
			}
		}
	}
}
