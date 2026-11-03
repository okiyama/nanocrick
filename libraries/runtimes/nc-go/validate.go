package nc

// ValidationCtx holds the pipeline facts host validation depends on.
type ValidationCtx struct {
	LayoutID  uint8
	SlotCount uint64
	// LastCommittedEpoch: a CHECKPOINT with sequence_id <= it is a regression.
	LastCommittedEpoch uint64
}

func isControl(status uint8) bool {
	return status == StatusTick || status == StatusEndOfStream || status == StatusCheckpoint
}

func crcOK(r *WireRecord) bool {
	return r.RecordFlags&RecFlagCRCPresent == 0 || RecordCRC32(r) == r.RecordCRC32
}

func controlFieldsZero(r *WireRecord) bool {
	if r.LayoutID != 0 || r.DomainID != 0 || r.CategoryCode != 0 || r.PrimaryValue != 0 || r.SecondaryValue != 0 {
		return false
	}
	for _, b := range r.Payload {
		if b != 0 {
			return false
		}
	}
	return true
}

// Validate returns 0 when the record passes host validation, else the DLQ reason of the first
// failing check in the normative order (abi-design §5).
// @spec NC-LIB-ABI-020, NC-LIB-ABI-021, NC-LIB-ABI-022, NC-LIB-ABI-023, NC-LIB-ABI-024, NC-LIB-ABI-025, NC-LIB-ABI-026, NC-LIB-ABI-027, NC-LIB-ABI-028, NC-LIB-ABI-029, NC-LIB-ABI-030
func Validate(r *WireRecord, ctx *ValidationCtx) uint16 {
	if !crcOK(r) {
		return DLQCRCMismatch
	}
	switch r.StatusFlag {
	case StatusNormal, StatusTick, StatusEndOfStream, StatusCheckpoint:
	case StatusAlert:
		return DLQUnexpectedStatus
	case StatusPoison:
		return DLQPoisonMarked
	default:
		return DLQUnknownStatus
	}
	if r.RecordFlags&^RecFlagCRCPresent != 0 || r.DLQOpIndex != 0 || r.DLQReason != 0 || r.OpScratch != [16]byte{} {
		return DLQReservedNonzero
	}
	if isControl(r.StatusFlag) {
		if !controlFieldsZero(r) {
			return DLQMalformedControl
		}
		if r.StatusFlag == StatusCheckpoint && r.SequenceID <= ctx.LastCommittedEpoch {
			return DLQBarrierRegression
		}
		return 0
	}
	if r.LayoutID < LayoutFraudAuth || r.LayoutID > LayoutClearingSettle {
		return DLQUnknownLayout
	}
	if r.LayoutID != ctx.LayoutID {
		return DLQLayoutMismatch
	}
	if uint64(r.DomainID) >= ctx.SlotCount {
		return DLQDomainOutOfRange
	}
	return 0
}

// ToDLQForm turns r, the original ingress record, into its DLQ form in place: byte-exact except
// bytes 45..47 (dlq_op_index, dlq_reason); the CRC is kept.
// @spec NC-LIB-ABI-031
func ToDLQForm(r *WireRecord, opIndex uint8, reason uint16) {
	r.DLQOpIndex = opIndex
	r.DLQReason = reason
}

// ToEgressForm turns a record after the chain into its egress form in place: ALERT status, zero
// op_scratch, CRC recomputed when present. In place, because the CRC routine's argument escapes:
// a form built in a local would be allocated on the heap for every egress record.
// @spec NC-LIB-ABI-040
func ToEgressForm(r *WireRecord) {
	r.StatusFlag = StatusAlert
	r.OpScratch = [16]byte{}
	if r.RecordFlags&RecFlagCRCPresent != 0 {
		r.RecordCRC32 = RecordCRC32(r)
	}
}
