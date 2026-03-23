use serde::{Serialize,Serializer};


#[derive(Debug,Serialize)]
pub struct Transaction {
   pub  version: u32,
  pub   inputs: Vec<Input>,
   pub outputs: Vec<Output>,
   pub locktime: u32,
   pub txid: TxId
}

trait BitcoinValue{
    fn to_btc(&self) -> f64;
}
#[derive(Debug,Serialize)]
pub struct Amount(u64);

impl Amount {
    pub fn from_sat(satoshi:u64) -> Amount {
        Amount(satoshi)
    }
}

impl BitcoinValue for Amount {
 fn to_btc(&self) -> f64 {
        self.0 as f64 / 100_000_000.0
    }
}


#[derive(Debug,Serialize)]
pub struct Input{
   pub txid: TxId,
    pub output_index: u32,
    pub script_sig: String,
    pub sequence: u32,
}


#[derive(Debug,Serialize)]
pub struct Output {
#[serde(serialize_with = "as_btc")]
    pub amount: Amount,
    pub script_pub_key: String,
}

#[derive(Debug)]
pub struct TxId([u8;32]);

impl TxId {
    pub fn from_byte(bytes: [u8; 32]) -> TxId {
        TxId(bytes)
    }
}

impl Serialize for TxId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>{
        let mut bytes = self.0.clone();
        bytes.reverse(); // Bitcoin uses little-endian for txids
        s.serialize_str(&hex::encode(bytes))
    }
}

fn as_btc<S:Serializer, T:BitcoinValue>(t: &T,s:S) -> Result<S::Ok,S::Error> {
    let btc = t.to_btc();
    s.serialize_f64(btc)
}