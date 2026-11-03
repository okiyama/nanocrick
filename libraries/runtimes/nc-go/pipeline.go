package nc

import (
	"errors"
	"fmt"
	"math"
	"sync"
	"sync/atomic"
)

// Config configures one run (runtime-design §6.2). StopAtEpoch 0 means no stop epoch; a nil
// Partition is one stage holding the whole chain.
type Config struct {
	In, Out, DLQ, Savepoint string
	SlotCount               uint64
	Profile                 uint16
	Layout                  uint8
	Partition               []int
	BatchSize, RingCapacity int
	StopAtEpoch             uint64
	VerifyOwnership         bool
}

// fate is where a record stands in the chain (runtime-design §2).
type fate uint8

const (
	fateLive fate = iota
	fateDead      // dead-lettered; rec holds the DLQ form
	fateDoneEmit
	fateDoneDrop
	fateTick
	fateEndOfStream
)

// msgKind distinguishes records from the stream events that travel the rings in order with them.
type msgKind uint8

const (
	kindRec        msgKind = iota
	kindBarrier            // a valid CHECKPOINT
	kindEndOfInput         // clean end of input at a record boundary
	kindTruncated          // end of input with a partial trailing record
)

// envelope is one ring element: the record, its absolute ingress position and its fate.
type envelope struct {
	rec   WireRecord
	index uint64
	fate  fate
	kind  msgKind
}

// boundary: nothing after it belongs in the same sub-batch.
func (e *envelope) boundary() bool { return e.kind != kindRec || e.fate == fateEndOfStream }

// ackMsg is the terminal stage's completion signal to stage 0 after a barrier.
type ackMsg struct {
	epoch uint64
	stop  bool
}

// errAborted: the stage stopped because another stage stopped or failed.
var errAborted = errors.New("aborted")

// stageFault is a stage's failure, at a record (hasIndex) or not. limit is the ingress index
// from which other stages stop processing: the faulting record's index, the next ingress index
// for a source failure (every record before it was handed on), and 0 for any other failure.
type stageFault struct {
	err      *Error
	index    uint64
	hasIndex bool
	limit    uint64
}

func (f *stageFault) Error() string { return f.err.Error() }

func (f *stageFault) key() uint64 {
	if f.hasIndex {
		return f.index
	}
	return math.MaxUint64
}

func asError(err error) *Error {
	if e, ok := err.(*Error); ok {
		return e
	}
	if f, ok := err.(*stageFault); ok {
		return f.err
	}
	return newErr("NC-E-IO", "%v", err)
}

type stageOp struct {
	op   Operator
	info OpInfo
	ctx  OpCtx
	// checkSlot: slot bytes compared around each call under --verify-ownership.
	checkSlot uint64
}

// ingress is stage 0's source reader and host validation.
type ingress struct {
	src       Source
	buf       []WireRecord
	pos, n    int
	nextIndex uint64
	vctx      ValidationCtx
	done      bool
}

type counters struct {
	in, out, dlq, dropped, control, epochs, lastCommitted uint64
}

// terminal is the last stage's sinks and committer.
type terminal struct {
	sink, dlq      Sink
	store          *store
	outBuf, dlqBuf []WireRecord
	c              counters
	stopAt         uint64
	ack            chan ackMsg
	stopped        bool
	stop           StopReason
}

type stage struct {
	p      *pipeline
	idx    int
	in     *ingress      // stage 0
	inRing chan envelope // stages after 0
	out    chan envelope // every stage but the terminal one
	ack    chan ackMsg   // stage 0 of a multi-stage pipeline
	term   *terminal     // the terminal stage
	// gone is closed when this stage's goroutine ends; outGone is the next stage's, termGone the
	// terminal stage's (stage 0 of a multi-stage pipeline).
	gone, outGone, termGone chan struct{}
	// cut: the input ring delivered an element at or after the earliest fault's limit.
	cut      bool
	ops      []stageOp
	last     bool
	bitmap   *dirtyBitmap
	verify   bool
	batchMax int
	batch    []envelope
	recs     []WireRecord
	verdicts []Verdict
	incoming []Verdict
	live     []int
}

type pipeline struct {
	state         *StateTable
	stages        []*stage
	bitmaps       []*dirtyBitmap
	start         uint64
	restoredEpoch uint64
	// halted is set once any stage fails; the terminal stage then writes and commits nothing.
	halted atomic.Bool
	// faultMin is the smallest limit over the stages' faults (MaxUint64 while none): no stage
	// processes an element at or after it.
	faultMin atomic.Uint64
	truncErr *Error
	// onStageStart, when set (tests), is called first on each stage's goroutine.
	onStageStart func(stage int)
}

