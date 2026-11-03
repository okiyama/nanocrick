package nc

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"syscall"
)

const (
	page          uint64 = 4096
	chunkSize     uint64 = 65536
	leavesPerPage uint64 = page / 32
)

func align4096(n uint64) uint64 { return (n + page - 1) / page * page }

// ChunkCount is ceil(slot_count * 64 / 65536).
// @spec NC-LIB-STATE-010
func ChunkCount(slotCount uint64) uint64 { return (slotCount*64 + chunkSize - 1) / chunkSize }

// FileSize is the byte length of a savepoint file for slot_count slots.
// @spec NC-LIB-STATE-010
func FileSize(slotCount uint64) uint64 {
	return page + align4096(slotCount*64) + align4096(ChunkCount(slotCount)*32)
}

func trailerOffset(slotCount uint64) uint64 { return page + align4096(slotCount*64) }

func trailerPageCount(slotCount uint64) uint64 { return align4096(ChunkCount(slotCount)*32) / page }

// slotRegionLen is the byte length of the padded live table and of the savepoint slot region.
func slotRegionLen(slotCount uint64) uint64 { return pageCount(slotCount) * page }

// merkleLeaf is SHA-256(0x00 || chunk).
// @spec NC-LIB-STATE-012
func merkleLeaf(chunk []byte) (out [32]byte) {
	h := sha256.New()
	h.Write([]byte{MerkleLeafPrefix})
	h.Write(chunk)
	h.Sum(out[:0])
	return
}

// MerkleLeaves are the leaves of the unpadded slot region (slot_count * 64 bytes).
// @spec NC-LIB-STATE-012
func MerkleLeaves(slots []byte) [][32]byte {
	out := make([][32]byte, 0, (uint64(len(slots))+chunkSize-1)/chunkSize)
	for lo := 0; lo < len(slots); lo += int(chunkSize) {
		hi := min(lo+int(chunkSize), len(slots))
		out = append(out, merkleLeaf(slots[lo:hi]))
	}
	return out
}

func rootOf(leaves [][32]byte) (out [32]byte) {
	h := sha256.New()
	h.Write([]byte{MerkleNodePrefix})
	for i := range leaves {
		h.Write(leaves[i][:])
	}
	h.Sum(out[:0])
	return
}

// MerkleRoot is SHA-256(0x01 || leaf[0] || ... || leaf[n-1]) over the unpadded slot region.
// @spec NC-LIB-STATE-013
func MerkleRoot(slots []byte) [32]byte { return rootOf(MerkleLeaves(slots)) }

// HeaderCRC32 is CRC-32/ISO-HDLC over header bytes 0..123.
// @spec NC-LIB-STATE-014
func HeaderCRC32(h *SavepointHeader) uint32 { return CRC32(h.Bytes()[:124]) }

// invalid names the first failing check of savepoint validation (state-design §6 step 3).
type invalid string

func (i invalid) Error() string { return string(i) }

func allZero(b []byte) bool {
	for _, x := range b {
		if x != 0 {
			return false
		}
	}
	return true
}

