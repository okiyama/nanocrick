package nc

import "testing"

func applyOne(t *testing.T, op Operator, k uint32, st *StateTable, r *WireRecord) Verdict {
	t.Helper()
	ctx := OpCtx{OpIndex: k, OpCount: 3, ABIVersion: 1}
	v := []Verdict{Pass}
	recs := []WireRecord{*r}
	if m := op.ApplyBatch(&ctx, recs, st, v); m != 1 {
		t.Fatalf("m = %d", m)
	}
	*r = recs[0]
	return v[0]
}

// @spec NC-LIB-CONF-002
func TestFraudOperatorInfo(t *testing.T) {
	for _, c := range []struct {
		op      Operator
		name    string
		slot    uint64
		scratch uint32
		assoc   bool
	}{
		{FraudSpend(), "fraud.spend", 0x0000_0001_0000_00FF, 1, true},
		{FraudVelocity(), "fraud.velocity", 0x0000_0002_0000_FF00, 2, true},
		{FraudGeo(), "fraud.geo", 0x0000_0004_FFFF_0000, 0, false},
	} {
		i := c.op.Info()
		if i.Name != c.name || i.OwnedSlotBytes != c.slot || i.OwnedScratchBytes != c.scratch || i.Layout != 1 || i.Profile != 1 ||
			i.Associative != c.assoc || i.Commutative != c.assoc || !i.StickyOnly || i.ABIVersion != 1 {
			t.Errorf("%s: %+v", c.name, i)
		}
		if op, ok := FraudByName(c.name); !ok || op.Info().Name != c.name {
			t.Errorf("by name %s", c.name)
		}
	}
}

// @spec NC-LIB-CONF-003, NC-LIB-CONF-004, NC-LIB-RT-030
func TestFraudSpend(t *testing.T) {
	st := NewStateTable(10)
	r := WireRecord{DomainID: 3, PrimaryValue: 7}
	if v := applyOne(t, FraudSpend(), 0, st, &r); v != Reject || *st.Account(3) != (AccountState{}) || r.OpScratch[0] != 0 {
		t.Fatal("timestamp 0 must REJECT before any write")
	}
	a := st.Account(3)
	a.TotalSpendCents = 1<<63 - 1
	r = WireRecord{DomainID: 3, TimestampNs: 1, PrimaryValue: 500_000}
	if v := applyOne(t, FraudSpend(), 0, st, &r); v != Pass || a.TotalSpendCents != -(1<<63)+499_999 || a.RiskFlags[0] != 0 || r.OpScratch[0] != 0 {
		t.Fatalf("wrapping add / threshold: %+v", *a)
	}
	r = WireRecord{DomainID: 3, TimestampNs: 1, PrimaryValue: 500_001}
	applyOne(t, FraudSpend(), 0, st, &r)
	r2 := WireRecord{DomainID: 3, TimestampNs: 1, PrimaryValue: -5}
	applyOne(t, FraudSpend(), 0, st, &r2)
	if a.RiskFlags[0] != 1 || r.OpScratch[0] != 1 || r2.OpScratch[0] != 1 {
		t.Fatal("sticky spend flag")
	}
}

// @spec NC-LIB-CONF-005, NC-LIB-RT-030
func TestFraudVelocity(t *testing.T) {
	st := NewStateTable(10)
	a := st.Account(1)
	for i := 1; i <= 26; i++ {
		r := WireRecord{DomainID: 1, TimestampNs: 1}
		if v := applyOne(t, FraudVelocity(), 1, st, &r); v != Pass {
			t.Fatal("verdict")
		}
		want := byte(0)
		if i > 25 {
			want = 1
		}
		if a.TxCount != uint64(i) || a.RiskFlags[1] != want || r.OpScratch[1] != want {
			t.Fatalf("record %d: %+v", i, *a)
		}
	}
	a.TxCount = ^uint64(0)
	r := WireRecord{DomainID: 1, TimestampNs: 1}
	applyOne(t, FraudVelocity(), 1, st, &r)
	if a.TxCount != 0 || r.OpScratch[1] != 1 {
		t.Fatal("wrapping tx_count, sticky flag")
	}
}

