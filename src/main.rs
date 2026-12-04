mod read;
mod web_assets;
fn main() {
    read::parse("test.tmd", "e").expect("Could not find file");
}
