use alloy::{
    consensus::Header,
    providers::{Provider, ProviderBuilder, WsConnect},
};

const KEY: &'static str = include_str!("../infura.key");

struct BlockList<const N: usize> {
    buf: CircularBuffer<N, Header>,
}

async fn run() -> anyhow::Result<()> {
    let ws_url = String::from("wss://mainnet.infura.io/ws/v3/") + KEY;
    let ws_con = WsConnect::new(ws_url);
    let provider = ProviderBuilder::new().on_ws(ws_con).await?;
    let last_block_num = provider.get_block_number().await?;
    println!("Latest block: {last_block_num}");
    let mut block_stream = provider.subscribe_blocks().await?;
    loop {
        let block_header = block_stream.recv().await?;
        println!("{}", block_header.hash);
    }
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        panic!("{e}");
    }
}
