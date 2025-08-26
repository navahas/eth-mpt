use crate::{hp, keccak};
use rlp::{RlpStream, Rlp};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum NodeError {
    #[error("RLP error: {0}")]
    Rlp(#[from] rlp::DecoderError),
    #[error("HP error: {0}")]
    Hp(String),
    #[error("Invalid node format")]
    InvalidFormat,
}

pub type BranchSlots = [Option<NodeRef>; 17];

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Branch(BranchSlots),
    Extension { shared_nibbles: Vec<u8>, child: NodeRef },
    Leaf { key_end_nibbles: Vec<u8>, value: Vec<u8> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeRef {
    Inline(Vec<u8>),
    Hash([u8; 32]),
}

impl Node {
    pub fn to_rlp(&self) -> Vec<u8> {
        match self {
            Node::Branch(slots) => {
                let mut stream = RlpStream::new_list(17);
                for i in 0..17 {
                    match &slots[i] {
                        Some(node_ref) => {
                            match node_ref {
                                NodeRef::Inline(data) => { stream.append_raw(data, 1); }
                                NodeRef::Hash(hash) => { stream.append(&hash.as_slice()); }
                            }
                        }
                        None => { stream.append_empty_data(); }
                    }
                }
                stream.out().to_vec()
            }
            Node::Extension { shared_nibbles, child } => {
                let mut stream = RlpStream::new_list(2);
                let encoded_path = hp::encode(shared_nibbles, false);
                stream.append(&encoded_path);
                match child {
                    NodeRef::Inline(data) => { stream.append_raw(data, 1); }
                    NodeRef::Hash(hash) => { stream.append(&hash.as_slice()); }
                };
                stream.out().to_vec()
            }
            Node::Leaf { key_end_nibbles, value } => {
                let mut stream = RlpStream::new_list(2);
                let encoded_path = hp::encode(key_end_nibbles, true);
                stream.append(&encoded_path);
                stream.append(value);
                stream.out().to_vec()
            }
        }
    }

    pub fn from_rlp(data: &[u8]) -> Result<Node, NodeError> {
        let rlp = Rlp::new(data);
        
        if !rlp.is_list() {
            return Err(NodeError::InvalidFormat);
        }
        
        let item_count = rlp.item_count()?;
        
        match item_count {
            2 => {
                let path_data: Vec<u8> = rlp.val_at(0)?;
                let (nibbles, is_leaf) = hp::decode(&path_data)
                    .map_err(NodeError::Hp)?;
                
                if is_leaf {
                    let value: Vec<u8> = rlp.val_at(1)?;
                    Ok(Node::Leaf {
                        key_end_nibbles: nibbles,
                        value,
                    })
                } else {
                    let child_data = rlp.at(1)?;
                    let child_ref = if child_data.is_data() {
                        let hash_data: Vec<u8> = child_data.as_val()?;
                        if hash_data.len() == 32 {
                            let mut hash = [0u8; 32];
                            hash.copy_from_slice(&hash_data);
                            NodeRef::Hash(hash)
                        } else {
                            NodeRef::Inline(hash_data)
                        }
                    } else {
                        NodeRef::Inline(child_data.as_raw().to_vec())
                    };
                    
                    Ok(Node::Extension {
                        shared_nibbles: nibbles,
                        child: child_ref,
                    })
                }
            }
            17 => {
                let mut slots: BranchSlots = [const { None }; 17];
                for i in 0..17 {
                    let item = rlp.at(i)?;
                    if !item.is_empty() {
                        let node_ref = if item.is_data() {
                            let data: Vec<u8> = item.as_val()?;
                            if data.len() == 32 {
                                let mut hash = [0u8; 32];
                                hash.copy_from_slice(&data);
                                NodeRef::Hash(hash)
                            } else {
                                NodeRef::Inline(data)
                            }
                        } else {
                            NodeRef::Inline(item.as_raw().to_vec())
                        };
                        slots[i] = Some(node_ref);
                    }
                }
                Ok(Node::Branch(slots))
            }
            _ => Err(NodeError::InvalidFormat),
        }
    }
}

impl NodeRef {
    pub fn from_node(node: &Node) -> Self {
        let rlp_data = node.to_rlp();
        if rlp_data.len() < 32 {
            NodeRef::Inline(rlp_data)
        } else {
            let hash = keccak::keccak256(&rlp_data);
            NodeRef::Hash(hash)
        }
    }
}

