//! `ParquetSource` (`ingress-design.md` §3.3): one row group decoded at a time, each row
//! assembled from its leaf columns' levels into canonical JSON.
use crate::engine::{Engine, IngestStats, IngressConfig, Unit, Units};
use crate::error::{io_err, nc_err};
use crate::json::J;
use crate::mapping::Mapping;
use crate::storage::{FsStorage, Storage};
use nc_abi::WireRecord;
use nc_core::pipeline::Source;
use nc_core::NcError;
use parquet::basic::{Compression, ConvertedType, LogicalType, Repetition, Type as PhysicalType};
use parquet::column::reader::ColumnReader;
use parquet::data_type::{ByteArray, FixedLenByteArray};
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::schema::types::Type;
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

fn schema_err(detail: impl Into<String>) -> NcError {
    nc_err("NC-E-INGEST-SCHEMA", detail)
}

/// How a leaf column's present value becomes canonical JSON (`ingress-design.md` §3.3 tables).
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// `STRING`, `ENUM`, `JSON`: a string; invalid UTF-8 rejects the row.
    Str,
    /// `UUID`: lowercase 8-4-4-4-12 hex.
    Uuid,
    /// `INT(bits, false)`: the stored bits read as unsigned.
    Unsigned,
    /// `INT(bits, true)`, `DATE`, `TIME`, `TIMESTAMP`, un-annotated `INT32` / `INT64`: signed integer.
    Signed,
    /// `DECIMAL(p, s)`: plain decimal string with `s` fraction digits.
    Decimal(u32),
    Bool,
    Float,
    Double,
    /// Un-annotated `BYTE_ARRAY` / `FIXED_LEN_BYTE_ARRAY`: lowercase hex.
    Hex,
}

/// The schema as an assembly tree. `def` is the definition level a value at the node has when
/// the node itself is present.
#[derive(Debug)]
enum Node {
    Leaf { col: usize, def: i16, kind: Kind },
    Group { fields: Vec<(String, Node)>, def: i16, optional: bool, leaves: (usize, usize) },
    List { def: i16, optional: bool, elem_def: i16, rep: i16, elem: Box<Node>, leaves: (usize, usize) },
}

fn leaf_kind(t: &Type) -> Result<Kind, NcError> {
    let name = t.name();
    let phys = t.get_physical_type();
    let info = t.get_basic_info();
    let unsupported = |what: &str| Err(schema_err(format!("column {name:?}: {what} is not supported")));
    if let Some(lt) = info.logical_type_ref() {
        return match lt {
            LogicalType::String | LogicalType::Enum | LogicalType::Json => Ok(Kind::Str),
            LogicalType::Uuid if phys == PhysicalType::FIXED_LEN_BYTE_ARRAY && matches!(t, Type::PrimitiveType { type_length: 16, .. }) => Ok(Kind::Uuid),
            LogicalType::Integer(i) if !i.is_signed => Ok(Kind::Unsigned),
            LogicalType::Integer(_) | LogicalType::Date | LogicalType::Time(_) | LogicalType::Timestamp(_) => Ok(Kind::Signed),
            LogicalType::Decimal(d) if d.scale >= 0 => Ok(Kind::Decimal(d.scale as u32)),
            other => unsupported(&format!("the {other:?} annotation")),
        };
    }
    match info.converted_type() {
        ConvertedType::NONE => {}
        ConvertedType::UTF8 | ConvertedType::ENUM | ConvertedType::JSON => return Ok(Kind::Str),
        ConvertedType::UINT_8 | ConvertedType::UINT_16 | ConvertedType::UINT_32 | ConvertedType::UINT_64 => return Ok(Kind::Unsigned),
        ConvertedType::INT_8
        | ConvertedType::INT_16
        | ConvertedType::INT_32
        | ConvertedType::INT_64
        | ConvertedType::DATE
        | ConvertedType::TIME_MILLIS
        | ConvertedType::TIME_MICROS
        | ConvertedType::TIMESTAMP_MILLIS
        | ConvertedType::TIMESTAMP_MICROS => return Ok(Kind::Signed),
        ConvertedType::DECIMAL if t.get_scale() >= 0 => return Ok(Kind::Decimal(t.get_scale() as u32)),
        other => return unsupported(&format!("the {other} annotation")),
    }
    match phys {
        PhysicalType::BOOLEAN => Ok(Kind::Bool),
        PhysicalType::INT32 | PhysicalType::INT64 => Ok(Kind::Signed),
        PhysicalType::FLOAT => Ok(Kind::Float),
        PhysicalType::DOUBLE => Ok(Kind::Double),
        PhysicalType::BYTE_ARRAY | PhysicalType::FIXED_LEN_BYTE_ARRAY => Ok(Kind::Hex),
        PhysicalType::INT96 => unsupported("the INT96 type"),
    }
}