// ValidateBytes validates a whole savepoint file image in the order of state-design §6 step 3
// and returns its header, or the first failing check.
// @spec NC-LIB-STATE-011, NC-LIB-STATE-031
func ValidateBytes(file []byte) (SavepointHeader, error) {
	var h SavepointHeader
	if uint64(len(file)) < page {
		return h, invalid("TooShort")
	}
	copy(h.Bytes()[:], file[:SavepointHeaderSize])
	switch {
	case string(h.Magic[:]) != SavepointMagic:
		return h, invalid("Magic")
	case h.LayoutVersion != SavepointLayoutVersion:
		return h, invalid("LayoutVersion")
	case h.HeaderSize != SavepointHeaderSize:
		return h, invalid("HeaderSize")
	case h.SlotSize != StateSlotSize:
		return h, invalid("SlotSize")
	case uint64(h.ChunkSize) != chunkSize:
		return h, invalid("ChunkSize")
	case h.SlotCount == 0 || h.SlotCount > 1<<32:
		return h, invalid("SlotCount")
	case uint64(h.ChunkCount) != ChunkCount(h.SlotCount):
		return h, invalid("ChunkCount")
	case !allZero(file[104:124]):
		return h, invalid("HeaderReserved")
	case !allZero(file[SavepointHeaderSize:page]):
		return h, invalid("HeaderPadding")
	case HeaderCRC32(&h) != h.HeaderCRC32:
		return h, invalid("HeaderCrc")
	case uint64(len(file)) != FileSize(h.SlotCount):
		return h, invalid("FileSize")
	}
	slotEnd := page + h.SlotCount*64
	trailer := trailerOffset(h.SlotCount)
	if !allZero(file[slotEnd:trailer]) {
		return h, invalid("SlotTailPadding")
	}
	leavesEnd := trailer + uint64(h.ChunkCount)*32
	if !allZero(file[leavesEnd:]) {
		return h, invalid("TrailerTailPadding")
	}
	leaves := MerkleLeaves(file[page:slotEnd])
	for i := range leaves {
		stored := file[trailer+uint64(i)*32 : trailer+uint64(i)*32+32]
		if string(leaves[i][:]) != string(stored) {
			return h, invalid(fmt.Sprintf("Leaf(%d)", i))
		}
	}
	if rootOf(leaves) != h.StateRoot {
		return h, invalid("Root")
	}
	return h, nil
}

// CommitHeader holds the header fields one commit writes.
type CommitHeader struct {
	EpochID             uint64
	IngressRecordOffset uint64
	EgressRecordOffset  uint64
	DLQRecordOffset     uint64
	BarrierTimestampNs  uint64
}

// headerPage is the 4096-byte header page of a savepoint file.
func headerPage(profileID uint16, slotCount uint64, c CommitHeader, root [32]byte) []byte {
	var h SavepointHeader
	copy(h.Magic[:], SavepointMagic)
	h.LayoutVersion = SavepointLayoutVersion
	h.HeaderSize = SavepointHeaderSize
	h.SlotSize = StateSlotSize
	h.ProfileID = profileID
	h.ChunkSize = uint32(chunkSize)
	h.ChunkCount = uint32(ChunkCount(slotCount))
	h.SlotCount = slotCount
	h.EpochID = c.EpochID
	h.IngressRecordOffset = c.IngressRecordOffset
	h.EgressRecordOffset = c.EgressRecordOffset
	h.DLQRecordOffset = c.DLQRecordOffset
	h.StateRoot = root
	h.BarrierTimestampNs = c.BarrierTimestampNs
	h.HeaderCRC32 = HeaderCRC32(&h)
	p := make([]byte, page)
	copy(p, h.Bytes()[:])
	return p
}

// trailerPage is trailer page tp built from leaves, zero-padded.
func trailerPage(leaves [][32]byte, tp uint64) []byte {
	p := make([]byte, page)
	lo := tp * leavesPerPage
	hi := min(lo+leavesPerPage, uint64(len(leaves)))
	for i := lo; i < hi; i++ {
		copy(p[(i-lo)*32:], leaves[i][:])
	}
	return p
}

// Image is the canonical savepoint file image of st: the exact bytes a creation commit writes
// for the same table, profile and header fields.
// @spec NC-LIB-STATE-048
func Image(st *StateTable, profileID uint16, c CommitHeader) []byte {
	n := st.SlotCount()
	live := st.Bytes()
	leaves := MerkleLeaves(live[:n*64])
	out := make([]byte, 0, FileSize(n))
	out = append(out, headerPage(profileID, n, c, rootOf(leaves))...)
	out = append(out, live[:slotRegionLen(n)]...)
	for tp := uint64(0); tp < trailerPageCount(n); tp++ {
		out = append(out, trailerPage(leaves, tp)...)
	}
	return out
}

