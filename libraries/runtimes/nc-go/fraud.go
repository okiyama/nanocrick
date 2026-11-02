package nc

// The NC-LIB-CONF reference fraud chain (conformance-design §3), natively in Go. Arithmetic is
// Go's two's-complement wrapping arithmetic on int64 and uint64.

const (
	spendLimit    int64  = 500_000        // strictly greater flags
	velocityLimit uint64 = 25             // strictly greater flags
	geoWindowNs   uint64 = 60_000_000_000 // strictly less flags
)

func fraudInfo(name string, slot uint64, scratch uint32, commutative bool) OpInfo {
	return OpInfo{Name: name, ABIVersion: ABIVersion, Layout: LayoutFraudAuth, Profile: ProfileAccount, OwnedSlotBytes: slot,
		OwnedScratchBytes: scratch, Associative: commutative, Commutative: commutative, StickyOnly: true}
}

type fraudSpend struct{}

func (fraudSpend) Info() OpInfo { return fraudInfo("fraud.spend", 0x0000_0001_0000_00FF, 0x1, true) }

// @spec NC-LIB-CONF-003, NC-LIB-CONF-004, NC-LIB-RT-030
func (fraudSpend) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
		if ctx.OpIndex > 0 && v[i] != Pass {
			continue
		}
		r := &recs[i]
		if r.TimestampNs == 0 {
			v[i] = Reject
			return i + 1
		}
		a := st.Account(r.DomainID)
		a.TotalSpendCents += r.PrimaryValue
		if r.PrimaryValue > spendLimit {
			a.RiskFlags[0] = 1
		}
		r.OpScratch[0] = a.RiskFlags[0]
		v[i] = Pass
	}
	return len(recs)
}

type fraudVelocity struct{}

func (fraudVelocity) Info() OpInfo {
	return fraudInfo("fraud.velocity", 0x0000_0002_0000_FF00, 0x2, true)
}

// @spec NC-LIB-CONF-005, NC-LIB-RT-030
func (fraudVelocity) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
		if ctx.OpIndex > 0 && v[i] != Pass {
			continue
		}
		r := &recs[i]
		a := st.Account(r.DomainID)
		a.TxCount++
		if a.TxCount > velocityLimit {
			a.RiskFlags[1] = 1
		}
		r.OpScratch[1] = a.RiskFlags[1]
		v[i] = Pass
	}
	return len(recs)
}

type fraudGeo struct{}

func (fraudGeo) Info() OpInfo { return fraudInfo("fraud.geo", 0x0000_0004_FFFF_0000, 0x0, false) }

// @spec NC-LIB-CONF-006, NC-LIB-CONF-007, NC-LIB-CONF-008
func (fraudGeo) ApplyBatch(ctx *OpCtx, recs []WireRecord, st *StateTable, v []Verdict) int {
	for i := range recs {
		if ctx.OpIndex > 0 && v[i] != Pass {
			continue
		}
		r := &recs[i]
		a := st.Account(r.DomainID)
		last := a.LastTimestampNs
		seen := last != 0
		late := seen && r.TimestampNs < last
		if seen && !late && r.SecondaryValue != a.LastGeoHash && r.TimestampNs-last < geoWindowNs {
			a.RiskFlags[2] = 1
		}
		if !late {
			a.LastTimestampNs = r.TimestampNs
			a.LastGeoHash = r.SecondaryValue
		}
		if r.OpScratch[0]|r.OpScratch[1]|a.RiskFlags[2] != 0 {
			v[i] = Emit
			if ctx.OpIndex+1 != ctx.OpCount {
				return i + 1 // EMIT before the last operator is a protocol failure: stop here
			}
		} else {
			v[i] = Pass
		}
	}
	return len(recs)
}

// FraudSpend is fraud.spend (operator 0).
// @spec NC-LIB-CONF-002
func FraudSpend() Operator { return fraudSpend{} }

// FraudVelocity is fraud.velocity (operator 1).
// @spec NC-LIB-CONF-002
func FraudVelocity() Operator { return fraudVelocity{} }

// FraudGeo is fraud.geo (operator 2).
// @spec NC-LIB-CONF-002
func FraudGeo() Operator { return fraudGeo{} }

// FraudByName looks up a reference operator by its --operators name.
func FraudByName(name string) (Operator, bool) {
	switch name {
	case "fraud.spend":
		return FraudSpend(), true
	case "fraud.velocity":
		return FraudVelocity(), true
	case "fraud.geo":
		return FraudGeo(), true
	}
	return nil, false
}