fn is_list(t: &Type) -> bool {
    matches!(t.get_basic_info().logical_type_ref(), Some(LogicalType::List)) || t.get_basic_info().converted_type() == ConvertedType::LIST
}

/// Builds the node of field `t` whose parent has definition level `def` and repetition level `rep`.
fn build(t: &Type, def: i16, rep: i16, next_col: &mut usize) -> Result<Node, NcError> {
    let name = t.name();
    let rep_kind = t.get_basic_info().repetition();
    if rep_kind == Repetition::REPEATED {
        return Err(schema_err(format!("field {name:?}: a repeated field without a LIST annotation")));
    }
    let optional = rep_kind == Repetition::OPTIONAL;
    let def = def + optional as i16;
    if t.is_primitive() {
        let kind = leaf_kind(t)?;
        let col = *next_col;
        *next_col += 1;
        return Ok(Node::Leaf { col, def, kind });
    }
    let first = *next_col;
    if is_list(t) {
        let fields = t.get_fields();
        let [r] = fields else {
            return Err(schema_err(format!("list {name:?} does not have exactly one repeated child")));
        };
        if r.get_basic_info().repetition() != Repetition::REPEATED {
            return Err(schema_err(format!("list {name:?}: its child is not repeated")));
        }
        let (elem_def, elem_rep) = (def + 1, rep + 1);
        let elem = if r.is_primitive() {
            let kind = leaf_kind(r)?;
            let col = *next_col;
            *next_col += 1;
            Node::Leaf { col, def: elem_def, kind }
        } else {
            let rf = r.get_fields();
            let legacy_group = rf.len() != 1 || r.name() == "array" || r.name() == format!("{name}_tuple");
            if legacy_group {
                group(r, rf, elem_def, elem_rep, false, next_col)?
            } else {
                build(&rf[0], elem_def, elem_rep, next_col)?
            }
        };
        return Ok(Node::List { def, optional, elem_def, rep: elem_rep, elem: Box::new(elem), leaves: (first, *next_col) });
    }
    if let Some(lt) = t.get_basic_info().logical_type_ref() {
        return Err(schema_err(format!("group {name:?}: the {lt:?} annotation is not supported")));
    }
    if t.get_basic_info().converted_type() != ConvertedType::NONE {
        return Err(schema_err(format!("group {name:?}: the {} annotation is not supported", t.get_basic_info().converted_type())));
    }
    group(t, t.get_fields(), def, rep, optional, next_col)
}

fn group(t: &Type, fields: &[parquet::schema::types::TypePtr], def: i16, rep: i16, optional: bool, next_col: &mut usize) -> Result<Node, NcError> {
    let _ = t;
    let first = *next_col;
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        out.push((f.name().to_string(), build(f, def, rep, next_col)?));
    }
    Ok(Node::Group { fields: out, def, optional, leaves: (first, *next_col) })
}

/// One leaf column of the current row group.
#[derive(Default)]
struct Col {
    defs: Vec<i16>,
    reps: Vec<i16>,
    vals: Vals,
    levels: usize,
    lvl: usize,
    val: usize,
}

