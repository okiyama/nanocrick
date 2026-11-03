package nc

import (
	"bytes"
	"os"
	"strings"
	"testing"
)

func (d cellDir) args(partition string, extra ...string) []string {
	a := []string{"run", "--in", d.p("in.bin"), "--out", d.p("egress.bin"), "--dlq", d.p("dlq.bin"), "--savepoint", d.p("sp"),
		"--profile", "account", "--layout", "fraud_auth", "--slots", "3000", "--operators", "fraud.spend,fraud.velocity,fraud.geo",
		"--partition", partition}
	return append(a, extra...)
}

func set(a []string, flag, val string) []string {
	b := append([]string(nil), a...)
	for i := range b {
		if b[i] == flag {
			b[i+1] = val
		}
	}
	return b
}

// cli runs Main in-process and returns (exit code, JSON stop line, stdout).
func cli(args []string) (int, string, string) {
	var out, errb bytes.Buffer
	code := Main(args, &out, &errb)
	lines := strings.Split(strings.TrimSpace(errb.String()), "\n")
	return code, lines[len(lines)-1], out.String()
}

func jsonCode(line string) string {
	i := strings.Index(line, `"code":"`)
	if i < 0 {
		return ""
	}
	s := line[i+8:]
	return s[:strings.Index(s, `"`)]
}

// @spec NC-LIB-RT-040, NC-LIB-RT-041
func TestCLIRunReportsTheJSONStopLine(t *testing.T) {
	d := newCell(t, fixtureG1())
	code, line, _ := cli(d.args("2,1", "--batch", "7", "--ring", "2", "--verify-ownership"))
	if code != 0 {
		t.Fatal(line)
	}
	for _, k := range []string{`"code":"NC-OK"`, `"records_in":10001`, `"records_out":`, `"records_dlq":`, `"records_dropped":`,
		`"records_control":5`, `"epochs_committed":4`, `"last_epoch":4`, `"stop":"end_of_stream"`, `"elapsed_ns":`} {
		if !strings.Contains(line, k) {
			t.Errorf("missing %s in %s", k, line)
		}
	}
	if !strings.HasPrefix(line, `{"code":`) || !strings.HasSuffix(line, "}") {
		t.Errorf("not one JSON object: %s", line)
	}
	want := golden(t, "g1")
	code, _, _ = cli([]string{"savepoint", "export", d.p("sp"), "--out", d.p("export.bin")})
	if code != 0 || sha256File(t, d.p("export.bin")) != want.export || sha256File(t, d.p("egress.bin")) != want.egress {
		t.Fatal("cli digests")
	}
	code, line, out := cli([]string{"savepoint", "verify", d.p("sp.b")})
	if code != 0 || strings.TrimSpace(out) != `{"valid":true,"epoch_id":4}` || jsonCode(line) != "NC-OK" {
		t.Fatalf("verify: %d %s %s", code, out, line)
	}
	code, _, out = cli([]string{"savepoint", "inspect", d.p("sp.b")})
	if code != 0 || !strings.Contains(out, `"magic":"4e43524b53565054"`) || !strings.Contains(out, `"epoch_id":4,"ingress_record_offset":10000`) {
		t.Fatalf("inspect: %s", out)
	}
	// Operator violations carry op_index, sequence_id and violation.
	d2 := newCell(t, fixtureG1())
	code, line, _ = cli(d2.args("3", "--stop-at-epoch", "0"))
	if code != 64 || !strings.Contains(line, `"stop":"error"`) {
		t.Fatalf("stop-at-epoch 0: %d %s", code, line)
	}
}

// @spec NC-LIB-RT-040
func TestCLIGrammar(t *testing.T) {
	d := newCell(t, fixtureG1())
	base := d.args("3")
	for _, c := range []struct {
		args []string
		code int
	}{
		{set(set(base, "--profile", "1"), "--layout", "1"), 0},
		{set(base, "--profile", "account_windowed"), 78},
		{set(base, "--profile", "4"), 64},
		{set(base, "--layout", "clearing_settle"), 78},
		{set(base, "--layout", "6"), 64},
		{append(set(base, "--partition", "1,1,1")[:len(base)-2], "--topology-stages", "3"), 0},
		{append(base[:len(base)-2:len(base)-2], "--topology-stages", "4"), 64},
		{append(d.args("3"), "--operator-impl", "native"), 64},
		{append(d.args("3"), "--operator-impl", "c-ffi"), 64},
		{set(base, "--operators", "fraud.spend,fraud.nope,fraud.geo"), 64},
		{append(d.args("3"), "--bogus"), 64},
		{append(d.args("3"), "--batch", "1048577"), 64},
		{append(d.args("3"), "--ring", "2097152"), 64},
		{append(d.args("3"), "--ring", "1048576", "--batch", "1048576"), 0},
		{append(d.args("3"), "--batch", "-1"), 64},
		{set(base, "--slots", "4294967297"), 64},
		{[]string{"nonsense"}, 64},
		{[]string{"savepoint", "export", d.p("sp")}, 64},
	} {
		for _, f := range []string{"sp.a", "sp.b", "egress.bin", "dlq.bin"} {
			os.Remove(d.p(f))
		}
		if code, line, _ := cli(c.args); code != c.code {
			t.Errorf("%v: exit %d (%s), want %d", c.args, code, line, c.code)
		}
	}
}

