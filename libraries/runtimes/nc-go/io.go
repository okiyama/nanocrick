package nc

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"unsafe"
)

// Source is an ingress record source (runtime-design §5).
type Source interface {
	Pull(buf []WireRecord) (int, error)
	Seek(recordIndex uint64) error
	LenRecords() (uint64, bool)
}

// Sink is an egress or DLQ record sink (runtime-design §5).
type Sink interface {
	Push(recs []WireRecord) error
	Sync() (uint64, error)
	Truncate(n uint64) error
	LenRecords() (uint64, error)
}

func asBytes(recs []WireRecord) []byte {
	if len(recs) == 0 {
		return nil
	}
	return unsafe.Slice((*byte)(unsafe.Pointer(&recs[0])), len(recs)*WireRecordSize)
}

// FileSource reads whole 128-byte records; a trailing partial record is NC-E-INPUT-TRUNCATED
// once every complete record before it has been pulled.
type FileSource struct {
	f        *os.File
	path     string
	lenBytes uint64
	pos      uint64
}

// OpenFileSource opens the ingress file: NC-E-INPUT-MISSING when it does not exist, NC-E-IO when
// it is a directory or cannot be opened for reading (runtime-design §7 step 2).
// @spec NC-LIB-RT-043
func OpenFileSource(path string) (*FileSource, error) {
	f, err := os.Open(path)
	if err != nil {
		if errors.Is(err, fs.ErrNotExist) {
			return nil, newErr("NC-E-INPUT-MISSING", "%s: %v", path, err)
		}
		return nil, ioErr(path, err)
	}
	fi, err := f.Stat()
	if err != nil {
		f.Close()
		return nil, ioErr(path, err)
	}
	if fi.IsDir() {
		f.Close()
		return nil, newErr("NC-E-IO", "%s: is a directory", path)
	}
	return &FileSource{f: f, path: path, lenBytes: uint64(fi.Size())}, nil
}

func (s *FileSource) Pull(buf []WireRecord) (int, error) {
	whole := s.lenBytes / WireRecordSize
	var n uint64
	if whole > s.pos {
		n = min(whole-s.pos, uint64(len(buf)))
	}
	if n == 0 {
		if s.pos >= whole && s.lenBytes%WireRecordSize != 0 && len(buf) > 0 {
			return 0, newErr("NC-E-INPUT-TRUNCATED", "%s: %d trailing bytes after record %d", s.path, s.lenBytes%WireRecordSize, whole)
		}
		return 0, nil
	}
	if _, err := s.f.ReadAt(asBytes(buf[:n]), int64(s.pos*WireRecordSize)); err != nil {
		return 0, ioErr(s.path, err)
	}
	s.pos += n
	return int(n), nil
}

func (s *FileSource) Seek(i uint64) error        { s.pos = i; return nil }
func (s *FileSource) LenRecords() (uint64, bool) { return s.lenBytes / WireRecordSize, true }
func (s *FileSource) Close() error               { return s.f.Close() }

// FileSink appends whole records; Sync is fdatasync; Truncate(n) sets the length to n*128. It
// is opened lazily: the parent directory is checked when it is made, and the file is created
// (never truncated) by the first Push, Sync or Truncate.
type FileSink struct {
	f       *os.File
	path    string
	records uint64
}

// sinkParent is a sink path's parent directory (runtime-design §7 step 2a): the path with
// trailing separators removed and its last component dropped, the current directory when that
// leaves nothing.
func sinkParent(path string) string {
	trimmed := strings.TrimRight(path, "/")
	if trimmed == "" {
		if path != "" {
			return "/"
		}
		return "."
	}
	return filepath.Dir(trimmed)
}

// OpenFileSinkLazy checks the sink's parent directory (NC-E-IO when missing) and creates
// nothing yet.
// @spec NC-LIB-STATE-044, NC-LIB-RT-043
func OpenFileSinkLazy(path string) (*FileSink, error) {
	dir := sinkParent(path)
	if fi, err := os.Stat(dir); err != nil || !fi.IsDir() {
		return nil, newErr("NC-E-IO", "%s: parent directory does not exist", path)
	}
	return &FileSink{path: path}, nil
}

func (s *FileSink) file() (*os.File, error) {
	if s.f != nil {
		return s.f, nil
	}
	f, err := os.OpenFile(s.path, os.O_RDWR|os.O_APPEND|os.O_CREATE, 0o666)
	if err != nil {
		return nil, ioErr(s.path, err)
	}
	fi, err := f.Stat()
	if err != nil {
		f.Close()
		return nil, ioErr(s.path, err)
	}
	s.f, s.records = f, uint64(fi.Size())/WireRecordSize
	return f, nil
}

func (s *FileSink) Push(recs []WireRecord) error {
	if len(recs) == 0 {
		return nil
	}
	f, err := s.file()
	if err != nil {
		return err
	}
	if _, err := f.Write(asBytes(recs)); err != nil {
		return ioErr(s.path, err)
	}
	s.records += uint64(len(recs))
	return nil
}

func (s *FileSink) Sync() (uint64, error) {
	f, err := s.file()
	if err != nil {
		return 0, err
	}
	if err := fdatasync(f, s.path); err != nil {
		return 0, ioErr(s.path, err)
	}
	return s.records, nil
}

func (s *FileSink) Truncate(n uint64) error {
	f, err := s.file()
	if err != nil {
		return err
	}
	if err := f.Truncate(int64(n * WireRecordSize)); err != nil {
		return ioErr(s.path, err)
	}
	s.records = n
	return nil
}

func (s *FileSink) LenRecords() (uint64, error) {
	var fi os.FileInfo
	var err error
	if s.f != nil {
		fi, err = s.f.Stat()
	} else {
		fi, err = os.Stat(s.path)
	}
	if err != nil {
		if errors.Is(err, fs.ErrNotExist) {
			return 0, nil
		}
		return 0, ioErr(s.path, err)
	}
	return uint64(fi.Size()) / WireRecordSize, nil
}

func (s *FileSink) Close() error {
	if s.f == nil {
		return nil
	}
	return s.f.Close()
}