#[derive(Default)]
enum Vals {
    #[default]
    None,
    Bool(Vec<bool>),
    I32(Vec<i32>),
    I64(Vec<i64>),
    F32(Vec<f32>),
    F64(Vec<f64>),
    Bytes(Vec<ByteArray>),
    Fixed(Vec<FixedLenByteArray>),
}

impl Col {
    fn def(&self) -> Option<i16> {
        (self.lvl < self.levels).then(|| self.defs.get(self.lvl).copied().unwrap_or(i16::MAX))
    }
    fn rep(&self) -> Option<i16> {
        (self.lvl < self.levels).then(|| self.reps.get(self.lvl).copied().unwrap_or(0))
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A big-endian two's-complement integer in plain decimal with `scale` fraction digits.
fn decimal_text(be: &[u8], scale: u32) -> String {
    let neg = be.first().is_some_and(|&b| b & 0x80 != 0);
    let mut mag: Vec<u8> = if neg {
        // Two's complement negation: invert, then add one.
        let mut m: Vec<u8> = be.iter().map(|b| !b).collect();
        for b in m.iter_mut().rev() {
            let (v, carry) = b.overflowing_add(1);
            *b = v;
            if !carry {
                break;
            }
        }
        m
    } else {
        be.to_vec()
    };
    let mut digits = Vec::new();
    while mag.iter().any(|&b| b != 0) {
        let mut rem = 0u32;
        for b in mag.iter_mut() {
            let cur = (rem << 8) | *b as u32;
            *b = (cur / 10) as u8;
            rem = cur % 10;
        }
        digits.push(b'0' + rem as u8);
    }
    while digits.len() <= scale as usize {
        digits.push(b'0');
    }
    digits.reverse();
    let mut s = String::new();
    if neg {
        s.push('-');
    }
    let split = digits.len() - scale as usize;
    s.push_str(std::str::from_utf8(&digits[..split]).expect("ASCII"));
    if scale > 0 {
        s.push('.');
        s.push_str(std::str::from_utf8(&digits[split..]).expect("ASCII"));
    }
    s
}

fn float_text<T: serde::Serialize>(v: T) -> J {
    match serde_json::to_string(&v).expect("a float serializes") {
        t if t == "null" => J::Null,
        t => J::Num(t),
    }
}

/// The current row group's columns and the assembly of its rows.
struct Rows<'a> {
    cols: &'a mut [Col],
    bad: Option<&'static str>,
}

impl Rows<'_> {
    fn skip(&mut self, (a, b): (usize, usize)) {
        for c in &mut self.cols[a..b] {
            c.lvl += 1;
        }
    }

