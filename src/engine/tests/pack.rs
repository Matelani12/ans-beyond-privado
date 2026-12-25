// The mod's own models.pack: every file comes out whole and parses. With ANS_DATA (a loose
// assets/ans folder), the same bytes as there.
use ans_beyond_engine::{json, pack::Pack};

#[test]
fn every_packed_file_reads() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    // An unpacked tree has none.
    let file = |p: &str| std::fs::read(format!("{root}{p}")).ok();
    let Some(data) = file(ans_beyond_engine::pack::PATH) else { return };
    let pack = Pack::new(&data).unwrap();
    let loose = std::env::var("ANS_DATA").ok();
    for path in pack.paths() {
        let bytes = pack.read(path, file).unwrap_or_else(|| panic!("{path}"));
        if let Some(dir) = &loose {
            assert_eq!(bytes, std::fs::read(format!("{dir}/{}", &path["assets/ans/".len()..])).unwrap(), "{path}");
        }
        json::parse(std::str::from_utf8(&bytes).unwrap()).unwrap_or_else(|_| panic!("{path}"));
    }
    assert!(pack.read("assets/ans/entity/nothing.json", file).is_none());
}
