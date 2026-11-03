package nc

import (
	"sync/atomic"
	"unsafe"
)

// StateTable is live state: align4096(slot_count * 64) zeroed bytes of 64-byte-aligned process
// memory, never a mapping of a savepoint file. Stage goroutines write disjoint fields of a slot
// through Account; whole-table reads happen only while no stage writes the bytes read.
type StateTable struct {
	buf       []byte
	slotCount uint64
	allDirty  atomic.Bool
}

// @spec NC-LIB-STATE-001
func NewStateTable(slotCount uint64) *StateTable {
	n := int(pageCount(slotCount) * SavepointHeaderPage)
	raw := make([]byte, n+64)
	off := int((64 - uintptr(unsafe.Pointer(&raw[0]))%64) % 64)
	return &StateTable{buf: raw[off : off+n : off+n], slotCount: slotCount}
}

// SlotCount is the number of logical slots.
func (t *StateTable) SlotCount() uint64 { return t.slotCount }

// Bytes is the whole table, including the zero tail up to the 4 KiB boundary.
func (t *StateTable) Bytes() []byte { return t.buf }

// Account is slot domainID as profile 1 fields, aliasing live state.
func (t *StateTable) Account(domainID uint32) *AccountState {
	return (*AccountState)(unsafe.Pointer(t.slotBytes(domainID)))
}

func (t *StateTable) slotBytes(domainID uint32) *[64]byte {
	if uint64(domainID) >= t.slotCount {
		panic("slot out of range")
	}
	return (*[64]byte)(unsafe.Pointer(&t.buf[int(domainID)*64]))
}

// readMasked copies the bytes of slot d selected by mask (bit i = byte i); other bytes read as
// zero and are never touched, so bytes another stage may write concurrently are not read.
func (t *StateTable) readMasked(d uint32, mask uint64) (out [64]byte) {
	s := t.slotBytes(d)
	for i := 0; i < 64; i++ {
		if mask>>i&1 == 1 {
			out[i] = s[i]
		}
	}
	return
}

// load copies a slot_count*64-byte region into the table and zeroes the tail.
// @spec NC-LIB-STATE-049
func (t *StateTable) load(slots []byte) {
	n := copy(t.buf, slots)
	clear(t.buf[n:])
}

func (t *StateTable) zero() { clear(t.buf) }

// MarkAllDirty requests that the next commit rewrite every slot page (state-design §3).
// @spec NC-LIB-STATE-006
func (t *StateTable) MarkAllDirty() { t.allDirty.Store(true) }

func (t *StateTable) takeAllDirty() bool { return t.allDirty.Swap(false) }

// pageCount is ceil(slot_count / 64).
// @spec NC-LIB-STATE-002
func pageCount(slotCount uint64) uint64 { return (slotCount + 63) / 64 }

// dirtyBitmap is one bit per 4 KiB (64-slot) page; bits >= pageCount are always zero.
type dirtyBitmap struct {
	words     []uint64
	pageCount uint64
}

// @spec NC-LIB-STATE-002
func newDirtyBitmap(slotCount uint64) *dirtyBitmap {
	pc := pageCount(slotCount)
	return &dirtyBitmap{words: make([]uint64, (pc+63)/64), pageCount: pc}
}

// mark sets the page of domainID.
// @spec NC-LIB-STATE-003
func (b *dirtyBitmap) mark(domainID uint32) {
	p := uint64(domainID >> 6)
	if p < b.pageCount {
		b.words[p>>6] |= 1 << (p & 63)
	}
}

func (b *dirtyBitmap) clear() { clear(b.words) }

func (b *dirtyBitmap) setAll() {
	for i := range b.words {
		lo := uint64(i) * 64
		n := b.pageCount - lo
		if n >= 64 {
			b.words[i] = ^uint64(0)
		} else {
			b.words[i] = 1<<n - 1
		}
	}
}

func (b *dirtyBitmap) isFull() bool {
	for i, w := range b.words {
		lo := uint64(i) * 64
		n := b.pageCount - lo
		want := ^uint64(0)
		if n < 64 {
			want = 1<<n - 1
		}
		if w != want {
			return false
		}
	}
	return true
}

func (b *dirtyBitmap) orFrom(o *dirtyBitmap) {
	for i := range b.words {
		b.words[i] |= o.words[i]
	}
}

// pages lists the set page indices in ascending order.
func (b *dirtyBitmap) pages() []uint64 {
	var out []uint64
	for i, w := range b.words {
		for w != 0 {
			bit := uint64(0)
			for w>>bit&1 == 0 {
				bit++
			}
			out = append(out, uint64(i)*64+bit)
			w &^= 1 << bit
		}
	}
	return out
}
