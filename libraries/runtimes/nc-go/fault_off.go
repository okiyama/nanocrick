//go:build !faultinject

package nc

// fault is empty without the faultinject build tag: NC_FAULT_POINT and NC_FAULT_EPOCH are ignored.
func fault(string, uint64) {}

// faultCLIPanic is empty without the faultinject build tag.
func faultCLIPanic() {}
