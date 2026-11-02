package nc

// A Go port of libraries/conformance/datagen (conformance-design §4–5), used only by tests so
// that the golden fixtures can be checked in-process without the Rust toolchain.

import "encoding/binary"

const (
	dgT0          uint64 = 1_700_000_000_000_000_000
	dgStep        uint64 = 500_000
	dgGoldenSeed  uint64 = 0x4E41_4E4F_4352_4B01
)

type splitMix64 struct{ state uint64 }

func (s *splitMix64) next() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func splitMix64Once(x uint64) uint64 { s := splitMix64{x}; return s.next() }

type dgConfig struct {
	seed, recordCount, slotCount, barrierEvery, poisonEvery uint64
	zipf, crc                                               bool
}

func dgSeal(r *WireRecord, crc bool) {
	if crc {
		r.RecordFlags = RecFlagCRCPresent
		r.RecordCRC32 = RecordCRC32(r)
	}
}

func dgControl(status uint8, seq, ts uint64, crc bool) WireRecord {
	r := WireRecord{SequenceID: seq, TimestampNs: ts, StatusFlag: status}
	dgSeal(&r, crc)
	return r
}

func dgGenerate(c dgConfig) []WireRecord {
	var cum []uint64
	var perm []uint32
	if c.zipf {
		var acc uint64
		cum = make([]uint64, c.slotCount)
		for j := uint64(0); j < c.slotCount; j++ {
			acc += (1 << 40) / (j + 1)
			cum[j] = acc
		}
		perm = make([]uint32, c.slotCount)
		for i := range perm {
			perm[i] = uint32(i)
		}
		rng := splitMix64{c.seed ^ 0x5A5A_5A5A_5A5A_5A5A}
		for i := int(c.slotCount) - 1; i >= 1; i-- {
			j := int(rng.next() % uint64(i+1))
			perm[i], perm[j] = perm[j], perm[i]
		}
	}
	domain := func(w1 uint64) uint32 {
		if !c.zipf {
			return uint32(w1 % c.slotCount)
		}
		x := w1 % cum[len(cum)-1]
		lo, hi := 0, len(cum)
		for lo < hi {
			m := (lo + hi) / 2
			if cum[m] <= x {
				lo = m + 1
			} else {
				hi = m
			}
		}
		return perm[lo]
	}
	out := make([]WireRecord, 0, c.recordCount+2)
	rng := splitMix64{c.seed}
	var epoch uint64
	lastCP := false
	for i := uint64(0); i < c.recordCount; i++ {
		if (i+1)%c.barrierEvery == 0 {
			epoch++
			out = append(out, dgControl(StatusCheckpoint, epoch, dgT0+i*dgStep, c.crc))
			lastCP = true
			continue
		}
		lastCP = false
		w0, w1, w2, w3 := rng.next(), rng.next(), rng.next(), rng.next()
		var r WireRecord
		r.SequenceID = i + 1
		r.TimestampNs = dgT0 + i*dgStep + w0%250_000
		if i%997 == 500 {
			r.TimestampNs -= 120_000_000_000
		}
		r.DomainID = domain(w1)
		r.CategoryCode = uint16(5411 + (w2>>48)%16)
		r.StatusFlag = StatusNormal
		if c.poisonEvery > 0 && (i+1)%c.poisonEvery == 0 {
			r.StatusFlag = StatusPoison
		}
		r.LayoutID = LayoutFraudAuth
		switch {
		case (w2>>32)%1000 == 0:
			r.PrimaryValue = 500_001 + int64(w2%2_000_000)
		case (w2>>32)%200 == 1:
			r.PrimaryValue = -int64(w2%20_000 + 100)
		default:
			r.PrimaryValue = int64(w2%20_000 + 100)
		}
		if w3%500 == 0 {
			r.SecondaryValue = w3 >> 16
		} else {
			r.SecondaryValue = splitMix64Once(c.seed^uint64(r.DomainID)) & 0xFFFF_FFFF
		}
		binary.LittleEndian.PutUint64(r.Payload[0:], w0>>32)
		binary.LittleEndian.PutUint32(r.Payload[8:], uint32(w1>>40))
		binary.LittleEndian.PutUint16(r.Payload[12:], 840)
		r.Payload[14] = 5
		r.Payload[15] = 1
		dgSeal(&r, c.crc)
		out = append(out, r)
	}
	if !lastCP {
		out = append(out, dgControl(StatusCheckpoint, epoch+1, dgT0+c.recordCount*dgStep, c.crc))
	}
	return append(out, dgControl(StatusEndOfStream, 0, 0, c.crc))
}

func dgGolden(zipf bool, barrierEvery uint64) dgConfig {
	return dgConfig{seed: dgGoldenSeed, recordCount: 10_000, slotCount: 3000, barrierEvery: barrierEvery, poisonEvery: 997, zipf: zipf, crc: true}
}

func fixtureG1() []WireRecord { return dgGenerate(dgGolden(false, 2500)) }
func fixtureG2() []WireRecord { return dgGenerate(dgGolden(true, 2500)) }
func fixtureK1() []WireRecord { return dgGenerate(dgGolden(false, 1000)) }

func fixtureG3() []WireRecord {
	g := fixtureG1()
	m := func(i int, f func(r *WireRecord)) { f(&g[i]); g[i].RecordCRC32 = RecordCRC32(&g[i]) }
	c := func(i int, status uint8, seq uint64, f func(r *WireRecord)) {
		r := dgControl(status, seq, g[i].TimestampNs, false)
		r.RecordFlags = RecFlagCRCPresent
		f(&r)
		r.RecordCRC32 = RecordCRC32(&r)
		g[i] = r
	}
	m(100, func(r *WireRecord) { r.StatusFlag = StatusInvalid })
	m(200, func(r *WireRecord) { r.StatusFlag = 0x7F })
	m(300, func(r *WireRecord) { r.StatusFlag = StatusAlert })
	g[400].RecordCRC32 ^= 0xFFFF_FFFF
	g[501].StatusFlag = StatusPoison
	g[501].DLQOpIndex = 9
	g[501].DomainID = 99_999
	g[501].RecordCRC32 ^= 0xFFFF_FFFF
	m(2600, func(r *WireRecord) { r.RecordFlags = 0x03 })
	m(2700, func(r *WireRecord) { r.DLQOpIndex = 1 })
	m(2800, func(r *WireRecord) { r.DLQReason = 1 })
	m(2900, func(r *WireRecord) { r.OpScratch[0] = 1 })
	m(3000, func(r *WireRecord) { r.StatusFlag = StatusPoison; r.OpScratch[0] = 1; r.DomainID = 99_999 })
	m(5100, func(r *WireRecord) { r.LayoutID = 99 })
	m(5200, func(r *WireRecord) { r.LayoutID = LayoutLOBOrder })
	m(5300, func(r *WireRecord) { r.DomainID = 3000 })
	m(5400, func(r *WireRecord) { r.DomainID = 99_999 })
	c(5500, StatusCheckpoint, 2, func(*WireRecord) {})
	c(7600, StatusCheckpoint, 99, func(r *WireRecord) { r.DomainID = 1 })
	c(7700, StatusTick, 1, func(r *WireRecord) { r.Payload[0] = 1 })
	m(7800, func(r *WireRecord) { r.TimestampNs = 0 })
	m(7900, func(r *WireRecord) { r.OpScratch[3] = 7; r.DomainID = 99_999; r.TimestampNs = 0 })
	return g
}
