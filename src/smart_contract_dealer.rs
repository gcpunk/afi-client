use async_trait::async_trait;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ContractCall {
    /// EVM: contract addr; Solana: Program ID（or account addr); Sui: "package::module" (or Object ID)
    pub target: String,
    /// EVM/Sui: function name; Solana: instruction name (can be empty when reading account state)
    pub method: String,
    /// runtime dynamic args
    pub args: Vec<ContractArg>,
    /// chain-specific exec metadata (e.g., Solana's accounts permission list, Sui's type_args / object_refs)
    pub meta: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct TxOutcome {
    pub tx_id: String,
    pub confirmed: bool,
}

#[derive(Debug, Clone)]
pub enum ContractArg {
    Bool(bool),
    Uint { bits: u16, bytes_le: Vec<u8> },
    Int { bits: u16, bytes_le: Vec<u8> },
    String(String),
    Bytes(Vec<u8>),
    FixedBytes(Vec<u8>), 
    Id(String),          // EVM Address / Solana Pubkey / Sui ObjectID

    // 2. 递归组合（覆盖任意自定义 struct、tuple、Vec、Option、enum）
    Array(Vec<ContractArg>),
    Tuple(Vec<ContractArg>), // 按字段顺序表达自定义 struct 或 tuple
    Option(Option<Box<ContractArg>>),
    Variant { tag: u32, fields: Vec<ContractArg> }, // Rust / Move / Anchor 的 enum

    // 3. 逃生舱：已经按目标链规则编码好的原始字节
    Raw(Vec<u8>),
}

#[async_trait]
pub trait SmartContractDealer: Send + Sync {
    /// 1. 单点实时读取（EVM eth_call / Solana 读账户或 simulate / Sui 读对象或 dev_inspect）
    async fn read(&self, call: &ContractCall) -> Result<Vec<ContractArg>, ChainError>;

    /// 2. 批量点查（EVM Multicall3 / Solana getMultipleAccounts / Sui 批量读对象）
    async fn read_batch(
        &self,
        calls: &[ContractCall],
    ) -> Result<Vec<Result<Vec<ContractArg>, ChainError>>, ChainError>;

    /// 3. 构造、签名并提交写状态交易
    async fn write(&self, call: &ContractCall) -> Result<TxOutcome, ChainError>;
}