// fail records a fault with the given limit and marks the run halted.
func (p *pipeline) fail(limit uint64) {
	for {
		cur := p.faultMin.Load()
		if limit >= cur || p.faultMin.CompareAndSwap(cur, limit) {
			break
		}
	}
	p.halted.Store(true)
}

// past reports whether m lies at or after the earliest fault's limit.
func (p *pipeline) past(m *envelope) bool {
	return (m.kind == kindRec || m.kind == kindBarrier) && m.index >= p.faultMin.Load()
}

func usageErr(format string, a ...any) *Error { return newErr("NC-E-USAGE", format, a...) }

// checkUsage is the usage checks (exit 64) of NC-LIB-RT-004.
// @spec NC-LIB-RT-004
func checkUsage(cfg *Config, ops []Operator) error {
	switch {
	case cfg.SlotCount == 0 || cfg.SlotCount > 1<<32:
		return usageErr("slot_count %d is outside 1..=2^32", cfg.SlotCount)
	case cfg.BatchSize <= 0 || cfg.BatchSize > 1<<20:
		return usageErr("batch_size %d is outside 1..=2^20", cfg.BatchSize)
	case cfg.RingCapacity <= 0 || cfg.RingCapacity&(cfg.RingCapacity-1) != 0 || cfg.RingCapacity > 1<<20:
		return usageErr("ring_capacity %d is not a power of two in 1..=2^20", cfg.RingCapacity)
	case cfg.Savepoint == "":
		return usageErr("savepoint base is required")
	case len(ops) == 0:
		return usageErr("the operator chain is empty")
	}
	if cfg.Partition == nil {
		cfg.Partition = []int{len(ops)}
	}
	return nil
}

// checkBuild is the build-time configuration checks (exit 78), in the order partition, ABI,
// profile and layout, ownership.
// @spec NC-LIB-RT-001, NC-LIB-RT-003, NC-LIB-ABI-051, NC-LIB-ABI-052
func checkBuild(cfg *Config, ops []Operator) ([]OpInfo, error) {
	n := len(ops)
	// Overflow-free: every entry in 1..=n and a running sum that never passes n.
	sum, ok := 0, true
	for _, x := range cfg.Partition {
		if x <= 0 || x > n || sum > n-x {
			ok = false
			break
		}
		sum += x
	}
	if !ok || sum != n {
		return nil, newErr("NC-E-PARTITION", "partition %v does not split a chain of %d operators", cfg.Partition, n)
	}
	infos := make([]OpInfo, n)
	for k, op := range ops {
		infos[k] = op.Info()
	}
	for k, i := range infos {
		if i.ABIVersion != ABIVersion {
			return nil, newErr("NC-E-ABI-MISMATCH", "operator %d (%s) reports ABI version %d", k, i.Name, i.ABIVersion)
		}
	}
	for k, i := range infos {
		if i.Layout != cfg.Layout || i.Profile != cfg.Profile {
			return nil, newErr("NC-E-PROFILE-MISMATCH", "operator %d (%s) declares layout %d profile %d; pipeline is layout %d profile %d",
				k, i.Name, i.Layout, i.Profile, cfg.Layout, cfg.Profile)
		}
	}
	if n > 16 {
		return nil, newErr("NC-E-OWNERSHIP-OVERLAP", "chain of %d operators exceeds the 16 op_scratch bytes", n)
	}
	for k, a := range infos {
		if a.OwnedScratchBytes&^(1<<k) != 0 {
			return nil, newErr("NC-E-OWNERSHIP-OVERLAP", "operator %d (%s) claims scratch bytes %#x, only byte %d is allowed", k, a.Name, a.OwnedScratchBytes, k)
		}
		for j := k + 1; j < n; j++ {
			if o := a.OwnedSlotBytes & infos[j].OwnedSlotBytes; o != 0 {
				return nil, newErr("NC-E-OWNERSHIP-OVERLAP", "operators %d and %d both own slot bytes %#x", k, j, o)
			}
		}
	}
	return infos, nil
}

func isCommittedBarrier(r *WireRecord, epoch uint64) bool {
	return crcOK(r) && r.StatusFlag == StatusCheckpoint && controlFieldsZero(r) && r.SequenceID == epoch
}

