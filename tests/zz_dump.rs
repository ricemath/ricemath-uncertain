//! dump
#[path = "doc_examples.rs"]
mod d;

#[test]
fn dump() {
    let mut text = String::new();
    let mut all = d::readme_examples::entries();
    all.extend(d::readme_examples::quick_entries());
    for (name, example) in all {
        let printed = d::readme_examples::run(example).unwrap();
        text.push_str(&format!("=== {name}\n{printed}"));
    }
    std::fs::write("/tmp/gen/outputs.txt", text).unwrap();
}
