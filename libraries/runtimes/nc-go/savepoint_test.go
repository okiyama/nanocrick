package nc

import (
	"bytes"
	"encoding/hex"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
)

func hx(b []byte) string { return hex.EncodeToString(b) }

// @spec NC-LIB-STATE-012, NC-LIB-STATE-013, NC-LIB-STATE-014, NC-LIB-STATE-015
func TestMerkleAndHeaderKnownAnswers(t *testing.T) {
	z := make([]byte, 3000*64)
	l := MerkleLeaves(z)
	if len(l) != 3 || ChunkCount(3000) != 3 {
		t.Fatal("chunk count 3000")
	}
	if hx(l[0][:]) != "3266304f31be278d06c3bd3eb9aa3e00c59bedec0a890de466568b0b90b0e01f" ||
		hx(l[2][:]) != "4f06a201ddda7aed9c2514fe8df80be05872bfa1e4178175db2ef1b7163036a1" {
		t.Fatal("leaves")
	}
	r := MerkleRoot(z)
	if hx(r[:]) != "54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb" {
		t.Fatal("root 3000")
	}
	big := make([]byte, 1_000_000*64)
	rb := MerkleRoot(big)
	if ChunkCount(1_000_000) != 977 || hx(rb[:]) != "acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd" {
		t.Fatal("root 1M")
	}
	if FileSize(1_000_000) != 64_036_864 {
		t.Fatal("file size")
	}
	h := SavepointHeader{LayoutVersion: 1, HeaderSize: 128, SlotSize: 64, ProfileID: 1, ChunkSize: 65536, ChunkCount: 977,
		SlotCount: 1_000_000, EpochID: 1, IngressRecordOffset: 250_001, StateRoot: rb, BarrierTimestampNs: 1_700_000_000_250_000_000}
	copy(h.Magic[:], "NCRKSVPT")
	if HeaderCRC32(&h) != 0xc902d889 {
		t.Fatalf("header crc %#x", HeaderCRC32(&h))
	}
}

// The in-memory image of a creation commit validates, and each corruption fails its own check.
// @spec NC-LIB-STATE-010, NC-LIB-STATE-011, NC-LIB-STATE-031, NC-LIB-STATE-048
func TestImageValidatesAndCorruptionsFailInOrder(t *testing.T) {
	st := NewStateTable(3000)
	st.Account(2999).TxCount = 5
	img := Image(st, ProfileAccount, CommitHeader{EpochID: 1, IngressRecordOffset: 7, BarrierTimestampNs: 9})
	if uint64(len(img)) != FileSize(3000) {
		t.Fatal("image size")
	}
	h, err := ValidateBytes(img)
	if err != nil || h.EpochID != 1 || h.IngressRecordOffset != 7 {
		t.Fatalf("valid image: %v", err)
	}
	for _, c := range []struct {
		why string
		f   func(b []byte) []byte
	}{
		{"TooShort", func(b []byte) []byte { return b[:100] }},
		{"Magic", func(b []byte) []byte { b[0] = 'X'; return b }},
		{"HeaderReserved", func(b []byte) []byte { b[110] = 1; return b }},
		{"HeaderPadding", func(b []byte) []byte { b[200] = 1; return b }},
		{"HeaderCrc", func(b []byte) []byte { b[40] ^= 1; return b }},
		{"FileSize", func(b []byte) []byte { return b[:len(b)-4096] }},
		{"SlotTailPadding", func(b []byte) []byte { b[4096+3000*64] = 1; return b }},
		{"TrailerTailPadding", func(b []byte) []byte { b[len(b)-1] = 1; return b }},
		{"Leaf(2)", func(b []byte) []byte { b[4096+2999*64] ^= 1; return b }},
	} {
		b := append([]byte(nil), img...)
		_, err := ValidateBytes(c.f(b))
		if err == nil || !strings.Contains(err.Error(), c.why) {
			t.Errorf("%s: got %v", c.why, err)
		}
	}
}

