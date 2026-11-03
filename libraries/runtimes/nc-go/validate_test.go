package nc

import "testing"

func fraudRec() WireRecord {
	r := WireRecord{SequenceID: 1, TimestampNs: 10, DomainID: 5, StatusFlag: StatusNormal, LayoutID: LayoutFraudAuth, PrimaryValue: 100}
	r.RecordFlags = RecFlagCRCPresent
	r.RecordCRC32 = RecordCRC32(&r)
	return r
}

func seal(r WireRecord) WireRecord { r.RecordCRC32 = RecordCRC32(&r); return r }

// Each reason in isolation, then multi-fault precedence (abi-design §5).
// @spec NC-LIB-ABI-020, NC-LIB-ABI-021, NC-LIB-ABI-022, NC-LIB-ABI-023, NC-LIB-ABI-024, NC-LIB-ABI-025, NC-LIB-ABI-026, NC-LIB-ABI-027, NC-LIB-ABI-028, NC-LIB-ABI-029, NC-LIB-ABI-030
func TestValidationOrder(t *testing.T) {
	ctx := ValidationCtx{LayoutID: LayoutFraudAuth, SlotCount: 3000, LastCommittedEpoch: 2}
	cases := []struct {
		name string
		f    func(r *WireRecord)
		crc  bool
		want uint16
	}{
		{"ok", func(r *WireRecord) {}, true, 0},
		{"crc", func(r *WireRecord) { r.RecordCRC32 ^= 1 }, false, DLQCRCMismatch},
		{"status 0", func(r *WireRecord) { r.StatusFlag = 0 }, true, DLQUnknownStatus},
		{"status 7f", func(r *WireRecord) { r.StatusFlag = 0x7F }, true, DLQUnknownStatus},
		{"alert", func(r *WireRecord) { r.StatusFlag = StatusAlert }, true, DLQUnexpectedStatus},
		{"poison", func(r *WireRecord) { r.StatusFlag = StatusPoison }, true, DLQPoisonMarked},
		{"flags", func(r *WireRecord) { r.RecordFlags = 3 }, true, DLQReservedNonzero},
		{"op index", func(r *WireRecord) { r.DLQOpIndex = 1 }, true, DLQReservedNonzero},
		{"reason", func(r *WireRecord) { r.DLQReason = 1 }, true, DLQReservedNonzero},
		{"scratch", func(r *WireRecord) { r.OpScratch[15] = 1 }, true, DLQReservedNonzero},
		{"bad control", func(r *WireRecord) { r.StatusFlag = StatusTick; r.LayoutID = 0; r.DomainID = 0 }, true, DLQMalformedControl},
		{"tick ok", func(r *WireRecord) { r.StatusFlag = StatusTick; r.LayoutID = 0; r.DomainID = 0; r.PrimaryValue = 0 }, true, 0},
		{"regression", func(r *WireRecord) { *r = WireRecord{SequenceID: 2, StatusFlag: StatusCheckpoint, RecordFlags: 1} }, true, DLQBarrierRegression},
		{"checkpoint ok", func(r *WireRecord) { *r = WireRecord{SequenceID: 3, StatusFlag: StatusCheckpoint, RecordFlags: 1} }, true, 0},
		{"layout 0 data", func(r *WireRecord) { r.LayoutID = 0 }, true, DLQUnknownLayout},
		{"layout 6", func(r *WireRecord) { r.LayoutID = 6 }, true, DLQUnknownLayout},
		{"layout 2", func(r *WireRecord) { r.LayoutID = 2 }, true, DLQLayoutMismatch},
		{"domain", func(r *WireRecord) { r.DomainID = 3000 }, true, DLQDomainOutOfRange},
		{"crc over poison", func(r *WireRecord) { r.StatusFlag = StatusPoison; r.DomainID = 99999; r.RecordCRC32 ^= 1 }, false, DLQCRCMismatch},
		{"poison over reserved", func(r *WireRecord) { r.StatusFlag = StatusPoison; r.OpScratch[0] = 1 }, true, DLQPoisonMarked},
		{"reserved over domain", func(r *WireRecord) { r.OpScratch[3] = 7; r.DomainID = 99999 }, true, DLQReservedNonzero},
	}
	for _, c := range cases {
		r := fraudRec()
		c.f(&r)
		if c.crc {
			r = seal(r)
		}
		if got := Validate(&r, &ctx); got != c.want {
			t.Errorf("%s: reason %d, want %d", c.name, got, c.want)
		}
	}
}

// @spec NC-LIB-ABI-031, NC-LIB-ABI-040
func TestDLQAndEgressForms(t *testing.T) {
	r := fraudRec()
	r.OpScratch[2] = 9
	d := r
	ToDLQForm(&d, NCDLQOpHost, DLQPoisonMarked)
	b, o := d.Bytes(), r.Bytes()
	for i := range b {
		if i < 45 || i > 47 {
			if b[i] != o[i] {
				t.Fatalf("DLQ byte %d changed", i)
			}
		}
	}
	if d.DLQOpIndex != 0xFF || d.DLQReason != DLQPoisonMarked || d.RecordCRC32 != r.RecordCRC32 {
		t.Fatal("DLQ bytes 45..47 or crc")
	}
	e := r
	ToEgressForm(&e)
	if e.StatusFlag != StatusAlert || e.OpScratch != [16]byte{} || e.RecordCRC32 != RecordCRC32(&e) {
		t.Fatalf("egress form %+v", e)
	}
}