// checkIngress restores the ingress cursor: it verifies the barrier before the cursor, seeks
// the source to the cursor and returns the absolute ingress_index to resume at (0 when fresh).
// @spec NC-LIB-STATE-036, NC-LIB-STATE-039, NC-LIB-STATE-043
func checkIngress(src Source, h *SavepointHeader) (uint64, error) {
	if h == nil {
		return 0, src.Seek(0)
	}
	off := h.IngressRecordOffset
	if n, ok := src.LenRecords(); ok && n < off {
		return 0, newErr("NC-E-INPUT-MISMATCH", "ingress holds fewer than %d records", off)
	}
	if h.EpochID > 0 {
		if off == 0 {
			return 0, newErr("NC-E-INPUT-MISMATCH", "savepoint with epoch > 0 has ingress_record_offset 0")
		}
		if err := src.Seek(off - 1); err != nil {
			return 0, err
		}
		one := make([]WireRecord, 1)
		got, err := src.Pull(one)
		if err != nil {
			if e, ok := err.(*Error); ok && e.Code == "NC-E-INPUT-TRUNCATED" {
				got = 0
			} else {
				return 0, err
			}
		}
		if got != 1 || !isCommittedBarrier(&one[0], h.EpochID) {
			return 0, newErr("NC-E-INPUT-MISMATCH", "record %d is not the CHECKPOINT of epoch %d", off-1, h.EpochID)
		}
	}
	return off, src.Seek(off)
}

// prepareSinks restores the sinks to the committed offsets: 0 on a fresh start; on a restore,
// each sink must hold at least its committed records and is truncated to them.
// @spec NC-LIB-STATE-030, NC-LIB-STATE-037
func prepareSinks(sink, dlq Sink, h *SavepointHeader) error {
	var offs [2]uint64
	if h != nil {
		offs = [2]uint64{h.EgressRecordOffset, h.DLQRecordOffset}
	}
	for i, s := range []Sink{sink, dlq} {
		n, err := s.LenRecords()
		if err != nil {
			return err
		}
		if n < offs[i] {
			return newErr("NC-E-SINK-SHORT", "%s holds %d records, committed offset is %d", [2]string{"egress", "DLQ"}[i], n, offs[i])
		}
	}
	if err := sink.Truncate(offs[0]); err != nil {
		return err
	}
	return dlq.Truncate(offs[1])
}

// Run runs the pipeline of cfg over files, in the error precedence of runtime-design §7: usage
// (64), input missing (66), sink directory missing (74), build-time configuration (78), restore
// (65, 70, 78), then --stop-at-epoch at or below the restored epoch (64). Sink files are created
// only by the restore. An error is an *Error.
// @spec NC-LIB-RT-043, NC-LIB-RT-010
func Run(cfg Config, ops []Operator) (RunReport, error) {
	if err := checkUsage(&cfg, ops); err != nil {
		return RunReport{Stop: StopError}, err
	}
	src, err := OpenFileSource(cfg.In)
	if err != nil {
		return RunReport{Stop: StopError}, err
	}
	defer src.Close()
	sink, err := OpenFileSinkLazy(cfg.Out)
	if err != nil {
		return RunReport{Stop: StopError}, err
	}
	defer sink.Close()
	dlq, err := OpenFileSinkLazy(cfg.DLQ)
	if err != nil {
		return RunReport{Stop: StopError}, err
	}
	defer dlq.Close()
	return run(cfg, src, sink, dlq, ops)
}

func run(cfg Config, src Source, sink, dlq Sink, ops []Operator) (RunReport, error) {
	p, err := newPipeline(cfg, src, sink, dlq, ops)
	if err != nil {
		if e, ok := err.(*Error); ok && e.Report != nil {
			return *e.Report, err
		}
		return RunReport{Stop: StopError}, err
	}
	return p.execute()
}

