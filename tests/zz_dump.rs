//! dump
#[path = "doc_examples.rs"]
mod d;

#[test]
fn dump() {
    let mut text = String::new();
    for (name, example) in d::readme_examples::entries() {
        let printed = d::readme_examples::run(example).unwrap();
        text.push_str(&format!("=== {name}\n{printed}"));
    }
    std::fs::write("/tmp/gen/outputs.txt", text).unwrap();
}