// Creation commits write the tmp image, fdatasync it, rename it and fsync the directory, after the
// sinks are synced; every later commit is in place.
// @spec NC-LIB-STATE-022, NC-LIB-STATE-023, NC-LIB-CONF-025
func TestCommitSyscallOrder(t *testing.T) {
	d := newCell(t, fixtureG1())
	var ev []string
	commitTrace = func(op, path string) { ev = append(ev, op+" "+filepath.Base(path)) }
	defer func() { commitTrace = nil }()
	if _, err := Run(d.config([]int{3}, 4096, 1024, false), fraudChain()); err != nil {
		t.Fatal(err)
	}
	want := []string{
		"fdatasync egress.bin", "fdatasync dlq.bin", "write sp.a.tmp", "fdatasync sp.a.tmp", "rename sp.a", "fsync " + filepath.Base(string(d)),
		"fdatasync egress.bin", "fdatasync dlq.bin", "write sp.b.tmp", "fdatasync sp.b.tmp", "rename sp.b", "fsync " + filepath.Base(string(d)),
		// G1 dirties every page between two commits to one file, so both in-place commits are full
		// rewrites: truncate to 0, then to the file size (NC-LIB-STATE-021).
		"fdatasync egress.bin", "fdatasync dlq.bin", "ftruncate sp.a", "ftruncate sp.a", "write sp.a", "fdatasync sp.a", "write sp.a", "fdatasync sp.a",
		"fdatasync egress.bin", "fdatasync dlq.bin", "ftruncate sp.b", "ftruncate sp.b", "write sp.b", "fdatasync sp.b", "write sp.b", "fdatasync sp.b",
		"fdatasync egress.bin", "fdatasync dlq.bin",
	}
	// Collapse consecutive identical writes (one per page).
	var got []string
	for _, e := range ev {
		if len(got) > 0 && got[len(got)-1] == e && strings.HasPrefix(e, "write ") {
			continue
		}
		got = append(got, e)
	}
	if strings.Join(got, "\n") != strings.Join(want, "\n") {
		t.Fatalf("events:\n%s\nwant:\n%s", strings.Join(got, "\n"), strings.Join(want, "\n"))
	}
}

// @spec NC-LIB-STATE-038, NC-LIB-STATE-045, NC-LIB-STATE-046, NC-LIB-STATE-047
func TestExport(t *testing.T) {
	d := newCell(t, fixtureG1())
	if _, err := Run(d.config([]int{3}, 4096, 1024, false), fraudChain()); err != nil {
		t.Fatal(err)
	}
	a, _ := os.ReadFile(d.p("sp.a"))
	b, _ := os.ReadFile(d.p("sp.b"))
	os.WriteFile(d.p("export.bin.tmp"), []byte("stale"), 0o644)
	h, err := Export(d.p("sp"), d.p("export.bin"))
	if err != nil || h.EpochID != 4 {
		t.Fatalf("export: %v", err)
	}
	e, _ := os.ReadFile(d.p("export.bin"))
	if string(e) != string(b) {
		t.Fatal("export is not sp.b (epoch 4)")
	}
	if _, err := os.Stat(d.p("export.bin.tmp")); !os.IsNotExist(err) {
		t.Fatal("tmp left behind")
	}
	for _, out := range []string{d.p("sp.a"), d.p("sp.b"), d.p("sp.a.tmp"), d.p("sp.b.tmp"),
		string(d) + "/../" + filepath.Base(string(d)) + "/./sp.a"} {
		_, err := Export(d.p("sp"), out)
		var ne *Error
		if !errors.As(err, &ne) || ne.Code != "NC-E-USAGE" || ne.ExitCode != 64 {
			t.Errorf("--out %s: %v", out, err)
		}
	}
	a2, _ := os.ReadFile(d.p("sp.a"))
	b2, _ := os.ReadFile(d.p("sp.b"))
	if string(a) != string(a2) || string(b) != string(b2) {
		t.Fatal("export touched the savepoint files")
	}
	// Both files invalid: 65, F untouched.
	os.WriteFile(d.p("sp.a"), make([]byte, 8192), 0o644)
	os.WriteFile(d.p("sp.b"), make([]byte, 8192), 0o644)
	_, err = Export(d.p("sp"), d.p("export.bin"))
	var ne *Error
	if !errors.As(err, &ne) || ne.ExitCode != 65 || ne.Code != "NC-E-SAVEPOINT-INVALID" {
		t.Fatalf("invalid: %v", err)
	}
	e2, _ := os.ReadFile(d.p("export.bin"))
	if string(e2) != string(e) {
		t.Fatal("F changed")
	}
	// A corrupted F.tmp write is deleted and F kept.
	os.WriteFile(d.p("sp.b"), b, 0o644)
	exportWrite = func(path string, data []byte) error {
		c := append([]byte(nil), data...)
		c[4096+10] ^= 1
		return writeSynced(path, c)
	}
	defer func() { exportWrite = writeSynced }()
	_, err = Export(d.p("sp"), d.p("export.bin"))
	if !errors.As(err, &ne) || ne.ExitCode != 65 {
		t.Fatalf("corrupt tmp: %v", err)
	}
	if _, err := os.Stat(d.p("export.bin.tmp")); !os.IsNotExist(err) {
		t.Fatal("corrupt tmp not deleted")
	}
}