// newPipeline checks the configuration, restores state and the cursors, and builds the stages.
// An error after a successful restore carries the restored epoch as last_epoch.
// @spec NC-LIB-RT-004, NC-LIB-RT-041
func newPipeline(cfg Config, src Source, sink, dlq Sink, ops []Operator) (*pipeline, error) {
	if err := checkUsage(&cfg, ops); err != nil {
		return nil, err
	}
	infos, err := checkBuild(&cfg, ops)
	if err != nil {
		return nil, err
	}
	st := NewStateTable(cfg.SlotCount)
	sp, h, err := openStore(cfg.Savepoint, cfg.SlotCount, cfg.Profile, st)
	if err != nil {
		return nil, err
	}
	var restored uint64
	if h != nil {
		restored = h.EpochID
	}
	// From here on every exit reports the restored epoch as last_epoch (runtime-design §7).
	afterRestore := func(err error) (*pipeline, error) {
		e := asError(err)
		if e.Report == nil {
			e.Report = &RunReport{LastEpoch: restored, Stop: StopError}
		}
		return nil, e
	}
	start, err := checkIngress(src, h)
	if err != nil {
		return afterRestore(err)
	}
	if err := prepareSinks(sink, dlq, h); err != nil {
		return afterRestore(err)
	}
	if cfg.StopAtEpoch != 0 && cfg.StopAtEpoch <= restored {
		return afterRestore(usageErr("--stop-at-epoch %d is not after the restored epoch %d", cfg.StopAtEpoch, restored))
	}

	n, nStages, b := len(ops), len(cfg.Partition), cfg.BatchSize
	p := &pipeline{state: st, start: start, restoredEpoch: restored}
	p.faultMin.Store(math.MaxUint64)
	var allOwned uint64
	for _, i := range infos {
		allOwned |= i.OwnedSlotBytes
	}
	k := 0
	for si, size := range cfg.Partition {
		s := &stage{p: p, idx: si, last: si == nStages-1, gone: make(chan struct{}), bitmap: newDirtyBitmap(cfg.SlotCount), verify: cfg.VerifyOwnership,
			batchMax: b, batch: make([]envelope, 0, b+1), recs: make([]WireRecord, 0, b), verdicts: make([]Verdict, 0, b),
			incoming: make([]Verdict, 0, b), live: make([]int, 0, b)}
		var stageOwned uint64
		for j := k; j < k+size; j++ {
			stageOwned |= infos[j].OwnedSlotBytes
		}
		for j := k; j < k+size; j++ {
			check := ^infos[j].OwnedSlotBytes
			if nStages > 1 {
				check = ^allOwned | (stageOwned &^ infos[j].OwnedSlotBytes)
			}
			s.ops = append(s.ops, stageOp{op: ops[j], info: infos[j], checkSlot: check,
				ctx: OpCtx{EpochID: restored, OpIndex: uint32(j), OpCount: uint32(n), ABIVersion: ABIVersion}})
		}
		k += size
		p.stages = append(p.stages, s)
		p.bitmaps = append(p.bitmaps, s.bitmap)
	}
	p.stages[0].in = &ingress{src: src, buf: make([]WireRecord, b), nextIndex: start,
		vctx: ValidationCtx{LayoutID: cfg.Layout, SlotCount: cfg.SlotCount, LastCommittedEpoch: restored}}
	for i := 1; i < nStages; i++ {
		ring := make(chan envelope, cfg.RingCapacity)
		p.stages[i-1].out, p.stages[i].inRing = ring, ring
		p.stages[i-1].outGone = p.stages[i].gone
	}
	t := &terminal{sink: sink, dlq: dlq, store: sp, outBuf: make([]WireRecord, 0, b), dlqBuf: make([]WireRecord, 0, b),
		c: counters{lastCommitted: restored}, stopAt: cfg.StopAtEpoch}
	if nStages > 1 {
		t.ack = make(chan ackMsg, 1)
		p.stages[0].ack = t.ack
		p.stages[0].termGone = p.stages[nStages-1].gone
	}
	p.stages[nStages-1].term = t
	return p, nil
}

