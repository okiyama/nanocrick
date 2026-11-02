// Package nc is the nanocrick Go host runtime: the Go binding of the ABI copybooks
// (libraries/abi/copybooks/NC*.cpy), live state, A/B Merkle savepoints, the stage pipeline,
// the reference fraud operators and the CLI contract shared by every runtime.
package nc

import (
	"hash/crc32"
	"unsafe"
)

const (
	ABIVersion             uint32 = 1
	SavepointLayoutVersion uint16 = 1
	WireRecordSize                = 128
	StateSlotSize                 = 64
	SavepointHeaderSize           = 128
	SavepointHeaderPage           = 4096
	SavepointChunkSize            = 65536
	SavepointHashSize             = 32
	MerkleLeafPrefix       byte   = 0x00
	MerkleNodePrefix       byte   = 0x01
	RecFlagCRCPresent      uint8  = 0x01
	SavepointMagic                = "NCRKSVPT"
	RingMagic                     = "NCRKRING"
)

// NCDLQOpHost is the dlq_op_index of records dead-lettered by host validation.
// @spec NC-LIB-ABI-061
const NCDLQOpHost uint8 = 0xFF

// Status codes (wire byte 22).
const (
	StatusInvalid     uint8 = 0x00
	StatusNormal      uint8 = 0x01
	StatusAlert       uint8 = 0x02
	StatusPoison      uint8 = 0xEE
	StatusTick        uint8 = 0xFC
	StatusEndOfStream uint8 = 0xFE
	StatusCheckpoint  uint8 = 0xFF
)

// Layout ids (wire byte 23).
const (
	LayoutControl        uint8 = 0
	LayoutFraudAuth      uint8 = 1
	LayoutLOBOrder       uint8 = 2
	LayoutECSCommand     uint8 = 3
	LayoutClearingAuth   uint8 = 4
	LayoutClearingSettle uint8 = 5
)

// State profiles (savepoint header profile_id).
const (
	ProfileNone            uint16 = 0
	ProfileAccount         uint16 = 1
	ProfileEntity          uint16 = 2
	ProfileAccountWindowed uint16 = 3
	ProfileTubulinDimer    uint16 = 4
)

// Dead-letter reason codes (wire bytes 46..47).
const (
	DLQNone              uint16 = 0
	DLQPoisonMarked      uint16 = 1
	DLQUnknownStatus     uint16 = 2
	DLQUnexpectedStatus  uint16 = 3
	DLQCRCMismatch       uint16 = 4
	DLQReservedNonzero   uint16 = 5
	DLQUnknownLayout     uint16 = 6
	DLQLayoutMismatch    uint16 = 7
	DLQDomainOutOfRange  uint16 = 8
	DLQBarrierRegression uint16 = 9
	DLQMalformedControl  uint16 = 10
	DLQOperatorReject    uint16 = 11
	DLQOperatorTrap      uint16 = 12
	DLQOperatorProtocol  uint16 = 13
	// DLQKeydirFull is the reason of the [D] key directory (state-design §2.1): no free entry.
	DLQKeydirFull uint16 = 14
)

// Algebra flags (nc_op_info_t.algebra_flags).
const (
	AlgAssociative uint32 = 0x01
	AlgCommutative uint32 = 0x02
	AlgStickyOnly  uint32 = 0x04
)

// WireRecord is NCWIRE.cpy NC-WIRE-RECORD: 128 bytes; arrays of records have stride 128.
type WireRecord struct {
	SequenceID     uint64
	TimestampNs    uint64
	DomainID       uint32
	CategoryCode   uint16
	StatusFlag     uint8
	LayoutID       uint8
	PrimaryValue   int64
	SecondaryValue uint64
	RecordCRC32    uint32
	RecordFlags    uint8
	DLQOpIndex     uint8
	DLQReason      uint16
	OpScratch      [16]byte
	Payload        [64]byte
}

// Bytes is the record's 128 bytes, aliasing the record.
func (r *WireRecord) Bytes() *[WireRecordSize]byte { return (*[WireRecordSize]byte)(unsafe.Pointer(r)) }

// FraudAuthPayload is NCWIRE.cpy WR-PAYLOAD-FRAUD (64 bytes).
type FraudAuthPayload struct {
	MerchantID      uint64
	TerminalID      uint32
	CurrencyNumeric uint16
	EntryMode       uint8
	CardPresent     uint8
	_               [48]byte
}

// LobOrderPayload is NCWIRE.cpy WR-PAYLOAD-LOB (64 bytes, draft).
type LobOrderPayload struct {
	OrderID        uint64
	OrigOrderID    uint64
	TraderID       uint32
	Side           uint8
	TimeInForce    uint8
	OrderType      uint8
	_              uint8
	ExecQty        uint64
	ExecPriceTicks int64
	_              [24]byte
}

// EcsCommandPayload is NCWIRE.cpy WR-PAYLOAD-ECS (64 bytes).
type EcsCommandPayload struct {
	TargetTick   uint64
	PlayerID     uint32
	TargetEntity uint32
	Amount       int32
	EntityType   uint16
	AnimState    uint16
	PosZUm       int32
	VelZMmS      int32
	_            [32]byte
}

// ClearingPayload is NCWIRE.cpy WR-PAYLOAD-CLEARING (64 bytes, draft).
type ClearingPayload struct {
	AuthSequenceID  uint64
	WindowID        uint32
	CurrencyNumeric uint16
	_               [50]byte
}