// @spec NC-LIB-CONF-006, NC-LIB-CONF-007, NC-LIB-CONF-008
func TestFraudGeo(t *testing.T) {
	st := NewStateTable(10)
	a := st.Account(2)
	geo := func(ts, g uint64, s0, s1 byte) Verdict {
		r := WireRecord{DomainID: 2, TimestampNs: ts, SecondaryValue: g}
		r.OpScratch[0], r.OpScratch[1] = s0, s1
		return applyOne(t, FraudGeo(), 2, st, &r)
	}
	if v := geo(100, 7, 0, 0); v != Pass || a.LastTimestampNs != 100 || a.LastGeoHash != 7 {
		t.Fatal("first sighting")
	}
	if v := geo(100, 7, 1, 0); v != Emit {
		t.Fatal("scratch 0 emits")
	}
	if v := geo(50, 9, 0, 0); v != Pass || a.LastTimestampNs != 100 || a.LastGeoHash != 7 || a.RiskFlags[2] != 0 {
		t.Fatal("late record changes nothing")
	}
	if v := geo(100+60_000_000_000, 9, 0, 0); v != Pass || a.RiskFlags[2] != 0 || a.LastGeoHash != 9 {
		t.Fatal("window is strict")
	}
	if v := geo(100+60_000_000_000+59_999_999_999, 8, 0, 0); v != Emit || a.RiskFlags[2] != 1 {
		t.Fatal("geo jump")
	}
	if v := geo(1<<62, 8, 0, 0); v != Emit {
		t.Fatal("sticky geo flag")
	}
}

// Operator j > 0 skips records whose incoming verdict is not PASS, and a batch stops at REJECT.
// @spec NC-LIB-ABI-055
func TestFraudBatchSkipAndStop(t *testing.T) {
	st := NewStateTable(10)
	recs := []WireRecord{{DomainID: 1, TimestampNs: 1}, {DomainID: 1, TimestampNs: 1}, {DomainID: 1, TimestampNs: 1}}
	v := []Verdict{Pass, Drop, Reject}
	ctx := OpCtx{OpIndex: 1, OpCount: 3, ABIVersion: 1}
	if m := FraudVelocity().ApplyBatch(&ctx, recs, st, v); m != 3 || v[1] != Drop || v[2] != Reject || st.Account(1).TxCount != 1 {
		t.Fatalf("m=%d v=%v", m, v)
	}
	recs = []WireRecord{{DomainID: 1, TimestampNs: 1}, {DomainID: 1}, {DomainID: 1, TimestampNs: 1}}
	v = []Verdict{Pass, Pass, Pass}
	ctx = OpCtx{OpIndex: 0, OpCount: 3, ABIVersion: 1}
	if m := FraudSpend().ApplyBatch(&ctx, recs, st, v); m != 2 || v[1] != Reject {
		t.Fatalf("stop at reject: m=%d v=%v", m, v)
	}
}

// Zero heap allocations per ApplyBatch call in steady state (C2).
// @spec NC-LIB-RT-033
func TestFraudApplyBatchAllocatesNothing(t *testing.T) {
	st := NewStateTable(3000)
	recs := fixtureG1()[:4096]
	work := make([]WireRecord, len(recs))
	v := make([]Verdict, len(recs))
	for k, op := range fraudChain() {
		ctx := OpCtx{OpIndex: uint32(k), OpCount: 3, ABIVersion: 1}
		n := testing.AllocsPerRun(20, func() {
			copy(work, recs)
			for i := range work {
				work[i].TimestampNs |= 1
				work[i].DomainID %= 3000
				v[i] = Pass
			}
			op.ApplyBatch(&ctx, work, st, v)
		})
		if n != 0 {
			t.Errorf("%s: %v allocations per ApplyBatch", op.Info().Name, n)
		}
	}
}