// execute runs every stage in its own goroutine and gathers the outcome: the fault at the
// earliest ingress position decides the error (runtime-design §3 fault selection). A stage
// closes its output ring and its exit channel in a deferred call, so a stage goroutine that
// ends by runtime.Goexit leaves no other stage blocked; that ends the run as NC-E-INVARIANT.
// @spec NC-LIB-RT-010, NC-LIB-RT-020, NC-LIB-RT-021, NC-LIB-RT-022, NC-LIB-RT-023, NC-LIB-RT-025, NC-LIB-RT-026, NC-LIB-ABI-062
func (p *pipeline) execute() (RunReport, error) {
	errs := make([]error, len(p.stages))
	var wg sync.WaitGroup
	for i, s := range p.stages {
		wg.Add(1)
		go func() {
			defer wg.Done()
			returned := false
			defer func() {
				if !returned {
					p.fail(0)
				}
				if s.out != nil {
					close(s.out)
				}
				close(s.gone)
			}()
			if p.onStageStart != nil {
				p.onStageStart(i)
			}
			errs[i] = s.loop()
			returned = true
		}()
	}
	wg.Wait()

	var primary *stageFault
	for _, err := range errs {
		if f, ok := err.(*stageFault); ok && (primary == nil || f.key() < primary.key()) {
			primary = f
		}
	}
	t := p.stages[len(p.stages)-1].term
	rep := RunReport{RecordsIn: t.c.in, RecordsOut: t.c.out, RecordsDLQ: t.c.dlq, RecordsDropped: t.c.dropped,
		RecordsControl: t.c.control, EpochsCommitted: t.c.epochs, LastEpoch: p.restoredEpoch, Stop: StopError}
	if t.c.epochs > 0 {
		rep.LastEpoch = t.c.lastCommitted
	}
	if primary != nil {
		if primary.hasIndex {
			rep.RecordsIn = primary.index - p.start + 1
		}
		r := rep
		primary.err.Report = &r
		return rep, primary.err
	}
	if !t.stopped {
		e := newErr("NC-E-INVARIANT", "pipeline stages stopped without a stop reason")
		r := rep
		e.Report = &r
		return rep, e
	}
	rep.Stop = t.stop
	return rep, nil
}

// loop runs the stage until it finishes; a panic outside an operator call is NC-E-INVARIANT.
func (s *stage) loop() (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = &stageFault{err: newErr("NC-E-INVARIANT", "stage %d panicked: %v", s.idx, r)}
		}
		if f, ok := err.(*stageFault); ok {
			s.p.fail(f.limit)
		}
	}()
	for {
		done, err := s.step()
		if err != nil {
			return err
		}
		if done {
			return nil
		}
	}
}

// step runs one sub-batch: input, the stage's operators, then forward to the next stage or,
// at the terminal stage, write, count and commit. It reports true when the stage has finished.
//
// After another stage's fault the stage still finishes the records already handed to it that
// precede the earliest fault (runtime-design §3), so the fault with the smallest ingress index is
// found whatever the timing; it stops at the first element at or after that fault.
func (s *stage) step() (bool, error) {
	s.batch = s.batch[:0]
	if s.in != nil && s.in.nextIndex >= s.p.faultMin.Load() {
		return true, errAborted
	}
	if err := s.next(); err != nil {
		return true, err
	}
	if len(s.batch) == 0 {
		if s.cut {
			return true, errAborted
		}
		return true, nil
	}
	if err := s.process(); err != nil {
		return true, s.forwardBeforeFault(err)
	}
	if s.term != nil {
		done, err := s.term.handle(s)
		if err == nil && !done && s.cut {
			return true, errAborted
		}
		return done, err
	}
	lastE := &s.batch[len(s.batch)-1]
	barrier := lastE.kind == kindBarrier
	end := lastE.boundary() && !barrier
	epoch := lastE.rec.SequenceID
	for i := range s.batch {
		select {
		case s.out <- s.batch[i]:
		case <-s.outGone:
			return true, errAborted
		}
	}
	if s.cut {
		return true, errAborted
	}
	if barrier {
		if s.ack == nil {
			s.setEpoch(epoch)
		} else {
			select {
			case a := <-s.ack:
				if a.stop {
					return true, nil
				}
				s.committed(a.epoch)
			case <-s.termGone:
				return true, errAborted
			}
		}
	}
	return end, nil
}

// forwardBeforeFault handles a fault in a non-terminal stage: it halts the run first, so the
// terminal stage writes nothing further, then forwards the records before the faulting one,
// whose fates process has set, so later stages still run over them (runtime-design §3).
func (s *stage) forwardBeforeFault(err error) error {
	f, ok := err.(*stageFault)
	if !ok || !f.hasIndex || s.term != nil {
		return err
	}
	s.p.fail(f.limit)
	for i := range s.batch {
		if s.batch[i].kind != kindRec || s.batch[i].index >= f.index {
			break
		}
		select {
		case s.out <- s.batch[i]:
		case <-s.outGone:
			return err
		}
	}
	return err
}

func (s *stage) setEpoch(e uint64) {
	for i := range s.ops {
		s.ops[i].ctx.EpochID = e
	}
}

// committed records a commit of epoch e: the regression check of stage 0 and every OpCtx.
func (s *stage) committed(e uint64) {
	if s.in != nil {
		s.in.vctx.LastCommittedEpoch = e
	}
	s.setEpoch(e)
}