// commitTrace, when set (tests), observes the durable-write events of savepoint commits and
// sink syncs in order: ftruncate, write, fdatasync, rename, fsync.
var commitTrace func(op, path string)

func trace(op, path string) {
	if commitTrace != nil {
		commitTrace(op, path)
	}
}

// fdatasyncSys is the system call (replaced by tests).
var fdatasyncSys = syscall.Fdatasync

// fdatasync syncs f's data, retrying while the call is interrupted (EINTR).
func fdatasync(f *os.File, path string) error {
	trace("fdatasync", path)
	fd := int(f.Fd())
	for {
		if err := fdatasyncSys(fd); err != syscall.EINTR {
			return err
		}
	}
}

func syncDir(dir string) error {
	if dir == "" {
		dir = "."
	}
	d, err := os.Open(dir)
	if err != nil {
		return err
	}
	defer d.Close()
	trace("fsync", dir)
	return d.Sync()
}

func writeAt(f *os.File, path string, b []byte, off uint64) error {
	trace("write", path)
	_, err := f.WriteAt(b, int64(off))
	return err
}

func readSavepointFile(path string) ([]byte, error) {
	b, err := os.ReadFile(path)
	if err != nil {
		if errors.Is(err, fs.ErrNotExist) {
			return nil, newErr("NC-E-INPUT-MISSING", "%s: %v", path, err)
		}
		return nil, ioErr(path, err)
	}
	return b, nil
}

func invalidErr(path string, why error) *Error {
	return newErr("NC-E-SAVEPOINT-INVALID", "%s: %v", path, why)
}

// Verify is `savepoint verify FILE`: validation of one file; it never writes.
// @spec NC-LIB-STATE-031, NC-LIB-STATE-045
func Verify(path string) (SavepointHeader, error) {
	b, err := readSavepointFile(path)
	if err != nil {
		return SavepointHeader{}, err
	}
	h, verr := ValidateBytes(b)
	if verr != nil {
		return h, invalidErr(path, verr)
	}
	return h, nil
}

// Inspect is `savepoint inspect FILE`: the header as one JSON object; it never writes.
// @spec NC-LIB-STATE-045
func Inspect(path string) (string, error) {
	b, err := readSavepointFile(path)
	if err != nil {
		return "", err
	}
	if len(b) < SavepointHeaderSize {
		return "", invalidErr(path, invalid("TooShort"))
	}
	var h SavepointHeader
	copy(h.Bytes()[:], b)
	return fmt.Sprintf(`{"magic":"%s","layout_version":%d,"header_size":%d,"slot_size":%d,"profile_id":%d,`+
		`"chunk_size":%d,"chunk_count":%d,"slot_count":%d,"epoch_id":%d,"ingress_record_offset":%d,`+
		`"egress_record_offset":%d,"dlq_record_offset":%d,"state_root":"%s","barrier_timestamp_ns":%d,"header_crc32":%d}`,
		hex.EncodeToString(h.Magic[:]), h.LayoutVersion, h.HeaderSize, h.SlotSize, h.ProfileID, h.ChunkSize, h.ChunkCount,
		h.SlotCount, h.EpochID, h.IngressRecordOffset, h.EgressRecordOffset, h.DLQRecordOffset,
		hex.EncodeToString(h.StateRoot[:]), h.BarrierTimestampNs, h.HeaderCRC32), nil
}

// scanned is one of B.a / B.b at startup.
type scanned struct {
	exists bool
	valid  bool
	header SavepointHeader
	bytes  []byte
}

func scan(base string) ([2]scanned, error) {
	var out [2]scanned
	for i, s := range []string{".a", ".b"} {
		b, err := os.ReadFile(base + s)
		if err != nil {
			if errors.Is(err, fs.ErrNotExist) {
				continue
			}
			return out, ioErr(base+s, err)
		}
		h, verr := ValidateBytes(b)
		out[i] = scanned{exists: true, valid: verr == nil, header: h, bytes: b}
	}
	return out, nil
}