// @spec NC-LIB-RT-043
func TestCLIErrorPrecedence(t *testing.T) {
	d := newCell(t, fixtureG1())
	noSinks := func(what string) {
		t.Helper()
		for _, f := range []string{"egress.bin", "dlq.bin"} {
			if _, err := os.Stat(d.p(f)); !os.IsNotExist(err) {
				t.Errorf("%s: %s created", what, f)
			}
		}
	}
	expect := func(what string, args []string, code int, name string) {
		t.Helper()
		c, line, _ := cli(args)
		if c != code || jsonCode(line) != name || !strings.Contains(line, `"stop":"error"`) {
			t.Errorf("%s: %d %s, want %d %s", what, c, line, code, name)
		}
	}
	expect("usage beats input", set(d.args("3", "--batch", "0"), "--in", "/nonexistent/in.bin"), 64, "NC-E-USAGE")
	expect("operator-impl is usage", set(d.args("3", "--operator-impl", "native"), "--in", "/nonexistent/in.bin"), 64, "NC-E-USAGE")
	expect("input beats sink dir", set(set(d.args("3"), "--in", "/nonexistent/in.bin"), "--out", "/nonexistent/d/o.bin"), 66, "NC-E-INPUT-MISSING")
	for _, f := range []string{"--out", "--dlq"} {
		expect("sink dir beats partition", set(d.args("2,2"), f, "/nonexistent/d/o.bin"), 74, "NC-E-IO")
	}
	noSinks("74")
	os.WriteFile(d.p("sp.a"), make([]byte, 8192), 0o644)
	expect("partition beats restore", d.args("2,2"), 78, "NC-E-PARTITION")
	expect("profile", d.args("3", "--profile", "entity"), 78, "NC-E-PROFILE-MISMATCH")
	expect("ownership", set(d.args("2"), "--operators", "fraud.spend,fraud.spend"), 78, "NC-E-OWNERSHIP-OVERLAP")
	noSinks("78")
	expect("restore beats stop-at-epoch", d.args("3", "--stop-at-epoch", "1"), 65, "NC-E-SAVEPOINT-INVALID")
	noSinks("65")
	os.Remove(d.p("sp.a"))
	if c, line, _ := cli(d.args("3")); c != 0 {
		t.Fatal(line)
	}
	expect("stop-at-epoch after restore", d.args("3", "--stop-at-epoch", "4"), 64, "NC-E-USAGE")
	expect("restore config beats stop-at-epoch", set(d.args("3", "--stop-at-epoch", "4"), "--slots", "3001"), 78, "NC-E-SAVEPOINT-CONFIG")
}

// The partition check uses overflow-free arithmetic: an entry of 0, an entry or a sum above the
// chain length, or an entry too large for the integer type is NC-E-PARTITION (78), a build-time
// check after the input and sink checks; an entry that is not a decimal integer is usage (64).
// @spec NC-LIB-RT-003
func TestCLIPartitionOverflowIsAPartitionError(t *testing.T) {
	d := newCell(t, fixtureG1())
	for _, p := range []string{"18446744073709551615,4", "18446744073709551616,4", "0,3", "4", "2,2", "1,1,1,1"} {
		code, line, _ := cli(d.args(p))
		if code != 78 || jsonCode(line) != "NC-E-PARTITION" {
			t.Errorf("--partition %s: %d %s", p, code, line)
		}
	}
	for _, p := range []string{"a,2", ",3", "-1,4"} {
		if code, line, _ := cli(d.args(p)); code != 64 || jsonCode(line) != "NC-E-USAGE" {
			t.Errorf("--partition %s: %d %s", p, code, line)
		}
	}
	if code, line, _ := cli(set(d.args("18446744073709551615,4"), "--in", "/nonexistent/in.bin")); code != 66 {
		t.Errorf("missing input precedes the partition check: %d %s", code, line)
	}
	for _, f := range []string{"egress.bin", "dlq.bin"} {
		if _, err := os.Stat(d.p(f)); !os.IsNotExist(err) {
			t.Errorf("%s created", f)
		}
	}
}

