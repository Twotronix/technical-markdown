mod read;
mod web_assets;
fn main() {
    read::parse(r#"examples\showcase.tmd"#).expect("Could not find file");
}
