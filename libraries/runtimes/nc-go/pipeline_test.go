package nc

import (
	"errors"
	"fmt"
	"os"
	"testing"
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

// Stages run in their own goroutines joined by rings of the configured capacity.
// @spec NC-LIB-RT-010
func TestStagesAreGoroutinesJoinedByRings(t *testing.T) {
	d := newCell(t, fixtureG1())
	for _, p := range partitions {
		for _, r := range []int{2, 1024} {
			os.Remove(d.p("sp.a"))
			os.Remove(d.p("sp.b"))
			if _, err := Run(d.config(p, 7, r, false), fraudChain()); err != nil {
				t.Fatal(err)
			}
			got := lastTopology
			if got.stages != len(p) || got.goroutines != len(p) || got.rings != len(p)-1 || (len(p) > 1 && got.ringCap != r) {
				t.Errorf("p=%v r=%d: %+v", p, r, got)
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
}

func (o *testOp) Info() OpInfo {
	i := o.inner.Info()
	if o.abi != 0 {
		i.ABIVersion = o.abi
	}
	return i
}

func (o *testOp) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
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
