//! Column rule of the canonical copybooks (`libraries/abi/copybooks/NC*.cpy`).
use std::path::Path;

// @spec NC-LIB-ABI-017
#[test]
fn copybook_lines_fit_72_columns_and_contain_no_tabs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../abi/copybooks");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "cpy"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no *.cpy files in {}", dir.display());

    let mut bad = Vec::new();
    for f in &files {
        let name = f.file_name().unwrap().to_string_lossy();
        let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(text.is_ascii(), "{name}: not ASCII, so a character is not a column");
        for (i, line) in text.lines().enumerate() {
            let cols = line.chars().count();
            if cols > 72 {
                bad.push(format!("{name}:{}: {cols} columns", i + 1));
            }
            if line.contains('\t') {
                bad.push(format!("{name}:{}: contains a tab", i + 1));
            }
        }
    }
    assert!(bad.is_empty(), "copybook lines outside the 72-column rule:\n{}", bad.join("\n"));
}
