//! make_v4 DIR : writes the set `expiry` to DIR/expiry and the stream `hostile-expiry` made of it to DIR/hostile-expiry.
//! Copy to gym/card-year/examples/make_v4.rs and run with `cargo run --release -p nc-gym-card --example make_v4 -- DIR`.
use nc_gym_card::world::{generate, mutate, mutation_kinds, MutationRequest, WorldParams};

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("make_v4 DIR"));
    let (base, hostile) = (dir.join("expiry"), dir.join("hostile-expiry"));
    let m = generate(&WorldParams::expiry(), &base).expect("generate");
    println!("expiry: {:#?}", m.world);
    let m = mutate(&base, &hostile, &MutationRequest { seed: 1, kinds: mutation_kinds(4).iter().map(|k| (k.to_string(), 1)).collect() }).expect("mutate");
    println!("hostile-expiry: {:?}", m.derivation);
}