    fn leaf(&mut self, col: usize, def: i16, kind: Kind) -> J {
        let c = &mut self.cols[col];
        let d = c.def().unwrap_or(0);
        c.lvl += 1;
        if d < def {
            return J::Null;
        }
        let i = c.val;
        c.val += 1;
        let bytes_of = |c: &Col| -> Option<Vec<u8>> {
            match &c.vals {
                Vals::Bytes(v) => v.get(i).map(|b| b.data().to_vec()),
                Vals::Fixed(v) => v.get(i).map(|b| b.data().to_vec()),
                _ => None,
            }
        };
        let int_of = |c: &Col| -> Option<i64> {
            match &c.vals {
                Vals::I32(v) => v.get(i).map(|&x| x as i64),
                Vals::I64(v) => v.get(i).copied(),
                _ => None,
            }
        };
        match kind {
            Kind::Str => match bytes_of(c).map(String::from_utf8) {
                Some(Ok(s)) => J::Str(s),
                _ => {
                    self.bad.get_or_insert("invalid_utf8");
                    J::Null
                }
            },
            Kind::Uuid => {
                let h = hex(&bytes_of(c).unwrap_or_default());
                if h.len() != 32 {
                    return J::Str(h);
                }
                J::Str(format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]))
            }
            Kind::Unsigned => match &c.vals {
                Vals::I32(v) => J::Num((v[i] as u32).to_string()),
                Vals::I64(v) => J::Num((v[i] as u64).to_string()),
                _ => J::Null,
            },
            Kind::Signed => int_of(c).map_or(J::Null, |x| J::Num(x.to_string())),
            Kind::Decimal(scale) => {
                let be = match int_of(c) {
                    Some(x) => x.to_be_bytes().to_vec(),
                    None => bytes_of(c).unwrap_or_default(),
                };
                J::Str(decimal_text(&be, scale))
            }
            Kind::Bool => match &c.vals {
                Vals::Bool(v) => J::Bool(v[i]),
                _ => J::Null,
            },
            Kind::Float => match &c.vals {
                Vals::F32(v) => float_text(v[i]),
                _ => J::Null,
            },
            Kind::Double => match &c.vals {
                Vals::F64(v) => float_text(v[i]),
                _ => J::Null,
            },
            Kind::Hex => J::Str(hex(&bytes_of(c).unwrap_or_default())),
        }
    }

    fn read(&mut self, n: &Node) -> J {
        match n {
            Node::Leaf { col, def, kind, .. } => self.leaf(*col, *def, *kind),
            Node::Group { fields, def, optional, leaves } => {
                if *optional && self.cols[leaves.0].def().unwrap_or(0) < *def {
                    self.skip(*leaves);
                    return J::Null;
                }
                J::Obj(fields.iter().map(|(k, f)| (k.clone(), self.read(f))).collect())
            }
            Node::List { def, optional, elem_def, rep, elem, leaves } => {
                let d = self.cols[leaves.0].def().unwrap_or(0);
                if *optional && d < *def {
                    self.skip(*leaves);
                    return J::Null;
                }
                if d < *elem_def {
                    self.skip(*leaves);
                    return J::Arr(Vec::new());
                }
                let mut out = Vec::new();
                loop {
                    out.push(self.read(elem));
                    if self.cols[leaves.0].rep() != Some(*rep) {
                        break;
                    }
                }
                J::Arr(out)
            }
        }
    }
}

struct ParquetUnits {
    path: PathBuf,
    reader: SerializedFileReader<File>,
    fields: Vec<(String, Node)>,
    max_def: Vec<i16>,
    max_rep: Vec<i16>,
    next_group: usize,
    cols: Vec<Col>,
    rows_left: usize,
    buffered: usize,
}

impl ParquetUnits {
    /// Decodes row group `g` into `cols`.
    fn load(&mut self, g: usize) -> Result<(), NcError> {
        let ioe = |e: parquet::errors::ParquetError| nc_err("NC-E-IO", format!("{}: row group {g}: {e}", self.path.display()));
        let rg = self.reader.get_row_group(g).map_err(ioe)?;
        let rows = self.reader.metadata().row_group(g).num_rows().max(0) as usize;
        let mut cols = Vec::with_capacity(self.max_def.len());
        for i in 0..self.max_def.len() {
            let mut c = Col::default();
            let mut defs = Vec::new();
            let mut reps = Vec::new();
            macro_rules! read_all {
                ($r:expr, $variant:ident) => {{
                    let mut vals = Vec::new();
                    let mut r = $r;
                    let mut got = 0;
                    while got < rows {
                        let (n, _, _) = r.read_records(rows - got, Some(&mut defs), Some(&mut reps), &mut vals).map_err(ioe)?;
                        if n == 0 {
                            break;
                        }
                        got += n;
                    }
                    let nvals = vals.len();
                    c.vals = Vals::$variant(vals);
                    nvals
                }};
            }
            let nvals = match rg.get_column_reader(i).map_err(ioe)? {
                ColumnReader::BoolColumnReader(r) => read_all!(r, Bool),
                ColumnReader::Int32ColumnReader(r) => read_all!(r, I32),
                ColumnReader::Int64ColumnReader(r) => read_all!(r, I64),
                ColumnReader::FloatColumnReader(r) => read_all!(r, F32),
                ColumnReader::DoubleColumnReader(r) => read_all!(r, F64),
                ColumnReader::ByteArrayColumnReader(r) => read_all!(r, Bytes),
                ColumnReader::FixedLenByteArrayColumnReader(r) => read_all!(r, Fixed),
                ColumnReader::Int96ColumnReader(_) => return Err(schema_err("INT96 is not supported")),
            };
            c.levels = if self.max_def[i] > 0 { defs.len() } else if self.max_rep[i] > 0 { reps.len() } else { nvals };
            if self.max_def[i] == 0 {
                defs = vec![0; c.levels];
            }
            c.defs = defs;
            c.reps = reps;
            cols.push(c);
        }
        self.cols = cols;
        self.rows_left = rows;
        self.buffered = rows;
        Ok(())
    }
}

