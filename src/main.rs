mod read;
mod web_assets;
fn main() {
    read::parse("test.tmd").expect("Could not find file");
}
