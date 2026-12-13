//! Écrit le plugin.json du plugin : `cargo run --quiet -p bahtinov --example bahtinov-manifest`.

fn main() {
    print!("{}", bahtinov::plugin_json());
}
