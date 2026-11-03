package nc

import (
	"fmt"
	"io"
	"math"
	"runtime/debug"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"
)

const usageText = `usage: nc-go run --in PATH --out PATH --dlq PATH --savepoint BASE --profile P --layout L --slots N --operators OPS --partition PART [--batch B] [--ring R] [--stop-at-epoch E] [--verify-ownership]
       nc-go savepoint verify FILE | export BASE --out FILE | inspect FILE`

// parseNum parses a non-negative decimal integer (an optional leading '+' is accepted).
func parseNum(flag, s string) (uint64, error) {
	v, err := strconv.ParseUint(strings.TrimPrefix(s, "+"), 10, 64)
	if err != nil {
		return 0, usageErr("%s expects a non-negative integer, got %q", flag, s)
	}
	return v, nil
}

func parseProfile(s string) (uint16, error) {
	switch s {
	case "account", "1":
		return ProfileAccount, nil
	case "entity", "2":
		return ProfileEntity, nil
	case "account_windowed", "3":
		return ProfileAccountWindowed, nil
	}
	return 0, usageErr("unknown --profile %s", s)
}

func parseLayout(s string) (uint8, error) {
	switch s {
	case "fraud_auth", "1":
		return LayoutFraudAuth, nil
	case "lob_order", "2":
		return LayoutLOBOrder, nil
	case "ecs_command", "3":
		return LayoutECSCommand, nil
	case "clearing_auth", "4":
		return LayoutClearingAuth, nil
	case "clearing_settle", "5":
		return LayoutClearingSettle, nil
	}
	return 0, usageErr("unknown --layout %s", s)
}

// parsePartitionEntry parses one --partition entry. Anything but a decimal integer is a usage
// error; an entry too large for uint64 saturates, so the build-time partition check (exit 78)
// rejects it rather than the parser (runtime-design §3, §7).
// @spec NC-LIB-RT-003
func parsePartitionEntry(s string) (int, error) {
	v, err := strconv.ParseUint(strings.TrimPrefix(s, "+"), 10, 64)
	if err != nil {
		if ne, ok := err.(*strconv.NumError); ok && ne.Err == strconv.ErrRange {
			return clampInt(math.MaxUint64), nil
		}
		return 0, usageErr("--partition expects non-negative integers, got %q", s)
	}
	return clampInt(v), nil
}

// clampInt converts a parsed count to int; values beyond any valid size stay invalid.
func clampInt(v uint64) int {
	if v > 1<<40 {
		return 1 << 40
	}
	return int(v)
}

// runFlags are the `run` flags that take a value.
var runFlags = map[string]bool{"--in": true, "--out": true, "--dlq": true, "--savepoint": true, "--profile": true, "--layout": true,
	"--slots": true, "--operators": true, "--partition": true, "--topology-stages": true, "--batch": true, "--ring": true,
	"--stop-at-epoch": true}

// parseRun parses `run` flags; every failure is a usage error (exit 64), including
// --operator-impl, which only nc-rust accepts.
// @spec NC-LIB-RT-040, NC-LIB-RT-004
func parseRun(args []string) (Config, []Operator, error) {
	cfg := Config{BatchSize: 4096, RingCapacity: 1024}
	var in, out, dlq, sp, slots, ops, part *string
	var prof, lay bool
	var opNames []string
	stopSet := false
	for i := 0; i < len(args); i++ {
		flag := args[i]
		if flag == "--verify-ownership" {
			cfg.VerifyOwnership = true
			continue
		}
		if flag == "--operator-impl" {
			return cfg, nil, usageErr("--operator-impl is accepted only by nc-rust")
		}
		if !runFlags[flag] {
			return cfg, nil, usageErr("unknown flag %s", flag)
		}
		if i+1 >= len(args) {
			return cfg, nil, usageErr("%s needs a value", flag)
		}
		i++
		v := args[i]
		var err error
		switch flag {
		case "--in":
			in = &v
		case "--out":
			out = &v
		case "--dlq":
			dlq = &v
		case "--savepoint":
			sp = &v
		case "--profile":
			cfg.Profile, err = parseProfile(v)
			prof = true
		case "--layout":
			cfg.Layout, err = parseLayout(v)
			lay = true
		case "--slots":
			slots = &v
		case "--operators":
			ops = &v
		case "--partition":
			part = &v
		case "--topology-stages":
			var p string
			switch v {
			case "1":
				p = "3"
			case "2":
				p = "2,1"
			case "3":
				p = "1,1,1"
			default:
				return cfg, nil, usageErr("--topology-stages expects 1, 2 or 3, got %s", v)
			}
			part = &p
		case "--batch":
			var b uint64
			b, err = parseNum(flag, v)
			cfg.BatchSize = clampInt(b)
		case "--ring":
			var r uint64
			r, err = parseNum(flag, v)
			cfg.RingCapacity = clampInt(r)
		case "--stop-at-epoch":
			cfg.StopAtEpoch, err = parseNum(flag, v)
			stopSet = true
		}
		if err != nil {
			return cfg, nil, err
		}
	}
	for _, r := range []struct {
		v    *string
		flag string
	}{{in, "--in"}, {out, "--out"}, {dlq, "--dlq"}, {sp, "--savepoint"}} {
		if r.v == nil {
			return cfg, nil, usageErr("%s is required", r.flag)
		}
	}
	cfg.In, cfg.Out, cfg.DLQ, cfg.Savepoint = *in, *out, *dlq, *sp
	if !prof {
		return cfg, nil, usageErr("--profile is required")
	}
	if !lay {
		return cfg, nil, usageErr("--layout is required")
	}
	if slots == nil {
		return cfg, nil, usageErr("--slots is required")
	}
	n, err := parseNum("--slots", *slots)
	if err != nil {
		return cfg, nil, err
	}
	cfg.SlotCount = n
	if ops == nil {
		return cfg, nil, usageErr("--operators is required")
	}
	for _, s := range strings.Split(*ops, ",") {
		opNames = append(opNames, strings.TrimSpace(s))
	}
	if part == nil {
		return cfg, nil, usageErr("--partition is required")
	}
	for _, s := range strings.Split(*part, ",") {
		x, err := parsePartitionEntry(strings.TrimSpace(s))
		if err != nil {
			return cfg, nil, err
		}
		cfg.Partition = append(cfg.Partition, x)
	}
	switch {
	case cfg.SlotCount == 0 || cfg.SlotCount > 1<<32:
		return cfg, nil, usageErr("--slots %d is outside 1..=2^32", cfg.SlotCount)
	case cfg.BatchSize == 0 || cfg.BatchSize > 1<<20:
		return cfg, nil, usageErr("--batch %d is outside 1..=2^20", cfg.BatchSize)
	case cfg.RingCapacity == 0 || cfg.RingCapacity&(cfg.RingCapacity-1) != 0 || cfg.RingCapacity > 1<<20:
		return cfg, nil, usageErr("--ring %d is not a power of two in 1..=2^20", cfg.RingCapacity)
	case stopSet && cfg.StopAtEpoch == 0:
		return cfg, nil, usageErr("--stop-at-epoch must be > 0")
	}
	chain := make([]Operator, 0, len(opNames))
	for _, name := range opNames {
		op, ok := FraudByName(name)
		if !ok {
			return cfg, nil, usageErr("unknown operator %s", name)
		}
		chain = append(chain, op)
	}
	return cfg, chain, nil
}