impl Units for ParquetUnits {
    // @spec NC-INGRESS-SRC-005, NC-INGRESS-SRC-006, NC-INGRESS-SRC-008, NC-INGRESS-SRC-012, NC-INGRESS-SRC-013
    fn next_unit(&mut self) -> Result<Option<Unit>, NcError> {
        while self.rows_left == 0 {
            if self.next_group >= self.reader.num_row_groups() {
                self.cols.clear();
                self.buffered = 0;
                return Ok(None);
            }
            let g = self.next_group;
            self.next_group += 1;
            self.load(g)?;
        }
        self.rows_left -= 1;
        let mut rows = Rows { cols: &mut self.cols, bad: None };
        let obj = J::Obj(self.fields.iter().map(|(k, f)| (k.clone(), rows.read(f))).collect());
        if let Some(reason) = rows.bad {
            return Ok(Some(Unit::Row { value: Err(reason), canonical: Vec::new() }));
        }
        let canonical = obj.to_compact();
        Ok(Some(Unit::Row { value: Ok(obj), canonical }))
    }
    fn rewind(&mut self) -> Result<(), NcError> {
        self.next_group = 0;
        self.rows_left = 0;
        self.cols.clear();
        self.buffered = 0;
        Ok(())
    }
    fn rewindable(&self) -> bool {
        true
    }
    fn buffered_units(&self) -> usize {
        self.buffered
    }
}

/// A `Source` over one Parquet file: one record per accepted row, under a `Mapping`.
pub struct ParquetSource<S: Storage = FsStorage> {
    e: Engine<S>,
}

impl ParquetSource<FsStorage> {
    /// Opens `path` under `m` with sidecars on the file system (`FsStorage`).
    pub fn open(m: Mapping, path: &Path, cfg: IngressConfig) -> Result<Self, NcError> {
        ParquetSource::open_with_storage(m, path, cfg, FsStorage)
    }
}

