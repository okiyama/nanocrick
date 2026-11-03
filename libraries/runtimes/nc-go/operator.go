package nc

// Verdict is an operator verdict, a uint8 everywhere: Pass, Emit, Drop, Reject; any other value
// is a protocol violation, never narrowed, masked or clamped.
// @spec NC-LIB-ABI-060
type Verdict uint8

const (
	Pass   Verdict = 0
	Emit   Verdict = 1
	Drop   Verdict = 2
	Reject Verdict = 3
)

// OpInfo declares an operator (abi-design §9).
type OpInfo struct {
	Name                                 string
	ABIVersion                           uint32
	Layout                               uint8
	Profile                              uint16
	OwnedSlotBytes                       uint64
	OwnedScratchBytes                    uint32
	Associative, Commutative, StickyOnly bool
}

// Operator is a native Go Tier-1 operator. ApplyBatch processes recs in index order (len >= 1);
// verdicts is in/out: an operator at OpIndex > 0 skips a record whose incoming verdict is not
// Pass and leaves it unchanged. It stops at the first Reject or protocol failure and returns m
// (1..len(recs)) including that record at verdicts[m-1].
type Operator interface {
	Info() OpInfo
	ApplyBatch(ctx *OpCtx, recs []WireRecord, state *StateTable, verdicts []Verdict) int
}

// violationOf is the protocol failure, if any, of operator ctx.OpIndex returning v.
func violationOf(ctx *OpCtx, v Verdict) string {
	switch {
	case v == Pass || v == Drop:
		return ""
	case v == Emit && ctx.OpIndex+1 == ctx.OpCount:
		return ""
	case v == Emit:
		return "misplaced_emit"
	case v == Reject && ctx.OpIndex == 0:
		return ""
	case v == Reject:
		return "misplaced_reject"
	}
	return "bad_verdict"
}
