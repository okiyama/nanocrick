// Digests of every named version 1 fixture but `slice`.
use nc_gym_card::proof::fixtures::{fixture, make};
use nc_gym_card::world::MUTATION_KINDS;
#[test]
fn sets() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("inspect-sets");
    let mut names: Vec<String> = ["golden", "short", "dense", "hostile", "hostile-short", "dense-hostile"].map(String::from).to_vec();
    names.extend(MUTATION_KINDS[..33].iter().map(|k| format!("hostile-{k}")));
    let mut out = String::new();
    for n in &names {
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let m = make(&fixture(n).unwrap(), &root.join("d")).unwrap();
        out += &format!("{n}\n{}", String::from_utf8(m.to_bytes()).unwrap());
    }
    std::fs::write(std::env::var("INSPECT_OUT").unwrap(), out).unwrap();
}
