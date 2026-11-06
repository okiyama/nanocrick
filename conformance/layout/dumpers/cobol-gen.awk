# Generates the GnuCOBOL layout-listing program (conformance-design §2.1) from the copybooks and
# fields.txt. Usage: awk -v mode=fixed|free -f cobol-gen.awk NC*.cpy ... FIELDS_TXT > program.cob
# The copybooks are read only to learn each data name's owning 01 record and its OCCURS count; the
# program COPYs them unchanged. Per fields.txt row it prints `<record> <field> <offset> <size>`,
# offset = ADDRESS OF field - ADDRESS OF record, size = LENGTH OF field (a whole OCCURS table:
# element length x OCCURS count; a `[k]` c-expr on an OCCURS item: element k+1). A `[k]` c-expr
# on an item without OCCURS (SSA-RISK-SPEND = risk_flags[0]) is the copybook's own named byte; the
# listing comparison against C is what checks it. Problems go to stderr, exit 1.
# @spec NC-DST-CONF-001, NC-CORE-ABI-009
function die(m) { print "cobol-gen: " m > "/dev/stderr"; failed = 1; exit 1 }
function emit(s,   pad) {
    pad = (mode == "fixed") ? "       " : ""
    if (length(pad s) > 72) die("generated line exceeds 72 columns: " s)
    print pad s
}
# One copybook statement (text up to its period) -> record / occurs tables.
function statement(t,   n, w) {
    n = split(t, w, /[ \t]+/)
    if (w[1] == "") { for (i = 1; i < n; i++) w[i] = w[i + 1]; n-- }
    if (w[1] !~ /^[0-9][0-9]$/ || w[1] == "88") return
    if (w[1] == "01") record = w[2]
    if (w[2] == "FILLER") return
    owner[w[2]] = record
    for (i = 3; i < n; i++) if (w[i] == "OCCURS") occurs[w[2]] = w[i + 1] + 0
}
FILENAME ~ /\.cpy$/ {
    if (FNR == 1) { copybooks[++ncopy] = FILENAME; sub(/.*\//, "", copybooks[ncopy]); sub(/\.cpy$/, "", copybooks[ncopy]) }
    line = $0
    if (line ~ /^ *\*>/) next                  # comment line (fixed-form indicator column or free)
    if (substr(line, 1, 6) != "      ") die(FILENAME ": line " FNR " has text in the sequence-number area")
    line = substr(line, 7)
    pending = pending " " line " "
    while ((p = index(pending, ". ")) > 0) {
        statement(substr(pending, 1, p - 1)); pending = substr(pending, p + 2)
    }
    next
}
{
    if (NF == 0) next
    if (NF != 4) die("fields.txt: malformed line " FNR ": " $0)
    rows++; rrec[rows] = $1; rfld[rows] = $2; rexpr[rows] = $4
}
END {
    if (failed) exit 1
    if (rows == 0) die("fields.txt has no rows")
    emit("IDENTIFICATION DIVISION.")
    emit("PROGRAM-ID. NCLAYOUT.")
    emit("DATA DIVISION.")
    emit("WORKING-STORAGE SECTION.")
    for (c = 1; c <= ncopy; c++) emit("COPY " copybooks[c] ".")
    emit("01  LX-BASE USAGE POINTER.")
    emit("01  LX-BASE-N REDEFINES LX-BASE USAGE BINARY-DOUBLE UNSIGNED.")
    emit("01  LX-FIELD USAGE POINTER.")
    emit("01  LX-FIELD-N REDEFINES LX-FIELD USAGE BINARY-DOUBLE UNSIGNED.")
    emit("01  LX-OFF USAGE BINARY-DOUBLE UNSIGNED.")
    emit("01  LX-SIZE USAGE BINARY-DOUBLE UNSIGNED.")
    emit("01  LX-OFF-E PIC Z(17)9.")
    emit("01  LX-SIZE-E PIC Z(17)9.")
    emit("01  LX-LABEL PIC X(60).")
    emit("PROCEDURE DIVISION.")
    for (r = 1; r <= rows; r++) {
        rec = rrec[r]; fld = rfld[r]; expr = rexpr[r]
        if (fld == "@SIZE") {
            emit("SET LX-BASE TO ADDRESS OF " rec)
            emit("SET LX-FIELD TO ADDRESS OF " rec)
            emit("MOVE LENGTH OF " rec " TO LX-SIZE")
        } else {
            if (!(fld in owner)) die("fields.txt row " r ": " fld " is not a data name in the copybooks")
            if (owner[fld] != rec) die("fields.txt row " r ": " fld " belongs to " owner[fld] ", not " rec)
            ref = fld; mult = 1
            if (fld in occurs) {
                if (match(expr, /\[[0-9]+\]/)) ref = fld "(" (substr(expr, RSTART + 1, RLENGTH - 2) + 1) ")"
                else { ref = fld "(1)"; mult = occurs[fld] }
            }
            emit("SET LX-BASE TO ADDRESS OF " rec)
            emit("SET LX-FIELD TO ADDRESS OF " ref)
            emit("COMPUTE LX-SIZE = LENGTH OF " ref " * " mult)
        }
        emit("COMPUTE LX-OFF = LX-FIELD-N - LX-BASE-N")
        emit("MOVE \"" rec " " fld "\" TO LX-LABEL")
        emit("PERFORM LX-EMIT")
    }
    emit("STOP RUN.")
    emit("LX-EMIT.")
    emit("    MOVE LX-OFF TO LX-OFF-E")
    emit("    MOVE LX-SIZE TO LX-SIZE-E")
    emit("    DISPLAY FUNCTION TRIM(LX-LABEL) \" \"")
    emit("        FUNCTION TRIM(LX-OFF-E) \" \"")
    emit("        FUNCTION TRIM(LX-SIZE-E).")
}
