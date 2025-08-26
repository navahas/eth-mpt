use eth_mpt::HexaryTrie;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args...]", args[0]);
        eprintln!("Commands:");
        eprintln!("  build       - Build sample trie and display structure");
        eprintln!("  get <key>   - Get value for hex key");
        eprintln!("  prove <key> - Generate proof for hex key");
        return Ok(());
    }

    match args[1].as_str() {
        "build" => {
            let mut trie = HexaryTrie::new();
            
            trie.put("a711355", b"45.0ETH")?;
            trie.put("a77d337", b"1.00WEI")?;
            trie.put("a7f9365", b"1.1ETH")?;
            trie.put("a77d397", b"0.12ETH")?;
            
            let root_hash = trie.root_hash()?;
            println!("Root hash: {}", hex::encode(root_hash));
            println!();
            println!("Trie structure:");
            println!("{}", trie.dump());
        }
        "get" => {
            if args.len() < 3 {
                eprintln!("Usage: {} get <hex_key>", args[0]);
                return Ok(());
            }
            
            let mut trie = HexaryTrie::new();
            trie.put("a711355", b"45.0ETH")?;
            trie.put("a77d337", b"1.00WEI")?;
            trie.put("a7f9365", b"1.1ETH")?;
            trie.put("a77d397", b"0.12ETH")?;
            
            let key = &args[2];
            match trie.get(key)? {
                Some(value) => {
                    let value_str = String::from_utf8_lossy(&value);
                    println!("{}", value_str);
                }
                None => {
                    println!("Key not found: {}", key);
                }
            }
        }
        "prove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} prove <hex_key>", args[0]);
                return Ok(());
            }
            
            let mut trie = HexaryTrie::new();
            trie.put("a711355", b"45.0ETH")?;
            trie.put("a77d337", b"1.00WEI")?;
            trie.put("a7f9365", b"1.1ETH")?;
            trie.put("a77d397", b"0.12ETH")?;
            
            let key = &args[2];
            let proof = trie.prove(key)?;
            
            println!("Proof for key {}:", key);
            for (i, node_rlp) in proof.iter().enumerate() {
                println!("Node {}: {}", i, hex::encode(node_rlp));
            }
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            eprintln!("Available commands: build, get, prove");
        }
    }
    
    Ok(())
}