// An argument that is not valid UTF-8 is a usage error (64) with the JSON stop line.
// @spec NC-LIB-RT-041
func TestCLINonUTF8ArgumentIsAUsageError(t *testing.T) {
	d := newCell(t, fixtureG1())
	for _, args := range [][]string{set(d.args("3"), "--out", d.p("o\xff.bin")), {"\xff\xfe"}} {
		code, line, _ := cli(args)
		if code != 64 || jsonCode(line) != "NC-E-USAGE" || !strings.Contains(line, `"stop":"error"`) {
			t.Errorf("%q: %d %s", args, code, line)
		}
	}
	entries, _ := os.ReadDir(string(d))
	if len(entries) != 1 {
		t.Errorf("files created: %v", entries)
	}
}

// `savepoint export B --out F` with neither B.a nor B.b is NC-E-INPUT-MISSING (66); with a file
// present but none valid it is NC-E-SAVEPOINT-INVALID (65). Neither case writes F or F.tmp.
// @spec NC-LIB-STATE-038, NC-LIB-STATE-032
func TestCLIExportWithoutSavepointFiles(t *testing.T) {
	d := newCell(t, nil)
	export := []string{"savepoint", "export", d.p("sp"), "--out", d.p("export.bin")}
	var out, errb bytes.Buffer
	code := Main(export, &out, &errb)
	lines := strings.Split(strings.TrimSpace(errb.String()), "\n")
	if code != 66 || jsonCode(lines[len(lines)-1]) != "NC-E-INPUT-MISSING" || !strings.Contains(errb.String(), d.p("sp")+": neither .a nor .b exists") {
		t.Errorf("neither file: %d %s", code, errb.String())
	}
	os.WriteFile(d.p("sp.a"), make([]byte, 8192), 0o644)
	if code, line, _ := cli(export); code != 65 || jsonCode(line) != "NC-E-SAVEPOINT-INVALID" {
		t.Errorf("invalid file: %d %s", code, line)
	}
	for _, f := range []string{"export.bin", "export.bin.tmp"} {
		if _, err := os.Stat(d.p(f)); !os.IsNotExist(err) {
			t.Errorf("%s written", f)
		}
	}
}

// A sink path's parent is the path with trailing separators removed and its last component
// dropped: `--out nodir/` passes the parent-directory check (its parent exists), so a bad
// partition decides (78); with a valid partition the sink cannot be created (74).
// @spec NC-LIB-RT-043
func TestCLISinkPathEndingInASeparator(t *testing.T) {
	d := newCell(t, fixtureG1())
	expect := func(what string, args []string, code int, name string) {
		t.Helper()
		if c, line, _ := cli(args); c != code || jsonCode(line) != name {
			t.Errorf("%s: %d %s, want %d %s", what, c, line, code, name)
		}
	}
	for _, f := range []string{"--out", "--dlq"} {
		expect(f+" nodir/ with a bad partition", set(d.args("2,2"), f, d.p("nodir")+"/"), 78, "NC-E-PARTITION")
		expect(f+" nodir// with a bad partition", set(d.args("2,2"), f, d.p("nodir")+"//"), 78, "NC-E-PARTITION")
		expect(f+" nodir/o.bin", set(d.args("2,2"), f, d.p("nodir")+"/o.bin"), 74, "NC-E-IO")
		expect(f+" nodir/ with a valid partition", set(d.args("3"), f, d.p("nodir")+"/"), 74, "NC-E-IO")
		for _, x := range []string{"sp.a", "sp.b", "egress.bin", "dlq.bin"} {
			os.Remove(d.p(x))
		}
	}
	if _, err := os.Stat(d.p("nodir")); !os.IsNotExist(err) {
		t.Error("nodir created")
	}
}

// An --in path that exists but is a directory, or cannot be opened for reading, is NC-E-IO (74)
// at step (2), before the build-time checks and before any sink file is created.
// @spec NC-LIB-RT-043
func TestCLIInputThatIsADirectoryOrUnreadable(t *testing.T) {
	d := newCell(t, fixtureG1())
	if err := os.Mkdir(d.p("indir"), 0o755); err != nil {
		t.Fatal(err)
	}
	for _, part := range []string{"3", "2,2"} {
		if c, line, _ := cli(set(d.args(part), "--in", d.p("indir"))); c != 74 || jsonCode(line) != "NC-E-IO" || !strings.Contains(line, `"stop":"error"`) {
			t.Errorf("--in directory, partition %s: %d %s", part, c, line)
		}
	}
	if os.Getuid() != 0 {
		os.Chmod(d.p("in.bin"), 0)
		for _, part := range []string{"3", "2,2"} {
			if c, line, _ := cli(d.args(part)); c != 74 || jsonCode(line) != "NC-E-IO" {
				t.Errorf("unreadable --in, partition %s: %d %s", part, c, line)
			}
		}
		os.Chmod(d.p("in.bin"), 0o644)
	}
	for _, f := range []string{"egress.bin", "dlq.bin", "sp.a", "sp.b"} {
		if _, err := os.Stat(d.p(f)); !os.IsNotExist(err) {
			t.Errorf("%s created", f)
		}
	}
}