// selectFile picks the valid file with the greatest epoch (state-design §6 steps 4-5);
// -1 when neither file exists.
func selectFile(base string, sc [2]scanned) (int, error) {
	if !sc[0].exists && !sc[1].exists {
		return -1, nil
	}
	switch {
	case !sc[0].valid && !sc[1].valid:
		return -1, newErr("NC-E-SAVEPOINT-INVALID", "%s: no valid savepoint in .a or .b", base)
	case sc[0].valid && !sc[1].valid:
		return 0, nil
	case !sc[0].valid && sc[1].valid:
		return 1, nil
	case sc[0].header.EpochID == sc[1].header.EpochID:
		return -1, newErr("NC-E-INVARIANT", "%s: .a and .b both hold epoch %d", base, sc[0].header.EpochID)
	case sc[0].header.EpochID > sc[1].header.EpochID:
		return 0, nil
	}
	return 1, nil
}

// resolvePath is the lexically normalized absolute path with its parent directory
// canonicalized when it exists; the final component itself is never followed.
func resolvePath(p string) (string, error) {
	if !filepath.IsAbs(p) {
		wd, err := os.Getwd()
		if err != nil {
			return "", ioErr("current directory", err)
		}
		p = filepath.Join(wd, p)
	}
	p = filepath.Clean(p)
	dir, name := filepath.Split(p)
	if name == "" {
		return p, nil
	}
	if c, err := filepath.EvalSymlinks(dir); err == nil {
		dir = c
	}
	return filepath.Join(dir, name), nil
}

// writeSynced creates or truncates path, writes data and fdatasyncs it.
func writeSynced(path string, data []byte) error {
	f, err := os.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o666)
	if err != nil {
		return err
	}
	defer f.Close()
	trace("write", path)
	if _, err := f.Write(data); err != nil {
		return err
	}
	return fdatasync(f, path)
}

// exportWrite writes F.tmp during export (replaced by tests to corrupt the write).
var exportWrite = writeSynced

// Export is `savepoint export B --out F`: the selected file's exact bytes to F.tmp, fdatasync,
// full validation of F.tmp, rename to F, fsync of F's directory.
// @spec NC-LIB-STATE-038, NC-LIB-STATE-045, NC-LIB-STATE-046, NC-LIB-STATE-047
func Export(base, out string) (SavepointHeader, error) {
	target, err := resolvePath(out)
	if err != nil {
		return SavepointHeader{}, err
	}
	for _, s := range []string{".a", ".b", ".a.tmp", ".b.tmp"} {
		r, err := resolvePath(base + s)
		if err != nil {
			return SavepointHeader{}, err
		}
		if r == target {
			return SavepointHeader{}, newErr("NC-E-USAGE", "--out %s names savepoint file %s%s", out, base, s)
		}
	}
	sc, err := scan(base)
	if err != nil {
		return SavepointHeader{}, err
	}
	which, err := selectFile(base, sc)
	if err != nil {
		return SavepointHeader{}, err
	}
	if which < 0 {
		return SavepointHeader{}, newErr("NC-E-INPUT-MISSING", "%s: neither .a nor .b exists", base)
	}
	tmp := out + ".tmp"
	if err := exportWrite(tmp, sc[which].bytes); err != nil {
		return SavepointHeader{}, ioErr(tmp, err)
	}
	reread, err := os.ReadFile(tmp)
	if err != nil {
		return SavepointHeader{}, ioErr(tmp, err)
	}
	h, verr := ValidateBytes(reread)
	if verr != nil {
		os.Remove(tmp)
		return SavepointHeader{}, invalidErr(tmp, verr)
	}
	trace("rename", out)
	if err := os.Rename(tmp, out); err != nil {
		return SavepointHeader{}, ioErr(out, err)
	}
	if err := syncDir(filepath.Dir(out)); err != nil {
		return SavepointHeader{}, ioErr(filepath.Dir(out), err)
	}
	return h, nil
}