impl<S: Storage> ParquetSource<S> {
    /// Opens `path` under `m`, performing every sidecar operation through `storage`.
    /// `NC-E-INGEST-SCHEMA` for a schema, annotation or codec outside `ingress-design.md` §3.3
    /// or a mapping path whose first segment names no top-level column; writes nothing.
    // @spec NC-INGRESS-SRC-007
    pub fn open_with_storage(m: Mapping, path: &Path, cfg: IngressConfig, storage: S) -> Result<Self, NcError> {
        let file = File::open(path).map_err(|e| match e.kind() {
            ErrorKind::NotFound => nc_err("NC-E-INPUT-MISSING", format!("{}: {e}", path.display())),
            _ => io_err(path.display(), e),
        })?;
        let reader = SerializedFileReader::new(file).map_err(|e| schema_err(format!("{}: {e}", path.display())))?;
        let meta = reader.metadata();
        let descr = meta.file_metadata().schema_descr();
        let mut next_col = 0;
        let mut fields = Vec::new();
        for f in descr.root_schema().get_fields() {
            fields.push((f.name().to_string(), build(f, 0, 0, &mut next_col)?));
        }
        if next_col != descr.num_columns() {
            return Err(schema_err(format!("{}: schema has {} leaf columns, assembled {next_col}", path.display(), descr.num_columns())));
        }
        for g in 0..meta.num_row_groups() {
            for c in meta.row_group(g).columns() {
                match c.compression() {
                    Compression::UNCOMPRESSED | Compression::SNAPPY | Compression::GZIP(_) | Compression::ZSTD(_) | Compression::LZ4 | Compression::LZ4_RAW => {}
                    other => return Err(schema_err(format!("{}: compression codec {other} is not included", path.display()))),
                }
            }
        }
        for root in m.path_roots() {
            if !fields.iter().any(|(k, _)| k == root) {
                return Err(schema_err(format!("{}: no top-level column {root:?}", path.display())));
            }
        }
        let max_def = (0..descr.num_columns()).map(|i| descr.column(i).max_def_level()).collect();
        let max_rep = (0..descr.num_columns()).map(|i| descr.column(i).max_rep_level()).collect();
        let units = ParquetUnits { path: path.to_path_buf(), reader, fields, max_def, max_rep, next_group: 0, cols: Vec::new(), rows_left: 0, buffered: 0 };
        Ok(ParquetSource { e: Engine::new(m, cfg, Box::new(units), storage, false)? })
    }
    /// Counters since the source opened.
    pub fn stats(&self) -> IngestStats {
        self.e.stats()
    }
    /// The number of decoded rows the adapter holds: those of the current row group.
    pub fn buffered_rows(&self) -> usize {
        self.e.buffered_units()
    }
    /// The byte length of the slab covering every record returned so far (`0` without coat check).
    // @spec NC-INGRESS-BAR-007
    pub fn sidecar_offset(&self) -> u64 {
        self.e.sidecar_offset()
    }
    /// Checks `committed` and the sidecar files against the current position, then cuts every
    /// sidecar back to it; from then on every pull appends (`ingress-design.md` §7).
    pub fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.e.restore_sidecar(committed)
    }
    /// `fdatasync`s every sidecar written so far.
    pub fn sync_sidecars(&mut self) -> Result<(), NcError> {
        self.e.sync()
    }
}

impl<S: Storage + Send> Source for ParquetSource<S>
where
    S::File: Send,
{
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.e.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.e.seek(record_index)
    }
    // @spec NC-INGRESS-SRC-009
    fn len_records(&self) -> Option<u64> {
        None
    }
    // @spec NC-INGRESS-BAR-007
    fn sidecar_offset(&self) -> u64 {
        self.e.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.e.restore_sidecar(committed)
    }
}

#[cfg(test)]
mod tests {
    use super::{decimal_text, float_text};
    use crate::json::J;

    /// Known answers of the pinned float spelling: a change of `serde_json`'s formatter fails here.
    // @spec NC-INGRESS-SRC-012
    #[test]
    fn float_spelling_known_answers() {
        assert_eq!(float_text(1e21_f64), J::Num("1e+21".into()));
        assert_eq!(float_text(0.1_f32), J::Num("0.1".into()));
        assert_eq!(float_text(1.0_f64), J::Num("1.0".into()));
        assert_eq!(float_text(-0.0_f32), J::Num("-0.0".into()));
        assert_eq!(float_text(1.5e-7_f64), J::Num("1.5e-7".into()));
        assert_eq!(float_text(f64::NAN), J::Null);
        assert_eq!(float_text(f32::INFINITY), J::Null);
    }

    // @spec NC-INGRESS-SRC-013
    #[test]
    fn decimal_texts() {
        assert_eq!(decimal_text(&(-1234i64).to_be_bytes(), 2), "-12.34");
        assert_eq!(decimal_text(&(1234i64).to_be_bytes(), 0), "1234");
        assert_eq!(decimal_text(&(5i64).to_be_bytes(), 3), "0.005");
        assert_eq!(decimal_text(&(-5i64).to_be_bytes(), 3), "-0.005");
        assert_eq!(decimal_text(&(0i64).to_be_bytes(), 2), "0.00");
        assert_eq!(decimal_text(&[], 0), "0");
        assert_eq!(decimal_text(&i128::MIN.to_be_bytes(), 0), i128::MIN.to_string());
        assert_eq!(decimal_text(&[0xFF; 20], 1), "-0.1");
        assert_eq!(decimal_text(&[0x01, 0x00], 1), "25.6");
    }
}
