package nc

import "fmt"

// Error is a runtime error: a stable string code (NC-E-...) and its sysexits exit code.
type Error struct {
	Code     string
	ExitCode int
	Detail   string
	// HasOp is set for NC-E-OPERATOR-PROTOCOL and NC-E-OPERATOR-TRAP, with OpIndex, SequenceID
	// and Violation (bad_verdict, misplaced_emit, misplaced_reject, ownership,
	// write_before_reject, panic).
	HasOp      bool
	OpIndex    uint32
	SequenceID uint64
	Violation  string
	// Report holds this run's counters up to the halt, when the pipeline had started.
	Report *RunReport
}

// ExitCodeOf is the sysexits code of a stable error code (runtime-design §7).
func ExitCodeOf(code string) int {
	switch code {
	case "NC-OK":
		return 0
	case "NC-E-USAGE":
		return 64
	case "NC-E-INPUT-TRUNCATED", "NC-E-INPUT-MISMATCH", "NC-E-SINK-SHORT", "NC-E-SAVEPOINT-INVALID":
		return 65
	case "NC-E-INPUT-MISSING":
		return 66
	case "NC-E-IO":
		return 74
	case "NC-E-SAVEPOINT-CONFIG", "NC-E-ABI-MISMATCH", "NC-E-PROFILE-MISMATCH", "NC-E-OWNERSHIP-OVERLAP", "NC-E-PARTITION":
		return 78
	}
	return 70
}

func newErr(code string, format string, a ...any) *Error {
	return &Error{Code: code, ExitCode: ExitCodeOf(code), Detail: fmt.Sprintf(format, a...)}
}

func ioErr(what string, err error) *Error { return newErr("NC-E-IO", "%s: %v", what, err) }

func (e *Error) Error() string {
	s := fmt.Sprintf("%s (exit %d): %s", e.Code, e.ExitCode, e.Detail)
	if e.HasOp {
		s += fmt.Sprintf(" [op_index %d, sequence_id %d, violation %s]", e.OpIndex, e.SequenceID, e.Violation)
	}
	return s
}
