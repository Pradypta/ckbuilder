use ckb_sdk::rpc::CkbRpcClient;

fn main() {
    let testnet_url = "https://testnet.ckb.dev"; // Testnet
    let _devnet_url = "http://127.0.0.1:8114"; // Devnet
    let _mainnet_url = "https://mainnet.ckb.dev/rpc"; // Mainnet

    let mut ckb_client = CkbRpcClient::new(testnet_url);

    let block = ckb_client.get_block_by_number(0.into()).unwrap();
    println!("{}", serde_json::to_string_pretty(&block).unwrap());
}