// When B.a fails validation and B.b is valid, the first commit after restoring from B.b
// targets B.a, truncates it to 0 bytes and then to its exact size, and rewrites every page.
// @spec NC-LIB-STATE-021
func TestCommitTruncatesAnInvalidTargetFirst(t *testing.T) {
	k := fixtureK1() // epochs 1..10, one per 1000 records
	ref := newCell(t, k)
	if _, err := Run(ref.config([]int{3}, 4096, 1024, false), fraudChain()); err != nil {
		t.Fatal(err)
	}
	d := newCell(t, k)
	cfg := d.config([]int{3}, 4096, 1024, false)
	cfg.StopAtEpoch = 2
	if rep, err := Run(cfg, fraudChain()); err != nil || rep.LastEpoch != 2 {
		t.Fatalf("stop: %+v %v", rep, err)
	}
	// B.a (epoch 1) becomes invalid and larger than a savepoint file.
	junk := bytes.Repeat([]byte{0xAB}, int(FileSize(3000))+3*4096+17)
	os.WriteFile(d.p("sp.a"), junk, 0o644)
	var ev []string
	commitTrace = func(op, path string) { ev = append(ev, op+" "+filepath.Base(path)) }
	cfg.StopAtEpoch = 3
	rep, err := Run(cfg, fraudChain())
	commitTrace = nil
	if err != nil || rep.LastEpoch != 3 {
		t.Fatalf("resume: %+v %v", rep, err)
	}
	var first []string
	for _, e := range ev {
		if strings.HasSuffix(e, " sp.a") && len(first) < 3 {
			first = append(first, e)
		}
	}
	if strings.Join(first, ",") != "ftruncate sp.a,ftruncate sp.a,write sp.a" {
		t.Fatalf("first events on sp.a: %v", first)
	}
	if fi, err := os.Stat(d.p("sp.a")); err != nil || uint64(fi.Size()) != FileSize(3000) {
		t.Fatalf("sp.a size: %v %v", fi, err)
	}
	if h, err := Verify(d.p("sp.a")); err != nil || h.EpochID != 3 {
		t.Fatalf("sp.a: %+v %v", h, err)
	}
	// Continuing to the end yields the uninterrupted run's bytes.
	cfg.StopAtEpoch = 0
	if _, err := Run(cfg, fraudChain()); err != nil {
		t.Fatal(err)
	}
	if got, want := d.digests(t), ref.digests(t); got != want {
		t.Fatalf("digests %+v, want %+v", got, want)
	}
}

// fdatasync retries while the call is interrupted (EINTR) and returns any other error as is.
// @spec NC-LIB-STATE-022, NC-LIB-STATE-023
func TestFdatasyncRetriesEINTR(t *testing.T) {
	defer func() { fdatasyncSys = syscall.Fdatasync }()
	f, err := os.Create(filepath.Join(t.TempDir(), "f"))
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	calls := 0
	fdatasyncSys = func(fd int) error {
		calls++
		if calls < 3 {
			return syscall.EINTR
		}
		return syscall.Fdatasync(fd)
	}
	if err := fdatasync(f, f.Name()); err != nil || calls != 3 {
		t.Fatalf("EINTR twice: %v after %d calls", err, calls)
	}
	fdatasyncSys = func(int) error { return syscall.EIO }
	if err := fdatasync(f, f.Name()); err != syscall.EIO {
		t.Fatalf("EIO: %v", err)
	}
}
