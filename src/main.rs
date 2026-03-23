use std::io::{Read,Error as IOError};
use std::error::Error;
mod transaction;
use transaction::{Transaction, Input, Output, Amount,TxId};
use sha2::{Digest, Sha256};


fn read_compact_size(transaction_hex: &mut &[u8]) -> Result<u64,IOError> {
let mut compact_size = [0_u8; 1];
transaction_hex.read(&mut compact_size)?;

match compact_size[0] {
    0..=252 => Ok(compact_size[0] as u64),
    253 => {
        let mut buffer = [0; 2];
        transaction_hex.read(&mut buffer)?;
        Ok(u16::from_le_bytes(buffer) as u64)
    }
    254 => {
        let mut buffer = [0; 4];
        transaction_hex.read(&mut buffer)?;
        Ok(u32::from_le_bytes(buffer) as u64)
    }
    _ => {
        let mut buffer = [0; 8];
        transaction_hex.read(&mut buffer)?;
        Ok(u64::from_le_bytes(buffer))
    }
}
}
fn read_u32(transaction_hex: &mut &[u8]) -> Result<u32,IOError> {
    let mut buffer = [0; 4];
    transaction_hex.read(&mut buffer)?;
    Ok(u32::from_le_bytes(buffer))
}

fn read_amount(transaction_hex: &mut &[u8]) -> Result<Amount,IOError> {
    let mut buffer = [0; 8];
    transaction_hex.read(&mut buffer)?;
    Ok(Amount::from_sat(u64::from_le_bytes(buffer)))
}

fn read_txid(transaction_hex: &mut &[u8]) -> Result<TxId,IOError> {
    let mut buffer = [0; 32];
    transaction_hex.read(&mut buffer)?;
   Ok(TxId::from_byte(buffer))
}

fn read_script(transaction_hex: &mut &[u8]) -> Result<String,IOError> {
    let script_size = read_compact_size(transaction_hex)? as usize;
    let mut buffer = vec![0; script_size];
    transaction_hex.read(&mut buffer)?;
    Ok(hex::encode(buffer))
}

fn hash_raw_transaction(transaction_bytes: &[u8]) -> TxId{
let mut hasher = Sha256::new();
hasher.update(transaction_bytes);
let hash1 = hasher.finalize();

let mut hasher = Sha256::new();
hasher.update(hash1);
let hash2 = hasher.finalize();
TxId::from_byte(hash2.into())

}
fn decode(transaction_hex:String) -> Result<String,Box<dyn Error>>{
   // let transaction_hex = "01000000018b1a9953c4611296a827abf8c47804d7c6e6a6e3d89cbb6a6d3b1e0c8f8c8f5a000000006a47304402203b8b5d3e6f1a8d6b5f5b1c3f4b2e3d4a5b6c7d8e9f0011223344556677889902201a2b3c4d5e6f7081928374655647382910abcdefabcdefabcdefabcdefabcdef01210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ffffffff01a0860100000000001976a91489abcdefabbaabbaabbaabbaabbaabbaabbaabba88ac00000000";
    let transaction_bytes = hex::decode(transaction_hex).map_err(|e| format!("Hex decode error: {}", e))?;
    let mut transaction_slice = transaction_bytes.as_slice();
    let version = read_u32(&mut transaction_slice)?;
    let input_count = read_compact_size(&mut transaction_slice)?;
    let mut inputs = vec![];
    let mut outputs = vec![];
    for _ in 0..input_count {
        let txid = read_txid (&mut transaction_slice)?;
        let output_index = read_u32(&mut transaction_slice)?;
        let script_sig = read_script(&mut transaction_slice)?;
        let sequence = read_u32(&mut transaction_slice)?;
        inputs.push(Input {
            txid,
            output_index,
            script_sig,
            sequence,
        });
    }

    let output_count = read_compact_size(&mut transaction_slice)?;
    for _ in 0..output_count {
        let amount = read_amount(&mut transaction_slice)?;
        let script_pub_key = read_script(&mut transaction_slice)?;
        outputs.push(Output {
            amount,
            script_pub_key,
        });
    }

    let lock_time = read_u32(&mut transaction_slice)?;
    let transaction_id = hash_raw_transaction(&transaction_bytes);

    let transaction = Transaction {
        version,
        inputs,
        outputs,
        locktime: lock_time,
        txid: transaction_id

    };
    Ok(serde_json::to_string_pretty(&transaction)?)

}
fn main() {
    let transaction_hex = "01000000018b1a9953c4611296a827abf8c47804d7c6e6a6e3d89cbb6a6d3b1e0c8f8c8f5a000000006a47304402203b8b5d3e6f1a8d6b5f5b1c3f4b2e3d4a5b6c7d8e9f0011223344556677889902201a2b3c4d5e6f7081928374655647382910abcdefabcdefabcdefabcdefabcdef01210279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798ffffffff01a0860100000000001976a91489abcdefabbaabbaabbaabbaabbaabbaabbaabba88ac00000000";
    match decode(transaction_hex.to_string()) {
        Ok(json) => println!("Decoded Transaction:\n{}", json),
        Err(e) => eprintln!("Error decoding transaction: {}", e),
    }
   // let decoded_transaction = decode(transaction_hex)?;
    //println!("Decoded Transaction:\n{}", decoded_transaction);
    
    //println!("Transaction:{}", serde_json::to_string_pretty(&transaction)?);

}


#[cfg(test)]
mod test {
    use super::read_compact_size;
    use std::io::Error;

    #[test]
    fn test_read_compact_size() -> Result<(), Error> {
   let mut bytes = [1_u8].as_slice();
   let count = read_compact_size(&mut bytes)?;
   assert_eq!(count, 1_u64);
   Ok(())
    }
}