func savepointCmd(args []string, stdout io.Writer) error {
	var line string
	switch {
	case len(args) == 2 && args[0] == "verify":
		h, err := Verify(args[1])
		if err != nil {
			return err
		}
		line = fmt.Sprintf(`{"valid":true,"epoch_id":%d}`, h.EpochID)
	case len(args) == 2 && args[0] == "inspect":
		s, err := Inspect(args[1])
		if err != nil {
			return err
		}
		line = s
	case len(args) == 4 && args[0] == "export" && args[2] == "--out":
		_, err := Export(args[1], args[3])
		return err
	default:
		return usageErr("%s", usageText)
	}
	if _, err := fmt.Fprintln(stdout, line); err != nil {
		return ioErr("stdout", err)
	}
	return nil
}

func jsonLine(code string, r *RunReport, stop string, elapsed time.Duration, e *Error) string {
	if r == nil {
		r = &RunReport{}
	}
	s := fmt.Sprintf(`{"code":"%s","records_in":%d,"records_out":%d,"records_dlq":%d,"records_dropped":%d,"records_control":%d,`+
		`"epochs_committed":%d,"last_epoch":%d,"stop":"%s","elapsed_ns":%d`, code, r.RecordsIn, r.RecordsOut, r.RecordsDLQ,
		r.RecordsDropped, r.RecordsControl, r.EpochsCommitted, r.LastEpoch, stop, elapsed.Nanoseconds())
	if e != nil && e.HasOp {
		s += fmt.Sprintf(`,"op_index":%d,"sequence_id":%d,"violation":"%s"`, e.OpIndex, e.SequenceID, e.Violation)
	}
	return s + "}"
}

// Main is the nc-go CLI (runtime-design §7): it runs a command, writes the one-line JSON stop
// report to stderr and returns the process exit code. An argument that is not valid UTF-8 is a
// usage error (exit 64); a panic outside an operator call is NC-E-INVARIANT (exit 70).
// @spec NC-LIB-RT-040, NC-LIB-RT-041, NC-LIB-RT-043, NC-LIB-STATE-038
func Main(args []string, stdout, stderr io.Writer) (code int) {
	t0 := time.Now()
	defer func() {
		if r := recover(); r != nil {
			fmt.Fprintf(stderr, "nc-go: panic: %v\n%s", r, debug.Stack())
			fmt.Fprintln(stderr, jsonLine("NC-E-INVARIANT", nil, "error", time.Since(t0), nil))
			code = 70
		}
	}()
	var rep *RunReport
	var err error
	bad := -1
	for i, a := range args {
		if !utf8.ValidString(a) {
			bad = i
			break
		}
	}
	faultCLIPanic()
	switch {
	case bad >= 0:
		err = usageErr("argument %d is not valid UTF-8: %q", bad+1, args[bad])
	case len(args) > 0 && args[0] == "run":
		var cfg Config
		var ops []Operator
		cfg, ops, err = parseRun(args[1:])
		if err == nil {
			var r RunReport
			r, err = Run(cfg, ops)
			rep = &r
		}
	case len(args) > 0 && args[0] == "savepoint":
		err = savepointCmd(args[1:], stdout)
	default:
		err = usageErr("%s", usageText)
	}
	elapsed := time.Since(t0)
	if err == nil {
		stop := "end_of_input" // commands without a stream
		if rep != nil {
			stop = rep.Stop.String()
		}
		fmt.Fprintln(stderr, jsonLine("NC-OK", rep, stop, elapsed, nil))
		return 0
	}
	e := asError(err)
	fmt.Fprintf(stderr, "nc-go: %v\n", e)
	fmt.Fprintln(stderr, jsonLine(e.Code, e.Report, "error", elapsed, e))
	return e.ExitCode
}
