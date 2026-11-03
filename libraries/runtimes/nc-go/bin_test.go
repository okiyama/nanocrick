package nc

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

// buildNcGo builds cmd/nc-go (with the given build tags) into a temporary directory.
func buildNcGo(t *testing.T, tags string) string {
	t.Helper()
	goBin, err := exec.LookPath("go")
	if err != nil {
		goBin = filepath.Join(runtime.GOROOT(), "bin", "go")
	}
	out := filepath.Join(t.TempDir(), "nc-go")
	args := []string{"build", "-o", out}
	if tags != "" {
		args = append(args, "-tags", tags)
	}
	if b, err := exec.Command(goBin, append(args, "./cmd/nc-go")...).CombinedOutput(); err != nil {
		t.Fatalf("go build: %v\n%s", err, b)
	}
	return out
}

// runBin runs the binary with stdout on f and returns the exit code (-1 when killed by a
// signal), the last stderr line and the whole stderr.
func runBin(t *testing.T, bin string, stdout *os.File, env []string, args ...string) (int, string, string) {
	t.Helper()
	c := exec.Command(bin, args...)
	c.Stdout = stdout
	var errb bytes.Buffer
	c.Stderr = &errb
	c.Env = append(os.Environ(), env...)
	c.Run()
	lines := strings.Split(strings.TrimSpace(errb.String()), "\n")
	return c.ProcessState.ExitCode(), lines[len(lines)-1], errb.String()
}

// `savepoint verify` and `savepoint inspect` whose stdout write fails exit 74 NC-E-IO with the
// JSON stop line: a pipe with no reader (SIGPIPE is ignored, so the write returns EPIPE instead
// of killing the process) and a full device (ENOSPC).
// @spec NC-LIB-RT-041, NC-LIB-RT-043
func TestBinaryFailedStdoutWriteIsAnIOError(t *testing.T) {
	bin := buildNcGo(t, "")
	d := newCell(t, fixtureG1())
	if _, err := Run(d.config([]int{3}, 4096, 1024, false), fraudChain()); err != nil {
		t.Fatal(err)
	}
	for _, cmd := range []string{"verify", "inspect"} {
		r, w, err := os.Pipe()
		if err != nil {
			t.Fatal(err)
		}
		r.Close()
		code, line, all := runBin(t, bin, w, nil, "savepoint", cmd, d.p("sp.b"))
		w.Close()
		if code != 74 || jsonCode(line) != "NC-E-IO" || !strings.Contains(line, `"stop":"error"`) {
			t.Errorf("%s to a pipe with no reader: exit %d\n%s", cmd, code, all)
		}
		full, err := os.OpenFile("/dev/full", os.O_WRONLY, 0)
		if err != nil {
			t.Logf("no /dev/full: %v", err)
			continue
		}
		code, line, all = runBin(t, bin, full, nil, "savepoint", cmd, d.p("sp.b"))
		full.Close()
		if code != 74 || jsonCode(line) != "NC-E-IO" || !strings.Contains(line, `"stop":"error"`) {
			t.Errorf("%s to /dev/full: exit %d\n%s", cmd, code, all)
		}
	}
}

// A panic outside an operator call is caught at the top level and reported as NC-E-INVARIANT
// (exit 70) with the JSON stop line. The faultinject point cli_panic panics inside the command
// dispatch, before the command runs.
// @spec NC-LIB-RT-041
func TestBinaryPanicOutsideAnOperatorIsAnInvariantFailure(t *testing.T) {
	bin := buildNcGo(t, "faultinject")
	d := newCell(t, fixtureG1())
	code, line, all := runBin(t, bin, nil, []string{"NC_FAULT_POINT=cli_panic"}, d.args("3")...)
	if code != 70 || jsonCode(line) != "NC-E-INVARIANT" || !strings.Contains(line, `"stop":"error"`) || !strings.Contains(all, "nc-go: panic: ") {
		t.Fatalf("exit %d\n%s", code, all)
	}
	for _, f := range []string{"egress.bin", "dlq.bin", "sp.a"} {
		if _, err := os.Stat(d.p(f)); !os.IsNotExist(err) {
			t.Errorf("%s created: the panic precedes the command", f)
		}
	}
	// Without the build tag the point does not exist.
	plain := buildNcGo(t, "")
	if code, _, all := runBin(t, plain, nil, []string{"NC_FAULT_POINT=cli_panic"}, d.args("3")...); code != 0 {
		t.Fatalf("plain build: exit %d\n%s", code, all)
	}
}