// StateSlot is NCSTATE.cpy NC-STATE-SLOT (64 bytes); the profile structs below redefine it.
type StateSlot struct{ Bytes [64]byte }

// AccountState is NCSTATE.cpy SS-ACCOUNT (profile 1).
type AccountState struct {
	TotalSpendCents int64
	TxCount         uint64
	LastTimestampNs uint64
	LastGeoHash     uint64
	RiskFlags       [3]byte
	_               [5]byte
	_               [24]byte
}

// EntityState is NCSTATE.cpy SS-ENTITY (profile 2).
type EntityState struct {
	PosXUm          int32
	PosYUm          int32
	VelXMmS         int32
	VelYMmS         int32
	RotationMrad    int32
	Health          int32
	EntityType      uint16
	AnimState       uint16
	StateFlags      uint32
	OwnerPlayerID   uint32
	LastAbilityTick uint32
	PosZUm          int32
	VelZMmS         int32
	_               [16]byte
}

// AccountWindowedState is NCSTATE.cpy SS-ACCOUNT-WINDOWED (profile 3). WindowHead is a
// little-endian u16 at the odd offset 35, stored as two bytes.
type AccountWindowedState struct {
	TotalSpendCents int64
	TxCount         uint64
	LastTimestampNs uint64
	LastGeoHash     uint64
	RiskFlags       [3]byte
	WindowHead      [2]byte
	_               [3]byte
	WindowBuckets   [12]uint16
}

// TubulinDimerState is NCSTATE.cpy SS-TUBULIN-DIMER (profile 4).
type TubulinDimerState struct {
	DisorderSeed uint64
	FrameIndex   uint32
	SitePresent  [8]byte
	DimerFlags   uint8
	_            [43]byte
}

// SavepointHeader is NCSVPT.cpy NC-SAVEPOINT-HEADER (128 bytes at file offset 0).
type SavepointHeader struct {
	Magic               [8]byte
	LayoutVersion       uint16
	HeaderSize          uint16
	SlotSize            uint16
	ProfileID           uint16
	ChunkSize           uint32
	ChunkCount          uint32
	SlotCount           uint64
	EpochID             uint64
	IngressRecordOffset uint64
	EgressRecordOffset  uint64
	DLQRecordOffset     uint64
	StateRoot           [32]byte
	BarrierTimestampNs  uint64
	Reserved            [20]byte
	HeaderCRC32         uint32
}

// Bytes is the header's 128 bytes, aliasing the header.
func (h *SavepointHeader) Bytes() *[SavepointHeaderSize]byte {
	return (*[SavepointHeaderSize]byte)(unsafe.Pointer(h))
}

// MerkleLeaf is NCSVPT.cpy NC-SAVEPOINT-MERKLE-LEAF (32 bytes).
type MerkleLeaf struct{ ChunkHash [32]byte }

// AudioEvent is NCAUDIO.cpy NC-AUDIO-EVENT (32 bytes).
type AudioEvent struct {
	TickID           uint64
	PosXMm           int32
	PosYMm           int32
	SoundPatchID     uint16
	PitchOffsetCents int16
	GainMilliDb      int16
	Flags            uint16
	SourceEntityID   uint32
	PosZMm           int32
}

// RingHeader is NCRING.cpy NC-RING-HEADER (384 bytes; cross-process rings only).
type RingHeader struct {
	Magic          [8]byte
	LayoutVersion  uint16
	RecordSize     uint16
	_              uint32
	Capacity       uint64
	_              [104]byte
	ProducerCursor uint64
	_              [120]byte
	ConsumerCursor uint64
	_              [120]byte
}

// KeydirEntry is NCKEYDIR.cpy NC-KEYDIR-ENTRY (16 bytes, draft).
type KeydirEntry struct {
	ExternalKey uint64
	SlotIndex   uint32
	State       uint32
}

// OpInfoRaw is NCOPABI.cpy NC-OP-INFO (64 bytes).
type OpInfoRaw struct {
	ABIVersion        uint32
	LayoutID          uint8
	_                 uint8
	ProfileID         uint16
	OwnedSlotBytes    uint64
	AlgebraFlags      uint32
	OwnedScratchBytes uint32
	Name              [32]byte
	_                 [8]byte
}

// OpCtx is NCOPABI.cpy NC-OP-CTX (24 bytes).
type OpCtx struct {
	EpochID    uint64
	OpIndex    uint32
	OpCount    uint32
	ABIVersion uint32
	Reserved   uint32
}

var crcZero4 [4]byte

// CRC32 is CRC-32/ISO-HDLC (zlib crc32).
// @spec NC-LIB-ABI-012, NC-LIB-ABI-013
func CRC32(b []byte) uint32 { return crc32.ChecksumIEEE(b) }

// RecordCRC32 is CRC-32/ISO-HDLC over all 128 record bytes with bytes 40..43 taken as zero.
// @spec NC-LIB-ABI-012, NC-LIB-ABI-013
func RecordCRC32(r *WireRecord) uint32 {
	b := r.Bytes()
	c := crc32.Update(0, crc32.IEEETable, b[:40])
	c = crc32.Update(c, crc32.IEEETable, crcZero4[:])
	return crc32.Update(c, crc32.IEEETable, b[44:])
}

// LayoutRow is one fields.txt row as the layout check dumps it.
type LayoutRow struct {
	Record, Field string
	Offset, Size  uintptr
}