// next fills s.batch with the next sub-batch. A ring stage blocks on its input ring alone: the
// stage before it always sends or closes the ring (it closes it when it stops), so the stage
// drains every element handed to it; it stops taking elements at the earliest fault's limit.
func (s *stage) next() error {
	if s.in != nil {
		return s.in.next(s)
	}
	m, ok := <-s.inRing
	if !ok {
		return errAborted
	}
	if s.p.past(&m) {
		s.cut = true
		return nil
	}
	s.batch = append(s.batch, m)
	boundary := m.boundary()
	for !boundary && len(s.batch) < s.batchMax {
		select {
		case m, ok := <-s.inRing:
			if !ok {
				return nil
			}
			if s.p.past(&m) {
				s.cut = true
				return nil
			}
			s.batch = append(s.batch, m)
			boundary = m.boundary()
		default:
			return nil
		}
	}
	return nil
}

// next is stage 0's sub-batch: validated records up to a barrier, END_OF_STREAM, end of input
// or the end of the read buffer.
// @spec NC-LIB-RT-020, NC-LIB-RT-024, NC-LIB-RT-025, NC-LIB-RT-026
func (in *ingress) next(s *stage) error {
	if in.done {
		return nil
	}
	if in.pos == in.n {
		in.pos, in.n = 0, 0
		n, err := in.src.Pull(in.buf)
		if err != nil {
			if e, ok := err.(*Error); ok && e.Code == "NC-E-INPUT-TRUNCATED" {
				in.done = true
				s.p.truncErr = e
				s.batch = append(s.batch, envelope{kind: kindTruncated})
				return nil
			}
			return &stageFault{err: asError(err), limit: in.nextIndex}
		}
		if n == 0 {
			in.done = true
			s.batch = append(s.batch, envelope{kind: kindEndOfInput})
			return nil
		}
		in.n = n
	}
	for in.pos < in.n {
		rec := &in.buf[in.pos]
		in.pos++
		idx := in.nextIndex
		in.nextIndex++
		if reason := Validate(rec, &in.vctx); reason != 0 {
			s.batch = append(s.batch, envelope{rec: *rec, index: idx, fate: fateDead})
			ToDLQForm(&s.batch[len(s.batch)-1].rec, NCDLQOpHost, reason)
			continue
		}
		switch rec.StatusFlag {
		case StatusNormal:
			s.batch = append(s.batch, envelope{rec: *rec, index: idx, fate: fateLive})
		case StatusTick:
			s.batch = append(s.batch, envelope{rec: *rec, index: idx, fate: fateTick})
		case StatusEndOfStream:
			in.done = true
			s.batch = append(s.batch, envelope{rec: *rec, index: idx, fate: fateEndOfStream})
			return nil
		case StatusCheckpoint:
			s.batch = append(s.batch, envelope{rec: *rec, index: idx, kind: kindBarrier})
			return nil
		}
	}
	return nil
}

func (s *stage) protocol(k uint32, seq, index uint64, code, violation string) error {
	e := newErr(code, "operator %d: %s on sequence_id %d", k, violation, seq)
	e.HasOp, e.OpIndex, e.SequenceID, e.Violation = true, k, seq, violation
	return &stageFault{err: e, index: index, hasIndex: true, limit: index}
}

// call runs one ApplyBatch under recover: a panic in a Tier-1 operator is NC-E-OPERATOR-TRAP.
func (s *stage) call(so *stageOp, start, n int) (m int, panicked any) {
	defer func() {
		if r := recover(); r != nil {
			panicked = r
		}
	}()
	return so.op.ApplyBatch(&so.ctx, s.recs[start:start+n], s.p.state, s.verdicts[start:start+n]), nil
}

func slotDiffers(a, b *[64]byte, mask uint64) bool {
	for i := 0; i < 64; i++ {
		if mask>>i&1 == 1 && a[i] != b[i] {
			return true
		}
	}
	return false
}

// recDiffers compares all 128 record bytes except the op_scratch bytes in ownedScratch.
func recDiffers(a, b *WireRecord, ownedScratch uint32) bool {
	x, y := a.Bytes(), b.Bytes()
	for i := 0; i < WireRecordSize; i++ {
		if i >= 48 && i < 64 && ownedScratch>>(i-48)&1 == 1 {
			continue
		}
		if x[i] != y[i] {
			return true
		}
	}
	return false
}

