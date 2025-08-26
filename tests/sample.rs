use eth_mpt::HexaryTrie;

#[test]
fn basic_crud_and_shape() {
    let mut t = HexaryTrie::new();
    t.put("a711355", b"45.0ETH").unwrap();
    t.put("a77d337", b"1.00WEI").unwrap();
    t.put("a7f9365", b"1.1ETH").unwrap();
    t.put("a77d397", b"0.12ETH").unwrap();

    assert_eq!(t.get("a711355").unwrap().as_deref(), Some(&b"45.0ETH"[..]));
    assert_eq!(t.get("a77d337").unwrap().as_deref(), Some(&b"1.00WEI"[..]));
    assert_eq!(t.get("a7f9365").unwrap().as_deref(), Some(&b"1.1ETH"[..]));
    assert_eq!(t.get("a77d397").unwrap().as_deref(), Some(&b"0.12ETH"[..]));

    let rh = t.root_hash().unwrap();
    assert!(rh.iter().any(|b| *b != 0));

    let d = t.dump();
    assert!(d.contains("ROOT: Extension prefix=0 shared=a7"));
    assert!(d.contains("Branch children: [1, 7, f]"));
    assert!(d.contains(r#"Leaf prefix=2 key-end=1355 value="45.0ETH""#));
    assert!(d.contains(r#"Leaf prefix=2 key-end=9365 value="1.1ETH""#));
    assert!(d.contains("Extension prefix=0 shared=d3"));
    assert!(d.matches(r#"Leaf prefix=3 key-end=7 value="1.00WEI""#).count() == 1);
    assert!(d.matches(r#"Leaf prefix=3 key-end=7 value="0.12ETH""#).count() == 1);
}

#[test]
fn proof_roundtrip_changes_root_on_mutation() {
    let mut t = HexaryTrie::new();
    t.put("a77d397", b"0.12ETH").unwrap();
    let root1 = t.root_hash().unwrap();
    let proof = t.prove("a77d397").unwrap();
    assert!(!proof.is_empty());
    t.put("a77d397", b"0.13ETH").unwrap();
    let root2 = t.root_hash().unwrap();
    assert_ne!(root1, root2);
}