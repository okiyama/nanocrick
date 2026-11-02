// Command nc-layout prints the Go binding's layout listing for the layout conformance check
// (conformance-design §2.1): one `<record> <field> <offset> <size>` line per fields.txt line.
//
// Usage: nc-layout FIELDS_TXT
package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"

	"nanocrick/nc"
)

// @spec NC-LIB-CONF-001, NC-LIB-ABI-009
func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: nc-layout FIELDS_TXT")
		os.Exit(64)
	}
	f, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(66)
	}
	rows := map[string]nc.LayoutRow{}
	for _, r := range nc.LayoutListing() {
		rows[r.Record+" "+r.Field] = r
	}
	out := bufio.NewWriter(os.Stdout)
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		w := strings.Fields(sc.Text())
		if len(w) == 0 {
			continue
		}
		if len(w) < 2 {
			fmt.Fprintf(os.Stderr, "malformed fields.txt line: %q\n", sc.Text())
			os.Exit(1)
		}
		r, ok := rows[w[0]+" "+w[1]]
		if !ok {
			fmt.Fprintf(os.Stderr, "no binding row for %s %s\n", w[0], w[1])
			os.Exit(1)
		}
		fmt.Fprintf(out, "%s %s %d %d\n", r.Record, r.Field, r.Offset, r.Size)
	}
	if err := sc.Err(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	if err := out.Flush(); err != nil {
		os.Exit(1)
	}
}