// process is operator-major execution of one sub-batch over its LIVE records. When an operator
// faults at the batch's live record r, the stage's later operators still run over records
// [0, r), and an earlier fault among them replaces it (runtime-design §3); the fates of the
// records before the reported fault are set, so a non-terminal stage can forward them.
// @spec NC-LIB-RT-014, NC-LIB-RT-016, NC-LIB-RT-017, NC-LIB-RT-013, NC-LIB-ABI-053, NC-LIB-ABI-054, NC-LIB-ABI-055, NC-LIB-ABI-059, NC-LIB-ABI-060, NC-LIB-STATE-003
func (s *stage) process() error {
	s.live, s.recs = s.live[:0], s.recs[:0]
	for i := range s.batch {
		e := &s.batch[i]
		if e.kind == kindRec && e.fate == fateLive {
			s.live = append(s.live, i)
			s.recs = append(s.recs, e.rec)
			s.bitmap.mark(e.rec.DomainID)
		}
	}
	n := len(s.live)
	if n == 0 {
		return nil
	}
	s.verdicts = s.verdicts[:n]
	for i := range s.verdicts {
		s.verdicts[i] = Pass
	}
	// limit: the stage's operators still run over live records [0, limit).
	limit := n
	var fault *stageFault
	for oi := range s.ops {
		if limit == 0 {
			break
		}
		if f, r := s.runOp(&s.ops[oi], limit); f != nil {
			fault, limit = f, r
		}
	}
	for li, bi := range s.live[:limit] {
		e := &s.batch[bi]
		switch s.verdicts[li] {
		case Pass:
			if s.last {
				e.fate = fateDoneDrop
			} else {
				e.rec = s.recs[li]
			}
		case Drop:
			e.fate = fateDoneDrop
		case Emit:
			e.rec, e.fate = s.recs[li], fateDoneEmit
		case Reject:
			ToDLQForm(&e.rec, 0, DLQOperatorReject)
			e.fate = fateDead
		}
	}
	if fault != nil {
		return fault
	}
	return nil
}

// runOp runs one operator over live records [0, n) and returns its first fault, if any, with the
// faulting record's position r (< n).
func (s *stage) runOp(so *stageOp, n int) (*stageFault, int) {
	st := s.p.state
	k := so.ctx.OpIndex
	at := func(r int, code, violation string) (*stageFault, int) {
		return s.protocol(k, s.recs[r].SequenceID, s.batch[s.live[r]].index, code, violation).(*stageFault), r
	}
	s.incoming = append(s.incoming[:0], s.verdicts[:n]...)
	for start := 0; start < n; {
		ln := n - start
		if s.verify {
			ln = 1
			if s.incoming[start] != Pass {
				start++
				continue
			}
		}
		var recBefore WireRecord
		var slotBefore [64]byte
		domain := s.recs[start].DomainID
		if s.verify {
			recBefore = s.recs[start]
			slotBefore = st.readMasked(domain, so.checkSlot|so.info.OwnedSlotBytes)
		}
		m, panicked := s.call(so, start, ln)
		if panicked != nil {
			f, r := at(start, "NC-E-OPERATOR-TRAP", "panic")
			f.err.Detail += fmt.Sprintf(": %v", panicked)
			return f, r
		}
		if m < 1 || m > ln {
			return at(start+min(max(m, 1), ln)-1, "NC-E-OPERATOR-PROTOCOL", "bad_verdict")
		}
		for r := start; r < start+m; r++ {
			if s.incoming[r] != Pass {
				// A record the operator had to skip keeps its incoming verdict (NC-LIB-ABI-055).
				if s.verdicts[r] != s.incoming[r] {
					return at(r, "NC-E-OPERATOR-PROTOCOL", "bad_verdict")
				}
				continue
			}
			if v := violationOf(&so.ctx, s.verdicts[r]); v != "" {
				return at(r, "NC-E-OPERATOR-PROTOCOL", v)
			}
		}
		if s.verify {
			slotAfter := st.readMasked(domain, so.checkSlot|so.info.OwnedSlotBytes)
			recAfter := &s.recs[start]
			if slotDiffers(&slotBefore, &slotAfter, so.checkSlot) || recDiffers(&recBefore, recAfter, so.info.OwnedScratchBytes) {
				return at(start, "NC-E-OPERATOR-PROTOCOL", "ownership")
			}
			if s.verdicts[start] == Reject && (slotBefore != slotAfter || recBefore != *recAfter) {
				return at(start, "NC-E-OPERATOR-PROTOCOL", "write_before_reject")
			}
		}
		start += m
	}
	return nil, n
}