// store is the A/B savepoint pair at base B (B.a, B.b) with D, DA and DB.
type store struct {
	paths     [2]string
	slotCount uint64
	profileID uint16
	d         *dirtyBitmap
	acc       [2]*dirtyBitmap
	// leaves caches each file's Merkle leaves as last committed or loaded (nil: unknown).
	leaves [2][][32]byte
	// latest is the file holding the latest valid epoch, -1 for none.
	latest int
}

// openStore is startup for run: it deletes stale .tmp files, validates B.a and B.b, selects
// and config-checks the restore file and loads it into st. The header is nil on a fresh start.
// @spec NC-LIB-STATE-030, NC-LIB-STATE-031, NC-LIB-STATE-032, NC-LIB-STATE-033, NC-LIB-STATE-034, NC-LIB-STATE-035
func openStore(base string, slotCount uint64, profileID uint16, st *StateTable) (*store, *SavepointHeader, error) {
	for _, s := range []string{".a.tmp", ".b.tmp"} {
		if err := os.Remove(base + s); err != nil && !errors.Is(err, fs.ErrNotExist) {
			return nil, nil, ioErr(base+s, err)
		}
	}
	s := &store{paths: [2]string{base + ".a", base + ".b"}, slotCount: slotCount, profileID: profileID,
		d: newDirtyBitmap(slotCount), acc: [2]*dirtyBitmap{newDirtyBitmap(slotCount), newDirtyBitmap(slotCount)}, latest: -1}
	s.acc[0].setAll()
	s.acc[1].setAll()
	sc, err := scan(base)
	if err != nil {
		return nil, nil, err
	}
	which, err := selectFile(base, sc)
	if err != nil {
		return nil, nil, err
	}
	if which < 0 {
		st.zero()
		return s, nil, nil
	}
	h := sc[which].header
	if h.SlotCount != slotCount || h.ProfileID != profileID {
		return nil, nil, newErr("NC-E-SAVEPOINT-CONFIG", "%s: savepoint slot_count %d profile %d vs configured slot_count %d profile %d",
			s.paths[which], h.SlotCount, h.ProfileID, slotCount, profileID)
	}
	b := sc[which].bytes
	st.load(b[page : page+h.SlotCount*64])
	t := trailerOffset(h.SlotCount)
	leaves := make([][32]byte, h.ChunkCount)
	for i := range leaves {
		copy(leaves[i][:], b[t+uint64(i)*32:])
	}
	s.leaves[which] = leaves
	s.acc[which].clear()
	s.latest = which
	return s, &h, nil
}

// mergeBarrier ORs every private bitmap into D and clears it, ORs D into DA and DB, and
// clears D.
// @spec NC-LIB-STATE-004
func (s *store) mergeBarrier(privates []*dirtyBitmap) {
	for _, p := range privates {
		s.d.orFrom(p)
		p.clear()
	}
	s.acc[0].orFrom(s.d)
	s.acc[1].orFrom(s.d)
	s.d.clear()
}

// commit writes epoch c.EpochID from st to the file that does not hold the latest epoch.
// @spec NC-LIB-STATE-020, NC-LIB-STATE-021, NC-LIB-STATE-023
func (s *store) commit(st *StateTable, c CommitHeader) error {
	target := 0
	if s.latest >= 0 {
		target = 1 - s.latest
	}
	path := s.paths[target]
	_, err := os.Lstat(path)
	exists := err == nil
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return ioErr(path, err)
	}
	if exists {
		err = s.commitInPlace(st, c, target, path)
	} else {
		err = s.commitCreate(st, c, target, path)
	}
	if err != nil {
		return ioErr(path, err)
	}
	s.acc[target].clear()
	s.latest = target
	return nil
}

