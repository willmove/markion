//! Local-only acceptance harness. Use the generated phase-four article.
use markion::{MarkdownDocument, build_publishing_snapshot};
use wechat_workspace::{WorkspaceConfig, WorkspaceService, discover_workspace_assets};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::env::args_os()
        .nth(1)
        .expect("expected synthetic article.md");
    let mut doc = MarkdownDocument::open(file)?;
    doc.insert(0, "xyz");
    let service = WorkspaceService::new(WorkspaceConfig::new(discover_workspace_assets()?))?;
    let launch = service
        .create_session(build_publishing_snapshot(&doc, "zh-hans"))
        .await?;
    println!("{}", launch.url());
    tokio::signal::ctrl_c().await?;
    Ok(())
}
