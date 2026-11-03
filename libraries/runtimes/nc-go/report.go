package nc

// StopReason is why a run stopped.
type StopReason uint8

const (
	StopEndOfInput StopReason = iota
	StopEndOfStream
	StopAtEpoch
	StopError
)

// String is the JSON stop name (runtime-design §7).
func (s StopReason) String() string {
	switch s {
	case StopEndOfInput:
		return "end_of_input"
	case StopEndOfStream:
		return "end_of_stream"
	case StopAtEpoch:
		return "stop_at_epoch"
	}
	return "error"
}

// RunReport holds this run's counters (runtime-design §7).
type RunReport struct {
	RecordsIn       uint64
	RecordsOut      uint64
	RecordsDLQ      uint64
	RecordsDropped  uint64
	RecordsControl  uint64
	EpochsCommitted uint64
	// LastEpoch is the highest epoch committed in this run, or the restored epoch when none was.
	LastEpoch uint64
	Stop      StopReason
}
