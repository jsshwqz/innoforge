//! 内置检索源实现 / Built-in search providers
//!
//! - [`serpapi`]：付费主源（spec §3，MA1 自 `src/routes/search.rs` 抽出）。
//! - [`google_patents_xhr`]：Google Patents 隐藏 XHR 直抓源（spec §2，免费无 Key，MA2a）。
//! - [`epo_ops`]：EPO OPS 源（spec §4，免费注册、英文/EU 域，MA2b）。
//! - [`openalex`]：OpenAlex 学术文献补充源（Batch 1 任务 1.5，免费无 Key，链尾恒登记）。
//! - [`firecrawl`]：Firecrawl 网页搜索回退源（冻结期后队列 #1）。**刻意不进并行链**——
//!   链上第四源意味着每次搜索都烧付费配额；本源由 `routes/search.rs` 在
//!   「在线专利链 0 命中」时条件调用，结果以纯新增键 `web_results` 交付（不伪装专利著录）。
//!
//! 在线源由执行链 [`crate::search::chain::SourceChain`] 装进
//! `Vec<Arc<dyn SearchProvider>>`（trait 的 object-safety 由
//! `crate::search::provider` 的 `trait_is_dyn_compatible_and_registry_builds` 锁死）。
//! MA4 的本地 FTS 兜底源（spec §7）在此追加。

pub mod arxiv;
pub mod bocha;
pub mod crossref;
pub mod epo_ops;
pub mod firecrawl;
pub mod google_patents_xhr;
pub mod openalex;
pub mod pubmed;
pub mod semantic_scholar;
pub mod serpapi;
