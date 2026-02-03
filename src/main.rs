use alloy::{
    consensus::BlockHeader,
    primitives::FixedBytes,
    providers::{Provider, ProviderBuilder, WsConnect},
    rpc::types::Header,
};
use circular_buffer::CircularBuffer;
use std::cell::LazyCell;
use thiserror::Error;

const KEY: LazyCell<&'static str> = LazyCell::new(|| include_str!("../infura.key").trim());

struct BlockList<const N: usize> {
    buf: CircularBuffer<N, Header>,
}

#[derive(Debug, Error)]
#[error("Deep reorg, couldn't find desired block")]
struct DeepReorg;

impl<const N: usize> BlockList<N> {
    pub fn new() -> Self {
        Self {
            buf: CircularBuffer::new(),
        }
    }
    pub fn process_block(&mut self, header: Header) -> anyhow::Result<()> {
        if let Some(last) = self.buf.back() {
            if header.parent_hash != last.hash {
                self.buf.pop_back();
                println!("Reorg");
                while let Some(block) = self.buf.pop_back() {
                    if block.hash == header.parent_hash {
                        self.buf.push_back(header);
                        return Ok(());
                    }
                }
                return Err(DeepReorg.into());
            }
        }
        println!("Normal addition");
        self.buf.push_back(header);
        Ok(())
    }
}

const BUF_SIZE: usize = 10;

async fn run() -> anyhow::Result<()> {
    let ws_url = String::from("wss://mainnet.infura.io/ws/v3/") + &KEY;
    let ws_con = WsConnect::new(ws_url);
    let provider = ProviderBuilder::new().on_ws(ws_con).await?;
    let last_block_num = provider.get_block_number().await?;
    println!("Latest block: {last_block_num}");
    let mut list: BlockList<10> = BlockList::new();
    let mut block_stream = provider.subscribe_blocks().await?;
    loop {
        let block_header = block_stream.recv().await?;
        list.process_block(block_header)?;
    }
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        panic!("{e}");
    }
}