// commitCreate writes the full image to target.tmp, fdatasyncs it, renames it to target and
// fsyncs the directory.
func (s *store) commitCreate(st *StateTable, c CommitHeader, target int, path string) error {
	live := st.Bytes()
	leaves := MerkleLeaves(live[:s.slotCount*64])
	tmp := path + ".tmp"
	f, err := os.OpenFile(tmp, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o666)
	if err != nil {
		return err
	}
	defer f.Close()
	if err := f.Truncate(int64(FileSize(s.slotCount))); err != nil {
		return err
	}
	if err := writeAt(f, tmp, live[:slotRegionLen(s.slotCount)], page); err != nil {
		return err
	}
	toff := trailerOffset(s.slotCount)
	for tp := uint64(0); tp < trailerPageCount(s.slotCount); tp++ {
		if err := writeAt(f, tmp, trailerPage(leaves, tp), toff+tp*page); err != nil {
			return err
		}
	}
	if err := writeAt(f, tmp, headerPage(s.profileID, s.slotCount, c, rootOf(leaves)), 0); err != nil {
		return err
	}
	fault("tmp_written", c.EpochID)
	if err := fdatasync(f, tmp); err != nil {
		return err
	}
	fault("tmp_synced", c.EpochID)
	if err := f.Close(); err != nil {
		return err
	}
	trace("rename", path)
	if err := os.Rename(tmp, path); err != nil {
		return err
	}
	fault("renamed", c.EpochID)
	if err := syncDir(filepath.Dir(path)); err != nil {
		return err
	}
	fault("dir_synced", c.EpochID)
	s.leaves[target] = leaves
	return nil
}

// commitInPlace writes the dirty slot pages and touched trailer pages, fdatasyncs, writes the
// header and fdatasyncs again.
func (s *store) commitInPlace(st *StateTable, c CommitHeader, target int, path string) error {
	cached := s.leaves[target]
	s.leaves[target] = nil
	dirty := &dirtyBitmap{words: append([]uint64(nil), s.acc[target].words...), pageCount: s.acc[target].pageCount}
	// Without a leaf cache this file's divergence from live state is unknown: write it in full.
	full := dirty.isFull() || cached == nil
	if full {
		dirty.setAll()
	}
	f, err := os.OpenFile(path, os.O_RDWR, 0)
	if err != nil {
		return err
	}
	defer f.Close()
	if full {
		trace("ftruncate", path)
		if err := f.Truncate(0); err != nil {
			return err
		}
		trace("ftruncate", path)
		if err := f.Truncate(int64(FileSize(s.slotCount))); err != nil {
			return err
		}
	}
	live := st.Bytes()
	slots := live[:s.slotCount*64]
	leaves := cached
	if full {
		leaves = make([][32]byte, ChunkCount(s.slotCount))
	}
	pages := dirty.pages()
	half := (len(pages) + 1) / 2
	if half == 0 {
		fault("payload_partial", c.EpochID)
	}
	var touched []uint64
	for i, p := range pages {
		if err := writeAt(f, path, live[p*page:(p+1)*page], page+p*page); err != nil {
			return err
		}
		if i+1 == half {
			fault("payload_partial", c.EpochID)
		}
		if ch := p >> 4; len(touched) == 0 || touched[len(touched)-1] != ch {
			touched = append(touched, ch)
		}
	}
	var tpages []uint64
	for _, ch := range touched {
		lo, hi := ch*chunkSize, min((ch+1)*chunkSize, s.slotCount*64)
		leaves[ch] = merkleLeaf(slots[lo:hi])
		if tp := (ch * 32) >> 12; len(tpages) == 0 || tpages[len(tpages)-1] != tp {
			tpages = append(tpages, tp)
		}
	}
	toff := trailerOffset(s.slotCount)
	for _, tp := range tpages {
		if err := writeAt(f, path, trailerPage(leaves, tp), toff+tp*page); err != nil {
			return err
		}
	}
	if err := fdatasync(f, path); err != nil {
		return err
	}
	if err := writeAt(f, path, headerPage(s.profileID, s.slotCount, c, rootOf(leaves)), 0); err != nil {
		return err
	}
	fault("header_written", c.EpochID)
	if err := fdatasync(f, path); err != nil {
		return err
	}
	fault("synced", c.EpochID)
	s.leaves[target] = leaves
	return nil
}
