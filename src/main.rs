mod read;
mod web_assets;
fn main() {
    read::parse(r#"examples\test.tmd"#).expect("Could not find file");
}