package nc

import (
	"crypto/sha256"
	"encoding/hex"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"unsafe"
)

// repoPath resolves a path relative to the repository root.
func repoPath(rel string) string { return filepath.Join("..", "..", "..", rel) }

func recBytes(recs []WireRecord) []byte {
	if len(recs) == 0 {
		return nil
	}
	return unsafe.Slice((*byte)(unsafe.Pointer(&recs[0])), len(recs)*WireRecordSize)
}

func writeRecs(t testing.TB, path string, recs []WireRecord) {
	t.Helper()
	if err := os.WriteFile(path, recBytes(recs), 0o644); err != nil {
		t.Fatal(err)
	}
}

func sha256File(t testing.TB, path string) string {
	t.Helper()
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	s := sha256.Sum256(b)
	return hex.EncodeToString(s[:])
}

type digests struct{ egress, dlq, export string }

func golden(t testing.TB, g string) digests {
	t.Helper()
	r := func(a string) string {
		b, err := os.ReadFile(repoPath("libraries/conformance/fixtures/" + g + "/" + a + ".sha256"))
		if err != nil {
			t.Fatal(err)
		}
		return strings.TrimSpace(string(b))
	}
	return digests{r("egress"), r("dlq"), r("export")}
}

// cellDir is a run directory: in.bin, egress.bin, dlq.bin, savepoint base sp, export.bin.
type cellDir string

func (d cellDir) p(f string) string { return filepath.Join(string(d), f) }

func newCell(t testing.TB, recs []WireRecord) cellDir {
	t.Helper()
	d := cellDir(t.TempDir())
	writeRecs(t, d.p("in.bin"), recs)
	return d
}

func fraudChain() []Operator { return []Operator{FraudSpend(), FraudVelocity(), FraudGeo()} }

func (d cellDir) config(partition []int, batch, ring int, verify bool) Config {
	return Config{In: d.p("in.bin"), Out: d.p("egress.bin"), DLQ: d.p("dlq.bin"), Savepoint: d.p("sp"),
		SlotCount: 3000, Profile: ProfileAccount, Layout: LayoutFraudAuth, Partition: partition,
		BatchSize: batch, RingCapacity: ring, VerifyOwnership: verify}
}

func (d cellDir) digests(t testing.TB) digests {
	t.Helper()
	if _, err := Export(d.p("sp"), d.p("export.bin")); err != nil {
		t.Fatalf("export: %v", err)
	}
	return digests{sha256File(t, d.p("egress.bin")), sha256File(t, d.p("dlq.bin")), sha256File(t, d.p("export.bin"))}
}

var partitions = [][]int{{3}, {2, 1}, {1, 1, 1}}
