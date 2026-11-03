package nc

import (
	"bufio"
	"encoding/hex"
	"fmt"
	"os"
	"strings"
	"testing"
	"unsafe"
)

// Every fields.txt row has a binding row, in fields.txt order, with the copybook offset and size.
// The compile-time asserts in abi.go pin each value; this test pins the coverage and order.
// @spec NC-LIB-ABI-009, NC-LIB-ABI-010, NC-LIB-CONF-001
func TestLayoutListingCoversFieldsTxtInOrder(t *testing.T) {
	f, err := os.Open(repoPath("libraries/conformance/layout/fields.txt"))
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	rows := LayoutListing()
	sc := bufio.NewScanner(f)
	i := 0
	for sc.Scan() {
		w := strings.Fields(sc.Text())
		if len(w) == 0 {
			continue
		}
		if i >= len(rows) {
			t.Fatalf("fields.txt row %d %s %s has no binding row", i, w[0], w[1])
		}
		if rows[i].Record != w[0] || rows[i].Field != w[1] {
			t.Fatalf("row %d: binding %s %s, fields.txt %s %s", i, rows[i].Record, rows[i].Field, w[0], w[1])
		}
		i++
	}
	if i != len(rows) {
		t.Fatalf("binding has %d rows, fields.txt %d", len(rows), i)
	}
	want := map[string][2]uintptr{
		"NC-WIRE-RECORD @SIZE": {0, 128}, "NC-WIRE-RECORD WR-OP-SCRATCH-BYTE": {48, 1}, "NC-WIRE-RECORD WR-PRIMARY-B": {28, 4},
		"NC-WIRE-RECORD WRE-VEL-Z-MM-S": {92, 4}, "NC-STATE-SLOT SSAW-WINDOW-HEAD": {35, 2}, "NC-STATE-SLOT SSA-RISK-GEO": {34, 1},
		"NC-SAVEPOINT-HEADER SH-HEADER-CRC32": {124, 4}, "NC-RING-HEADER RH-CONSUMER-CURSOR": {256, 8}, "NC-RING-HEADER @SIZE": {0, 384},
		"NC-OP-INFO OI-NAME": {24, 32}, "NC-OP-CTX @SIZE": {0, 24}, "NC-AUDIO-EVENT AE-POS-Z-MM": {28, 4},
	}
	for _, r := range rows {
		if v, ok := want[r.Record+" "+r.Field]; ok && (v[0] != r.Offset || v[1] != r.Size) {
			t.Errorf("%s %s = %d %d, want %d %d", r.Record, r.Field, r.Offset, r.Size, v[0], v[1])
		}
	}
	if unsafe.Sizeof(WireRecord{}) != 128 || unsafe.Sizeof(AccountState{}) != 64 || unsafe.Sizeof(SavepointHeader{}) != 128 {
		t.Fatal("struct sizes")
	}
}

// @spec NC-LIB-ABI-013
func TestRecordCRCKnownAnswer(t *testing.T) {
	b, _ := hex.DecodeString("010000000000000000002a36fe9c97172a000000231501013930000000000000" +
		"efbeadde00000000e7bc863c0100000000000000000000000000000000000000" +
		"0903000000000000090000004803050100000000000000000000000000000000" +
		"0000000000000000000000000000000000000000000000000000000000000000")
	var r WireRecord
	copy(r.Bytes()[:], b)
	if r.SequenceID != 1 || r.DomainID != 42 || r.CategoryCode != 5411 || r.PrimaryValue != 12345 || r.SecondaryValue != 0xDEADBEEF {
		t.Fatalf("decoded %+v", r)
	}
	if got := RecordCRC32(&r); got != 0x3c86bce7 || r.RecordCRC32 != 0x3c86bce7 {
		t.Fatalf("crc %#x", got)
	}
}

// @spec NC-LIB-ABI-061, NC-LIB-ABI-060
func TestDLQOpHostAndVerdictWidth(t *testing.T) {
	if NCDLQOpHost != 0xFF {
		t.Fatal("NCDLQOpHost")
	}
	if unsafe.Sizeof(Verdict(0)) != 1 || Pass != 0 || Emit != 1 || Drop != 2 || Reject != 3 {
		t.Fatal("verdict width or values")
	}
}

// Every level-78 DLQ, verdict and profile constant of NCCONST.cpy has the same value in the Go
// binding.
// @spec NC-LIB-ABI-061
func TestConstantsMirrorNCCONST(t *testing.T) {
	b, err := os.ReadFile(repoPath("libraries/abi/copybooks/NCCONST.cpy"))
	if err != nil {
		t.Fatal(err)
	}
	goVal := map[string]uint64{
		"NC-DLQ-NONE": uint64(DLQNone), "NC-DLQ-POISON-MARKED": uint64(DLQPoisonMarked), "NC-DLQ-UNKNOWN-STATUS": uint64(DLQUnknownStatus),
		"NC-DLQ-UNEXPECTED-STATUS": uint64(DLQUnexpectedStatus), "NC-DLQ-CRC-MISMATCH": uint64(DLQCRCMismatch),
		"NC-DLQ-RESERVED-NONZERO": uint64(DLQReservedNonzero), "NC-DLQ-UNKNOWN-LAYOUT": uint64(DLQUnknownLayout),
		"NC-DLQ-LAYOUT-MISMATCH": uint64(DLQLayoutMismatch), "NC-DLQ-DOMAIN-OUT-OF-RANGE": uint64(DLQDomainOutOfRange),
		"NC-DLQ-BARRIER-REGRESSION": uint64(DLQBarrierRegression), "NC-DLQ-MALFORMED-CONTROL": uint64(DLQMalformedControl),
		"NC-DLQ-OPERATOR-REJECT": uint64(DLQOperatorReject), "NC-DLQ-OPERATOR-TRAP": uint64(DLQOperatorTrap),
		"NC-DLQ-OPERATOR-PROTOCOL": uint64(DLQOperatorProtocol), "NC-DLQ-KEYDIR-FULL": uint64(DLQKeydirFull),
		"NC-DLQ-OP-HOST":  uint64(NCDLQOpHost),
		"NC-VERDICT-PASS": uint64(Pass), "NC-VERDICT-EMIT": uint64(Emit), "NC-VERDICT-DROP": uint64(Drop), "NC-VERDICT-REJECT": uint64(Reject),
		"NC-PROFILE-ACCOUNT": uint64(ProfileAccount), "NC-PROFILE-ENTITY": uint64(ProfileEntity),
		"NC-PROFILE-ACCOUNT-WINDOWED": uint64(ProfileAccountWindowed),
	}
	seen := 0
	for _, line := range strings.Split(string(b), "\n") {
		w := strings.Fields(line)
		if len(w) != 4 || w[0] != "78" || w[2] != "VALUE" {
			continue
		}
		name := w[1]
		if !strings.HasPrefix(name, "NC-DLQ-") && !strings.HasPrefix(name, "NC-VERDICT-") && !strings.HasPrefix(name, "NC-PROFILE-") {
			continue
		}
		v, ok := goVal[name]
		if !ok {
			t.Errorf("NCCONST.cpy %s has no Go constant", name)
			continue
		}
		var cpy uint64
		if _, err := fmt.Sscan(strings.TrimSuffix(w[3], "."), &cpy); err != nil || cpy != v {
			t.Errorf("%s: copybook %s, Go %d", name, w[3], v)
		}
		seen++
	}
	if seen != len(goVal) {
		t.Errorf("matched %d of %d Go constants in NCCONST.cpy", seen, len(goVal))
	}
}