// flush writes the buffered egress and DLQ records. After a fault the terminal stage still
// drains the records handed to it (runtime-design §3) but writes nothing further (NC-LIB-ABI-062).
func (t *terminal) flush(p *pipeline) error {
	if p.halted.Load() {
		t.outBuf, t.dlqBuf = t.outBuf[:0], t.dlqBuf[:0]
		return nil
	}
	if err := t.sink.Push(t.outBuf); err != nil {
		return &stageFault{err: asError(err)}
	}
	t.outBuf = t.outBuf[:0]
	if err := t.dlq.Push(t.dlqBuf); err != nil {
		return &stageFault{err: asError(err)}
	}
	t.dlqBuf = t.dlqBuf[:0]
	return nil
}

// flushSync flushes and syncs both sinks before a commit or a stop; after a fault the stage
// stops there instead, with no sync and no commit.
func (t *terminal) flushSync(p *pipeline) (uint64, uint64, error) {
	if p.halted.Load() {
		return 0, 0, errAborted
	}
	if err := t.flush(p); err != nil {
		return 0, 0, err
	}
	e, err := t.sink.Sync()
	if err != nil {
		return 0, 0, &stageFault{err: asError(err)}
	}
	d, err := t.dlq.Sync()
	if err != nil {
		return 0, 0, &stageFault{err: asError(err)}
	}
	return e, d, nil
}

func (t *terminal) finish(r StopReason) (bool, error) {
	t.stopped, t.stop = true, r
	return true, nil
}

// handle writes egress and DLQ in ingress order, counts, and commits at a barrier.
// @spec NC-LIB-RT-011, NC-LIB-RT-012, NC-LIB-RT-022, NC-LIB-RT-024, NC-LIB-STATE-022, NC-LIB-STATE-024
func (t *terminal) handle(s *stage) (bool, error) {
	p := s.p
	for i := range s.batch {
		m := &s.batch[i]
		switch m.kind {
		case kindRec:
			t.c.in++
			switch m.fate {
			case fateDoneEmit:
				t.outBuf = append(t.outBuf, m.rec)
				ToEgressForm(&t.outBuf[len(t.outBuf)-1])
				t.c.out++
			case fateDead:
				t.dlqBuf = append(t.dlqBuf, m.rec)
				t.c.dlq++
			case fateDoneDrop:
				t.c.dropped++
			case fateTick:
				t.c.control++
			case fateEndOfStream:
				t.c.control++
				if _, _, err := t.flushSync(p); err != nil {
					return true, err
				}
				return t.finish(StopEndOfStream)
			default:
				return true, &stageFault{err: newErr("NC-E-INVARIANT", "a LIVE record reached the end of the chain")}
			}
		case kindBarrier:
			t.c.in++
			t.c.control++
			eg, dl, err := t.flushSync(p)
			if err != nil {
				return true, err
			}
			// The barrier's passage through the rings orders every stage's marks before this merge;
			// the acknowledgement below orders the clear before any later mark (runtime-design §6.2).
			t.store.mergeBarrier(p.bitmaps)
			epoch := m.rec.SequenceID
			c := CommitHeader{EpochID: epoch, IngressRecordOffset: m.index + 1, EgressRecordOffset: eg, DLQRecordOffset: dl,
				BarrierTimestampNs: m.rec.TimestampNs}
			if err := t.store.commit(p.state, c); err != nil {
				return true, &stageFault{err: asError(err)}
			}
			t.c.epochs++
			t.c.lastCommitted = epoch
			// The first committed epoch >= --stop-at-epoch ends the run (runtime-design §4).
			if t.stopAt != 0 && epoch >= t.stopAt {
				// Capacity 1 and one barrier in flight at a time: the send never blocks.
				if t.ack != nil {
					t.ack <- ackMsg{stop: true}
				}
				return t.finish(StopAtEpoch)
			}
			if t.ack != nil {
				t.ack <- ackMsg{epoch: epoch}
			}
			s.committed(epoch)
			return false, nil
		case kindEndOfInput:
			if _, _, err := t.flushSync(p); err != nil {
				return true, err
			}
			return t.finish(StopEndOfInput)
		case kindTruncated:
			if _, _, err := t.flushSync(p); err != nil {
				return true, err
			}
			return true, &stageFault{err: p.truncErr}
		}
	}
	if err := t.flush(p); err != nil {
		return true, err
	}
	return false, nil
}
